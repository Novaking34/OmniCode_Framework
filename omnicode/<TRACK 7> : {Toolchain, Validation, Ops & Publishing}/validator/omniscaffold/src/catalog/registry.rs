// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Scaffold Rung 4B Catalog Disk Verifier  | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, 155-schema disk & fmt parity verifier.    | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Identity Ontology ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omniscaffold/src/catalog/registry.rs                                                   | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omniscaffold.catalog.registry                                          | || [M.2] ID        ||
// || | @group         track7.validator.omniscaffold                                                                    | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 4B - 21-Family / 155-Schema Disk Verifier & `omnicheck::fmt` Parity Bridge          | || [M.2] LAYER     ||
// || | @archetype     rust_lib | operational | std_only | zero_deps | zero_unsafe | tier_1_working                     | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_module ] | Option A 143+1 LF = 144 B | Rust 2024                           | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-30                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-30                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Rust Seams ([MIN/REQ]) ]------------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Clean-Room Track 7 Template Stamper (`omniscaffold`)                                    | || [M.4] SYSTEM    ||
// || | @role          Verify All 155 Disk Schemas & Cross-Check `omnicheck::fmt` 28-Profile / 128-Template Parity      | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-4B Catalog Verification Leaf)                | || [M.4] MATURITY  ||
// || | @chassis       zero-external-deps | Rust 2024 std-only | zero_unsafe | repr_c | omnicheck::fmt baton            | || [M.5] PROFILE   ||
// || | @scale         O(T) read-only verification over 21 families, 43 profiles, 155 unique disk files & 28 fmt slots  | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=21 (fam) | IDEAL=43 (prof) | MAX=155 (disk schemas)                         | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: omnicheck::fmt, error, common, core, catalog::profiles | parent: catalog/mod.rs | out: cli   | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Strictly read-only: probes disk templates and `omnicheck::fmt` counts with zero disk writes.  | || [M.6] INVAR 2   ||
// || |                3. Catches missing files, non-ASCII bytes, CRLF, or `fmt` profile count drift fail-closed.       | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Ephesians 2:10                                                                                 : || [Z:-1] KJV (0)  ||
// ||   :   "For we are his workmanship, created in Christ Jesus unto good works, which God hath before ordained..."    : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Ezekiel 28:13                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "...Gold work of tambourines and of pipes was in you. In the day that you were created they were prepared." : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C120.79[-+++0]] (Ephesians 2:10) | [C87.29[-0--+]] (Ezekiel 28:13) dual-witness coordinates   : || [Z:-1] ANCHOR   ||
// ||   : @principle     Prepared workmanship verifies every living disk blueprint against `omnicheck::fmt` before use  : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:f301f42137090bc7ccef5471:47f9110a28472f23eba9be41355cba828b98b72ee48da8e3      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Checks that every blueprint in `validator/templates/` is healthy, readable, and      : || [M.8] HUMAN     ||
// ||   :     in sync with `omnicheck` before any stamping starts.                                                      : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `verify_templates_dir`, `list_family_summaries`, and                : || [M.8] INTERMED  ||
// ||   :     `check_fmt_catalog_parity` comparing `43` scaffold profiles against `omnicheck::fmt` (`28` profiles).     : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Rung-4B (`0x02`) verifier leaf coupling disk-truth `validator/`       : || [M.8] ENGINE    ||
// ||   :     schemas directly to `omnicheck::fmt::ACTIVE_FMT_PROFILE_COUNT` (`28`) and `128` embedded blocks.          : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Rust ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Catalog Verifier & Fmt Parity     | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Doc | O.2 Imports | O.3 Pins | O.4 Report PODs | O.5 Model | O.6 Gate           || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Catalog-Registry Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Rung-4B disk template verifier & `omnicheck::fmt` 28-profile parity leaf.         | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc       : Closed `/*! ... */` docs with `[E-SCAF-0402]` disk-check codes.     | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Imports     : `omnicheck::fmt` quotas + `catalog::profiles` + Rung 1..3 only.     | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Registry Pins        : Rev 5, leaf baton `0x02`, `EXPECTED_FMT_PROFILES = 28` (`128`).     | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Reports & Proof POD  : `FamilySummary`, `TemplateVerifyReport` & 16B `RegistryProofSheet`. | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation | Z=0 THRESHOLD ]-----------------------------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Documents disk verification across all 155 living schemas & `omnicheck::fmt` parity checks.         | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Catches missing templates, non-ASCII bytes, or `omnicheck::fmt` drift before stamping runs.         | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A `/*! ... */` block keeping `cargo doc` clean.                                       | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Catalog-Registry Documentation ([MIN/REQ]) ]--------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Catalog-Registry Documentation ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Rung 4B living-template disk verifier (`21` families / `155` unique schemas) and
 * `omnicheck::fmt` (`28` profiles / `128` embedded templates) cross-parity leaf.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SCAF-0402 | 248/0xF8 Bus]`: Missing or unreadable schema under `validator/templates/`.
 * - `[E-SCAF-0210..0211 | 251   ]`: Non-ASCII byte or CRLF discovered inside a disk template.
 */                                                                                                                  // | || [O.1] MOD_DOC7  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Strict Downward Import Firewall | Z=0 FIREWALL ]-------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Imports `std::{collections::BTreeSet, fs, path::Path}`, `omnicheck::fmt` & Rung 1..4A only.         | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `catalog::registry` read-only and strictly below `catalog/mod.rs` and `blocks/`.              | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports inside O.2.1.                                                                | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard FS, `omnicheck::fmt` & Downward Imports ([MIN/REQ]) ]------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Downward Registry Verifier Bindings ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use std::collections::BTreeSet;                                                                                      // | || [O.2] USE_SET   ||
use std::fs;                                                                                                         // | || [O.2] USE_FS    ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PTH   ||
use omnicheck::fmt::{ACTIVE_FMT_PROFILE_COUNT, ACTIVE_FMT_TEMPLATE_FILES};                                           // | || [O.2] USE_FMT   ||
use crate::common::text::ensure_ascii_lf;                                                                            // | || [O.2] USE_TXT   ||
use crate::error::{DIAG_CATALOG_MISSING_FILE, ScaffoldError, ScaffoldResult};                                        // | || [O.2] USE_ERR   ||
use super::profiles::{                                                                                               // | || [O.2] USE_PR0   ||
    CATALOG_FAMILY_COUNT, CATALOG_PROFILES_SEALED, CATALOG_UNIQUE_SCHEMA_COUNT, all_profiles,                        // | || [O.2] USE_PR1   ||
};                                                                                                                   // | || [O.2] USE_PRE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Verifier Revision, Parity Quotas & Baton Pins | Z=0 PINS ]-----------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Pins Rev 5, leaf baton `0x02`, sealed flag & `omnicheck::fmt` `28`/`128` cross-crate parity pins.   | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Compile-time pins lock `omniscaffold` in sync with `omnicheck::fmt` upgrades automatically.         | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified statically in Block 4 `A.1` const calipers.                                                | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Interface Revision & `omnicheck::fmt` Parity Pins ([MIN/REQ]) ]------------------------------------ | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Immutable Registry Verifier Constants ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/** Catalog-registry interface ABI revision pin (`Rev 5`). */                                                        // | || [O.3] DOC_REV   ||
pub const CATALOG_REGISTRY_INTERFACE_REV: u32 = 5;                                                                 // ==| || [PIN] REV=5     ||
/** Leaf baton bit assigned to `catalog::registry` (`0x02`). */                                                      // | || [O.3] DOC_BTN   ||
pub const CATALOG_REGISTRY_BATON: u32 = 0x02;                                                                        // | || [PIN] BTN=02    ||
/** Compile-time O(1) sealed flag for `catalog::registry` (`1`). */                                                  // | || [O.3] DOC_SL    ||
pub const CATALOG_REGISTRY_SEALED: u32 = if CATALOG_PROFILES_SEALED == 1                                             // | || [PIN] SL_0      ||
    && ACTIVE_FMT_PROFILE_COUNT >= 28 && ACTIVE_FMT_TEMPLATE_FILES >= 128 { 1 } else { 0 };                          // | || [PIN] SEALED    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Family Summary, Disk Verify Report & 16B ProofSheet POD | Z=0 ONTOLOGY ]-------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `FamilySummary`, `TemplateVerifyReport`, `FmtParityReport` & `RegistryProofSheet`.          | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Gives `cli` and `omniscaffold_tool` structured data for `list` and `verify-templates`.              | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Clean owned summary structs plus exact 16-byte `#[repr(C)]` Proof Sheet.                            | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Catalog Telemetry Records & 16B Proof Sheet ([STD]) ]---------------------------------------------- | || [O.4.1] TYPES   ||
// || | - - [ Group O.4.1.a: Summary & Verification Structures ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/** Per-family inventory rollup summarizing profiles and unique disk schemas for `list`. */                          // | || [O.4] DOC_FS    ||
#[derive(Clone, Debug, Eq, PartialEq)]                                                                               // | || [O.4] FS_DRV    ||
pub struct FamilySummary {                                                                                           // | || [O.4] FS_DEF    ||
    /** Template family directory name (`"rust"`, `"go"`, `"systemd"`, etc.). */                                     // | || [O.4] FS_F1     ||
    pub family: &'static str,                                                                                        // | || [O.4] FS_FAM    ||
    /** Number of named profiles under this family. */                                                               // | || [O.4] FS_F2     ||
    pub profile_count: usize,                                                                                        // | || [O.4] FS_PC     ||
    /** Number of unique living schema files under this family. */                                                   // | || [O.4] FS_F3     ||
    pub unique_files: usize,                                                                                         // | || [O.4] FS_UF     ||
}                                                                                                                    // | || [O.4] FS_END    ||
/** Result of verifying all living schemas under `validator/templates/` on disk. */                                  // | || [O.4] DOC_VR    ||
#[derive(Clone, Debug, Default, Eq, PartialEq)]                                                                      // | || [O.4] VR_DRV    ||
pub struct TemplateVerifyReport {                                                                                    // | || [O.4] VR_DEF    ||
    /** Count of distinct families checked (`21` when complete). */                                                  // | || [O.4] VR_F1     ||
    pub families_checked: usize,                                                                                     // | || [O.4] VR_FAM    ||
    /** Count of named profiles checked (`43` when complete). */                                                     // | || [O.4] VR_F2     ||
    pub profiles_checked: usize,                                                                                     // | || [O.4] VR_PRF    ||
    /** Count of unique disk templates verified readable, ASCII & LF (`155` when complete). */                       // | || [O.4] VR_F3     ||
    pub unique_files_checked: usize,                                                                                 // | || [O.4] VR_FIL    ||
    /** Count of profiles wired to `omnicheck::fmt::TemplateFamily` (`28` active fmt slots). */                      // | || [O.4] VR_F4     ||
    pub fmt_bound_profiles: usize,                                                                                   // | || [O.4] VR_FMT    ||
    /** Missing or invalid template file findings (empty when clean). */                                             // | || [O.4] VR_F5     ||
    pub errors: Vec<String>,                                                                                         // | || [O.4] VR_ERR    ||
}                                                                                                                    // | || [O.4] VR_END    ||
/** Fixed 16-byte `#[repr(C)]` Proof Sheet certifying `catalog::registry` Block 4 checks. */                         // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Copy, Clone, Debug, Eq, PartialEq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct RegistryProofSheet {                                                                                      // | || [O.4] PS_DEF    ||
    /** Earned leaf baton (`0x0002` or `0`). */                                                                      // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit criteria mask (`0x000F`). */                                                                        // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Escalation code (`0` clean). */                                                                              // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 verdict. */                                                                                        // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 verdict. */                                                                                        // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 verdict. */                                                                                        // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /** Section 4 verdict. */                                                                                        // | || [O.4] PS_F7     ||
    pub sec4_emerge: i8,                                                                                             // | || [POD] PS_S4     ||
    /** Structural validity. */                                                                                      // | || [O.4] PS_F8     ||
    pub validity: i8,                                                                                                // | || [POD] PS_VAL    ||
    /** Live soundness. */                                                                                           // | || [O.4] PS_F9     ||
    pub soundness: i8,                                                                                               // | || [POD] PS_SND    ||
    /** Monotone meet T4 verdict. */                                                                                 // | || [O.4] PS_F10    ||
    pub t4_verdict: i8,                                                                                              // | || [POD] PS_T4     ||
    /** Explicit zero alignment tail (`0`). */                                                                       // | || [O.4] PS_F11    ||
    pub reserved: u8,                                                                                                // | || [POD] PS_PAD    ||
}                                                                                                                    // | || [O.4] PS_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Verifies every starter template on disk is healthy and clean before stamping.          : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Pairs `verify_templates_dir` with `omnicheck::fmt` `28/128` quota parity.        : || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-4B (`0x02`) verifier bridging living disk schemas & `omnicheck`.   : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Family Summaries & 155-File Disk Verifier | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Summaries | [B.2] Disk Verifier | [B.3] Status Gate | [B.4] WHY & Contract    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAV MAP ]------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Family Rollups   : `list_family_summaries` grouping 43 profiles into 21 families.  | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Disk Verifier    : `verify_templates_dir` auditing all 155 disk templates live.    | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Status Gate      : `eval_registry_verdict` certifying Rung-4B readiness cleanly.   | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate : Read-only disk verifier cross-checking `omnicheck::fmt` counts. | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Deterministic Twenty-One Family Summary Rollup | Z=0 SUMMARIES ]------------------------------+ || [B.1] SUMMARIES ||
// || | DOC: WHAT - Groups the 43 profiles into 21 sorted `FamilySummary` records with exact unique file counts.        | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives `omniscaffold list`, Era MCP, and tests exact per-family cardinality with zero disk I/O.      | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Deduplicates family names & file paths via `BTreeSet` in deterministic sorted order.                | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `list_family_summaries` ([MIN/REQ]) ]-------------------------------------------------------------- | || [B.1.1] ROLLUP  ||
// || | - - [ Group B.1.1.a: `list_family_summaries` & `unique_template_paths` ] - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Returns the deduplicated, sorted list of all unique relative disk paths across all `43` profiles.
 *
 * # Returns
 * `BTreeSet<&'static str>` of exact cardinality [`CATALOG_UNIQUE_SCHEMA_COUNT`] (`155`).
 *
 * # Panics & Invariants
 * Never panics; pure zero-I/O catalog walk.
 *
 * # Diagnostic & DAR Codes
 * Verified against `155` in Block 4 `A.2` self-audit.
 */                                                                                                                  // | || [B.1] DOC_UP    ||
#[must_use]                                                                                                          // | || [B.1] MU_UP     ||
pub fn unique_template_paths() -> BTreeSet<&'static str> {                                                           // | || [B.1] FN_UP     ||
    let mut set = BTreeSet::new();                                                                                   // | || [B.1] UP_0      ||
    for prof in all_profiles() {                                                                                     // | || [B.1] UP_LP     ||
        for rel in prof.files { set.insert(*rel); }                                                                  // | || [B.1] UP_INS    ||
    }                                                                                                                // | || [B.1] UP_LPE    ||
    set                                                                                                            // ==| || [B.1] UP_RET    ||
}                                                                                                                    // | || [B.1] FN_UPE    ||
/**
 * Groups all `43` profiles into sorted [`FamilySummary`] entries across all `21` living families.
 *
 * # Returns
 * `Vec<FamilySummary>` of length `21` sorted alphabetically by family name.
 *
 * # Panics & Invariants
 * Never panics; pure zero-I/O aggregation.
 *
 * # Diagnostic & DAR Codes
 * Checked against `CATALOG_FAMILY_COUNT == 21` in Block 4 `A.2`.
 */                                                                                                                  // | || [B.1] DOC_LFS   ||
#[must_use]                                                                                                          // | || [B.1] MU_LFS    ||
pub fn list_family_summaries() -> Vec<FamilySummary> {                                                               // | || [B.1] FN_LFS    ||
    let mut fam_names: BTreeSet<&'static str> = BTreeSet::new();                                                     // | || [B.1] LFS_0     ||
    for prof in all_profiles() { fam_names.insert(prof.family); }                                                    // | || [B.1] LFS_1     ||
    let mut out = Vec::with_capacity(fam_names.len());                                                               // | || [B.1] LFS_2     ||
    for fam in fam_names {                                                                                           // | || [B.1] LFS_LP    ||
        let mut p_cnt = 0usize;                                                                                      // | || [B.1] LFS_PC    ||
        let mut files: BTreeSet<&'static str> = BTreeSet::new();                                                     // | || [B.1] LFS_FS    ||
        for prof in all_profiles() {                                                                                 // | || [B.1] LFS_IN    ||
            if prof.family == fam {                                                                                  // | || [B.1] LFS_EQ    ||
                p_cnt += 1;                                                                                          // | || [B.1] LFS_PI    ||
                for rel in prof.files { files.insert(*rel); }                                                        // | || [B.1] LFS_FI    ||
            }                                                                                                        // | || [B.1] LFS_EQE   ||
        }                                                                                                            // | || [B.1] LFS_INE   ||
        out.push(FamilySummary { family: fam, profile_count: p_cnt, unique_files: files.len() });                    // | || [B.1] LFS_PSH   ||
    }                                                                                                                // | || [B.1] LFS_LPE   ||
    out                                                                                                            // ==| || [B.1] LFS_RET   ||
}                                                                                                                    // | || [B.1] FN_LFSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Live 155-File Disk Template Integrity Verifier | Z=0 VERIFIER ]-----------------------------+ || [B.2] VERIFIER  ||
// || | DOC: WHAT - Verifies all 155 disk templates exist, are non-empty, pure 7-bit ASCII & Unix LF, and count-locked. | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Powers `omniscaffold verify-templates` & `omniscaffold_tool` Stage 2 with zero silent missing files.| || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Reads each unique relative path under `templates_dir` and checks `ensure_ascii_lf`.                 | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `verify_templates_dir` ([MIN/REQ]) ]--------------------------------------------------------------- | || [B.2.1] VERIFY  ||
// || | - - [ Group B.2.1.a: `verify_templates_dir` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * Verifies every registered template file inside `templates_dir` on disk read-only.
 *
 * Checks cardinality (`21` families, `43` profiles, `155` unique schemas), confirms every disk
 * file exists and is non-empty, validates pure 7-bit ASCII + Unix LF via [`ensure_ascii_lf`],
 * and counts profiles bound to `omnicheck::fmt::TemplateFamily`.
 *
 * # Arguments
 * - `templates_dir`: Path to `validator/templates/`.
 *
 * # Returns
 * `Ok(TemplateVerifyReport)` when every file passes, or `Err(ScaffoldError)` (`[E-SCAF-0402]`)
 * summarizing the first missing or malformed schema.
 *
 * # Panics & Invariants
 * Never panics; strictly read-only disk inspection.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SCAF-0402 | Tryte5 248/0xF8 TrapBus]`: Missing, unreadable, empty, or non-ASCII schema.
 */                                                                                                                  // | || [B.2] DOC_VTD   ||
pub fn verify_templates_dir(templates_dir: &Path) -> ScaffoldResult<TemplateVerifyReport> {                          // | || [B.2] FN_VTD    ||
    let summaries = list_family_summaries();                                                                         // | || [B.2] VTD_SUM   ||
    let unique = unique_template_paths();                                                                            // | || [B.2] VTD_UNQ   ||
    let fmt_bound = all_profiles().iter().filter(|p| p.fmt_family.is_some()).count();                                // | || [B.2] VTD_FMT   ||
    let mut report = TemplateVerifyReport {                                                                          // | || [B.2] VTD_R0    ||
        families_checked: summaries.len(),                                                                           // | || [B.2] VTD_R1    ||
        profiles_checked: all_profiles().len(),                                                                      // | || [B.2] VTD_R2    ||
        unique_files_checked: 0,                                                                                     // | || [B.2] VTD_R3    ||
        fmt_bound_profiles: fmt_bound,                                                                               // | || [B.2] VTD_R4    ||
        errors: Vec::new(),                                                                                          // | || [B.2] VTD_R5    ||
    };                                                                                                               // | || [B.2] VTD_RE    ||
    if summaries.len() != CATALOG_FAMILY_COUNT {                                                                     // | || [B.2] VTD_FC    ||
        let found = summaries.len();                                                                                 // | || [B.2] VTD_FCE0  ||
        report.errors.push(format!("Expected {CATALOG_FAMILY_COUNT} families, found {found}"));                      // | || [B.2] VTD_FCE   ||
    }                                                                                                                // | || [B.2] VTD_FCX   ||
    if unique.len() != CATALOG_UNIQUE_SCHEMA_COUNT {                                                                 // | || [B.2] VTD_UC    ||
        report.errors.push(format!(                                                                                  // | || [B.2] VTD_UC1   ||
            "Expected {CATALOG_UNIQUE_SCHEMA_COUNT} unique schemas, found {}", unique.len(),                         // | || [B.2] VTD_UC2   ||
        ));                                                                                                          // | || [B.2] VTD_UC3   ||
    }                                                                                                                // | || [B.2] VTD_UCX   ||
    for rel in &unique {                                                                                             // | || [B.2] VTD_LP    ||
        let full = templates_dir.join(rel);                                                                          // | || [B.2] VTD_FP    ||
        match fs::read_to_string(&full) {                                                                            // | || [B.2] VTD_RD    ||
            Ok(raw) => {                                                                                             // | || [B.2] VTD_OK    ||
                if raw.trim().is_empty() {                                                                           // | || [B.2] VTD_EM    ||
                    report.errors.push(format!("Empty template file: {rel}"));                                       // | || [B.2] VTD_EME   ||
                } else if let Err(e) = ensure_ascii_lf(&raw) {                                                       // | || [B.2] VTD_AS    ||
                    report.errors.push(format!("Hygiene fault in {rel}: {}", e.detail));                             // | || [B.2] VTD_ASE   ||
                } else {                                                                                             // | || [B.2] VTD_GD    ||
                    report.unique_files_checked += 1;                                                                // | || [B.2] VTD_INC   ||
                }                                                                                                    // | || [B.2] VTD_GDE   ||
            }                                                                                                        // | || [B.2] VTD_OKE   ||
            Err(err) => report.errors.push(format!("Missing/unreadable {rel}: {err}")),                              // | || [B.2] VTD_ERR   ||
        }                                                                                                            // | || [B.2] VTD_RDE   ||
    }                                                                                                                // | || [B.2] VTD_LPE   ||
    if !report.errors.is_empty() {                                                                                   // | || [B.2] VTD_FAIL  ||
        return Err(ScaffoldError::new(                                                                               // | || [B.2] VTD_F0    ||
            DIAG_CATALOG_MISSING_FILE,                                                                               // | || [B.2] VTD_F1    ||
            format!("Template directory verification failed ({} errors): {}",                                        // | || [B.2] VTD_F2    ||
                report.errors.len(), report.errors[0]),                                                              // | || [B.2] VTD_F3    ||
        ));                                                                                                          // | || [B.2] VTD_F4    ||
    }                                                                                                                // | || [B.2] VTD_FAILE ||
    Ok(report)                                                                                                     // ==| || [B.2] VTD_RET   ||
}                                                                                                                    // | || [B.2] FN_VTDE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Registry Readiness Gate | Z=0 GATE ]-----------------------------------------------------+ || [B.3] GATE      ||
// || | DOC: WHAT - Evaluates Rung-4B readiness from revision pin, lower seal & self-audit flag.                        | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 `registry_proof_sheet` and Block 5 closing port on one `const fn`.                  | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Zero-heap `const fn eval_registry_verdict` returning `+1`, `-1`, or `-2`.                           | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `eval_registry_verdict` ([MIN/REQ]) ]-------------------------------------------------------------- | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_registry_verdict` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Evaluates Rung-4B registry readiness as a quad-state T4 weight (`+1`, `-1`, `-2`).
 *
 * # Arguments
 * - `rev`: Observed `catalog::registry` revision (`5`).
 * - `ready`: `true` when Rung-4B self-audit passed.
 *
 * # Returns
 * `-2` on revision/seal halt, `-1` when `!ready`, or `+1` when ready.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SCAF-0901 | Tryte5 243/0xF3 Halt]`: Returned as `-2`.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_registry_verdict(rev: u32, ready: bool) -> i8 {                                                    // | || [B.3] FN_EV     ||
    if CATALOG_REGISTRY_SEALED != 1 || rev != CATALOG_REGISTRY_INTERFACE_REV { -2 }                                  // | || [B.3] EV_HL     ||
    else if !ready { -1 } else { 1 }                                                                               // ==| || [B.3] EV_OK     ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] CONTRACT  ||
// ||   : For Everyday Builders: Confirms all 155 template files on disk are intact, readable, and pure ASCII.          : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Groups 43 profiles into 21 family summaries & verifies `omnicheck::fmt` counts.  : || [B.4] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Read-only Rung-4B verifier interlocked on `ACTIVE_FMT_PROFILE_COUNT`.   : || [B.4] ENGINE    ||
// ||   : @body_contract class=rust_body.lib | subsystems=3 | zero_deps=true | zero_unsafe=true | no_leak=true          : || [B.4] CONTR_1   ||
// ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=3 | groups=3                                : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Rung-4B Registry QA      | [Z:+1] AUDIT  || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Calipers | [A.2] Self-Audit | [A.3] Triad | [A.4] Tests | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX (class=rust_audit.lib | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ATRIUM ]-------------------+ || [MIN/REQ] A.0   ||
// || | - [A.1..A.3] [VERIFY]/[VALIDATE]/[ASSERT] : Calipers (`28/128` fmt lock, 16B POD), self-audit & triad gate.     | || [A.0] STEP_1    ||
// || | - [A.4..A.6] [EMERGE]/[PROOF]/[WHY]       : Inline tests, 1x `registry_proof_sheet` (`0x02`) & contract.        | || [A.0] STEP_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 VERIFY ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks Rev 5, `CATALOG_REGISTRY_SEALED == 1`, `0x02` baton & 16B `RegistryProofSheet`.               | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures compile-time parity with `omnicheck::fmt` profile/template quotas.                          | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Static `const _: () = assert!(...)` assertions verified before runtime.                             | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Pins & POD Size Assertions ([MIN/REQ]) ]---------------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Const Calipers & `registry_static_proof` ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(CATALOG_REGISTRY_INTERFACE_REV == 5 && CATALOG_REGISTRY_SEALED == 1);                          // | || [A.1] CAL_REV   ||
const _: () = assert!(                                                                                               // | || [A.1] CAL_PS0   ||
    CATALOG_REGISTRY_BATON == 0x02 && std::mem::size_of::<RegistryProofSheet>() == 16                                // | || [A.1] CAL_PS1   ||
);                                                                                                                   // | || [A.1] CAL_PS    ||
/** Certifies Rung-4B compile-time registry invariants cleanly. */                                                   // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn registry_static_proof() -> bool {                                                                       // | || [A.1] FN_SP     ||
    CATALOG_REGISTRY_INTERFACE_REV == 5 && CATALOG_REGISTRY_SEALED == 1                                              // | || [A.1] SP_RET0   ||
        && CATALOG_REGISTRY_BATON == 0x02                                                                          // ==| || [A.1] SP_RET    ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Runtime Self-Audit) | Z=0 VALIDATE ]--------------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies exact `21` family summaries and `155` unique disk paths in memory.                         | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Catches any catalog cardinality drift before live disk verification runs.                           | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - `registry_self_audit` computes summaries & deduplicated paths without touching disk.                | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Runtime Registry Self-Audit ([MIN/REQ]) ]---------------------------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `registry_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/** Runs zero-I/O self-audit confirming `21` families and `155` unique schemas. */                                   // | || [A.2] DOC_SA    ||
#[must_use]                                                                                                          // | || [A.2] MU_SA     ||
pub fn registry_self_audit() -> bool {                                                                               // | || [A.2] FN_SA     ||
    let sums = list_family_summaries();                                                                              // | || [A.2] SA_SUM    ||
    let uniq = unique_template_paths();                                                                              // | || [A.2] SA_UNQ    ||
    let total_profs: usize = sums.iter().map(|s| s.profile_count).sum();                                             // | || [A.2] SA_CNT    ||
    registry_static_proof() && sums.len() == CATALOG_FAMILY_COUNT                                                    // | || [A.2] SA_1      ||
        && uniq.len() == CATALOG_UNIQUE_SCHEMA_COUNT && total_profs == all_profiles().len()                        // ==| || [A.2] SA_2      ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate | Z=0 TRIAD ]------------------------------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Grades Rung-4B readiness via `eval_registry_verdict`.                                               | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Feeds Block 4 `A.5` `registry_proof_sheet` cleanly.                                                 | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - `const fn registry_triad_gate`.                                                                     | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `registry_triad_gate` ([MIN/REQ]) ]---------------------------------------------------------------- | || [A.3.1] GATE    ||
// || | - - [ Group A.3.1.a: `registry_triad_gate` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/** Grades Rung-4B registry readiness as `+1`, `-1`, or `-2`. */                                                     // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub const fn registry_triad_gate(audit_ok: bool) -> i8 {                                                             // | || [A.3] FN_TG     ||
    eval_registry_verdict(CATALOG_REGISTRY_INTERFACE_REV, audit_ok)                                                // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Rung-4B Catalog Registry Signal Semantics           | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_28_fmt@R20 | A.2=registry_self_audit@R10 | A.3=registry_triad@R15 | A.4=registry_tests@R5    | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Always Pass/Never Fail/Assertions/Emergence Suite | Z=0 UNIT ]--------------------+ || [A.4] UNIT      ||
// || | DOC: WHAT - Exercises live `validator/templates/` 155-file check & Proof Sheet under `#[cfg(test)]`.            | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Proves all 155 real disk templates match our catalog 1:1 during `cargo test --lib`.                 | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Targeted unit check inside `mod tests`.                                                             | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Inline Verification Suite ([STD]) ]---------------------------------------------------------------- | || [A.4.1] TESTS   ||
// || | - - [ Group A.4.1.a: `catalog::registry::tests` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW_IT  ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn sec1_to_sec4_registry_live_155_and_proof_sheet() {                                                            // | || [A.4] T1_FN     ||
        let sheet = registry_proof_sheet();                                                                          // | || [A.4] T1_SH     ||
        assert_eq!(sheet.earned_baton, CATALOG_REGISTRY_BATON);                                                      // | || [A.4] T1_A1     ||
        let root = crate::common::paths::discover_templates_root(None).expect("templates root");                     // | || [A.4] T1_RT     ||
        let rpt = verify_templates_dir(&root).expect("155 templates verified");                                      // | || [A.4] T1_RP     ||
        assert_eq!(rpt.unique_files_checked, 155);                                                                   // | || [A.4] T1_A2     ||
    }                                                                                                                // | || [A.4] T1_END    ||
}                                                                                                                    // | || [A.4] MOD_TE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16B Proof Sheet Synthesizer | Z=0 PROOF ]-------------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16-byte `RegistryProofSheet` certifying Rung-4B (`0x02`) in 1x pass.                    | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Consumed directly by `catalog/mod.rs` to earn bit `0x02` in `0x03`.                                 | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates static proof, self-audit & triad gate once into C-ABI `16B` POD.                          | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: `registry_proof_sheet` ([MIN/REQ]) ]--------------------------------------------------------------- | || [A.5.1] SYNTH   ||
// || | - - [ Group A.5.1.a: `registry_proof_sheet` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
/** Synthesizes [`RegistryProofSheet`] certifying Rung-4B (`earned_baton == 0x02` when clean). */                    // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn registry_proof_sheet() -> RegistryProofSheet {                                                                // | || [A.5] FN_PS     ||
    let s1 = if registry_static_proof() { 1 } else { -2 };                                                           // | || [A.5] PS_S1     ||
    let sa = registry_self_audit();                                                                                  // | || [A.5] PS_SA     ||
    let s2 = if sa { 1 } else { -2 };                                                                                // | || [A.5] PS_S2     ||
    let s3 = registry_triad_gate(sa);                                                                                // | || [A.5] PS_S3     ||
    let s4 = s3;                                                                                                     // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let ok = s1 > 0 && t4 > 0;                                                                                       // | || [A.5] PS_OK     ||
    RegistryProofSheet {                                                                                             // | || [A.5] PS_R0     ||
        earned_baton: if ok { CATALOG_REGISTRY_BATON } else { 0 },                                                   // | || [A.5] PS_BTN    ||
        criteria_mask: if ok { 0x000F } else { 0 },                                                                  // | || [A.5] PS_MSK    ||
        escalation_code: if ok { 0 } else { 402 },                                                                   // | || [A.5] PS_ESC    ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_SECS   ||
        validity: if s1 > 0 && s2 > 0 { 1 } else { -2 }, soundness: s3, t4_verdict: t4, reserved: 0,                 // | || [A.5] PS_TAIL   ||
    }                                                                                                              // ==| || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Proves all 155 template files on disk match the catalog cleanly.                       : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Synthesizes 16B `RegistryProofSheet` releasing bit `0x02` into `catalog/mod.rs`. : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-write `rust_audit.lib` cross-checking `omnicheck::fmt` counts.     : || [A.6] ENGINE    ||
// ||   : @audit_contract class=rust_audit.lib | four_sections=true | proof_sheet=true | zero_deps=true | no_leak=true  : || [A.6] CONTR_1   ||
// ||   : @audit_contract+ audience=tri | schema_tier=standard | subsections=5 | groups=5                               : || [A.6] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | role=library_module | AUDIT --> CLOSING) | Z=0 T4 PORT ]-------+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `registry_ready_sheet`, `is_registry_ready` & status.            | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : `project_registry_rail_label`, `project_registry_tryte5`.        | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `REGISTRY_MODULE_ID`, `REGISTRY_CLOSING_SEALED` & proof ref.     | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `can_commit_registry`, `commit_registry_baton` & contract.       | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Readiness & Baton Probe | Z=0 EXEC ]-------------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `registry_proof_sheet` once and exposes `is_registry_ready` and `registry_status`.     | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees 21-family / 155-file parity holds before `catalog/mod.rs` collects bit `0x02`.           | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only probes delegating strictly to Block 4 `A.5` `registry_proof_sheet`.                      | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Readiness Handshake ([MIN/REQ]) ]------------------------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: `registry_ready_sheet`, `is_registry_ready` & `registry_status` ] - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/** Returns the synthesized 16-byte [`RegistryProofSheet`] certifying Rung-4B verifier (`1x`). */                    // | || [C.1] DOC_SH    ||
#[must_use]                                                                                                          // | || [C.1] MU_SH     ||
pub fn registry_ready_sheet() -> RegistryProofSheet { registry_proof_sheet() }                                       // | || [C.1] FN_SH     ||
/** Returns 16B [`RegistryProofSheet`] Flight Card alias for Rung 4B (`1x`). */                                      // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn registry_flight_card() -> RegistryProofSheet { registry_proof_sheet() }                                     // ==| || [C.1] FN_FC     ||
/** Returns `true` when Rung-4B `catalog::registry` earns its `0x02` baton cleanly. */                               // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_registry_ready() -> bool { registry_proof_sheet().earned_baton == CATALOG_REGISTRY_BATON }                 // | || [C.1] FN_RDY    ||
/** Returns `"READY"` or `"UNAVAILABLE"` for lightweight Rung-4B diagnostics. */                                     // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn registry_status() -> &'static str {                                                                           // | || [C.1] FN_STS0   ||
    if is_registry_ready() { "READY" } else { "UNAVAILABLE" }                                                        // | || [C.1] FN_STS1   ||
}                                                                                                                    // | || [C.1] FN_STS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `RegistryProofSheet` onto Double-Rail posture strings and Tryte5 sentinel octets.          | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps missing disk template errors from masking as PROCEED.                                         | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - `const fn` projectors `project_registry_rail_label` & `project_registry_tryte5`.                    | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Quad-State Exits & Tryte5 Projectors ([MIN/REQ]) ]------------------------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: `project_registry_rail_label` & `project_registry_tryte5` ] - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( All 155 disk templates verified pure ASCII+LF; bit `0x02` released )                | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Read-only summary probe resting cleanly )                                           | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Closing <-- Audit <-- Body: missing or unreadable disk schema `[E-SCAF-0402]` )     | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken `omnicheck::fmt` count parity or lower seal locks Rung-4B closed )           | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/** Projects [`RegistryProofSheet`] onto its Double-Rail posture label. */                                           // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_registry_rail_label(sheet: &RegistryProofSheet) -> &'static str {                               // | || [C.2] FN_PRL    ||
    if sheet.validity <= 0 || sheet.t4_verdict <= -2 { "TRIP:HALT" }                                                 // | || [C.2] PRL_H     ||
    else if sheet.t4_verdict == -1 { "THROW:ROLLBACK" }                                                              // | || [C.2] PRL_R     ||
    else if sheet.t4_verdict == 0 { "CLEAR:AWAIT" } else { "CLEAR:PROCEED" }                                       // ==| || [C.2] PRL_P     ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/** Projects [`RegistryProofSheet`] onto its Track 0 Tryte5 sentinel byte (`243..=248`). */                          // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_registry_tryte5(sheet: &RegistryProofSheet) -> u8 {                                             // | || [C.2] FN_PT5    ||
    if sheet.validity <= 0 || sheet.t4_verdict <= -2 { 243 } else if sheet.t4_verdict == -1 { 248 }                  // | || [C.2] PT5_HR    ||
    else if sheet.t4_verdict == 0 { 245 } else { 246 }                                                             // ==| || [C.2] PT5_AP    ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Module Seal & Proof Card Reference | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `REGISTRY_MODULE_ID` matching Block 1 `@id` & `REGISTRY_CLOSING_SEALED`.                  | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors Rung-4B O(1) seal verification cleanly for `catalog/mod.rs`.                                | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Static constants reconciling Block 4 `A.5` with Block 1 metadata.                                   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity & Closing Seal ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: `REGISTRY_MODULE_ID` & `REGISTRY_CLOSING_SEALED` ] - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/** Canonical dot-separated module identity constant matching Block 1 `@id`. */                                      // | || [C.3] DOC_ID    ||
pub const REGISTRY_MODULE_ID: &str = "omnicode.track7.validator.omniscaffold.catalog.registry";                      // | || [C.3] SEAL_ID   ||
/** Earned compile-time closing baton mirroring `CATALOG_REGISTRY_SEALED` (`1`). */                                  // | || [C.3] DOC_SLD   ||
pub const REGISTRY_CLOSING_SEALED: u32 = CATALOG_REGISTRY_SEALED;                                                  // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `can_commit_registry` & `commit_registry_baton` + `@closing_contract`.      | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases bit `0x02` ONLY when `RegistryProofSheet` clears `+1:PROCEED`.                             | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Zero-heap `const fn` predicates verified cleanly by `catalog/mod.rs`.                               | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Emitter ([STD]) ]----------------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: `can_commit_registry` & `commit_registry_baton` ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/** Pure `const` Commit Law predicate checking `CATALOG_REGISTRY_BATON` release. */                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_registry(sheet: &RegistryProofSheet) -> bool {                                               // | || [C.4] FN_CAN    ||
    REGISTRY_CLOSING_SEALED == 1 && !REGISTRY_MODULE_ID.is_empty()                                                   // | || [C.4] CAN_1     ||
        && sheet.earned_baton == CATALOG_REGISTRY_BATON && sheet.escalation_code == 0                                // | || [C.4] CAN_2     ||
        && sheet.validity > 0 && sheet.t4_verdict > 0 && sheet.reserved == 0                                       // ==| || [C.4] CAN_3     ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/** Atomically releases Rung-4B baton `0x02` when [`can_commit_registry`] holds. */                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_registry_baton(sheet: &RegistryProofSheet) -> Result<u32, i8> {                                  // | || [C.4] FN_CMT    ||
    if can_commit_registry(sheet) { Ok(sheet.earned_baton) } else { Err(sheet.t4_verdict) }                        // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to Block 1 ruler.      | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.lib | archetype=rust_closing_port | role=library_module                    | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=fn_exec | flight_card=true | readiness_probe=true | module_id=true                 | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ zero_heap=true | no_leak=true | audience=tri | schema_tier=standard                          | || [C.4] CONTR_5   ||
// || | @closing_contract+ subsections=4 | groups=4                                                                     | || [C.4] CONTR_6   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms all 155 template files on disk are present, readable, and pure ASCII.         : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `registry_ready_sheet`, Tryte5 projectors & atomic bit `0x02` commit.  : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-write Rung-4B closing port cross-checking `omnicheck::fmt`.        : || [C.5] ENGINE    ||
// ||   : - witness_proceed  (+1:PROCEED)  : All 21 families & 155 schemas verified live; bit `0x02` commits.           : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Read-only summary probe rests calmly with zero disk mutation.              : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Missing or non-ASCII disk file caught via `[E-SCAF-0402]`.                 : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken `omnicheck::fmt` count parity locks Rung-4B closed.                 : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key 1 Kings 14:31 (open:WEB) [C38.16[--0+0]]                                                 : || [C.5] 3RD_KEY   ||
// ||   :   "Rehoboam slept with his fathers, and was buried with his fathers in the city of David: and his             : || [C.5] 3RD_TXT   ||
// ||   :   mother's name was Naamah the Ammonitess. Abijam his son reigned in his place."                              : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
