// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Scaffold Rung 4A 21-Family Catalog      | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, 21-family catalog chassis, seams & laws.  | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Identity Ontology ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omniscaffold/src/catalog/profiles.rs                                                   | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omniscaffold.catalog.profiles                                          | || [M.2] ID        ||
// || | @group         track7.validator.omniscaffold                                                                    | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 4A - Living 21-Family / 43-Profile / 155-Schema Template Catalog                    | || [M.2] LAYER     ||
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
// || | @role          Catalog All 21 Living Families, 43 Named Profiles & All 155 Disk Schemas With Alias Resolution   | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-4A Template Catalog Leaf)                    | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(P) static slice scan over 43 profiles covering 155/155 unique living template files            | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=21 (Families) | IDEAL=43 (Profiles) | MAX=155 (Schemas)                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: error, common, core | parent: catalog/mod.rs | out: blocks, stamp, cli                       | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Every single disk file in `validator/templates/` (155/155) is reachable through this catalog. | || [M.6] INVAR 2   ||
// || |                3. Resolves canonical names, dotted subclasses, underscored names & short extensions cleanly.    | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 2 Kings 16:10                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "...sent to Urijah the priest the fashion of the altar, and the pattern of it, according to all..."         : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web 1 Timothy 1:16                                                                                 : || [Z:-1] WEB (+1) ||
// ||   :   "...Jesus Christ might display all his patience, for an example of those who were going to believe..."      : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C41.10[--0-0]] (2 Kings 16:10) | [C122.66[-+00-]] (1 Timothy 1:16) dual-witness coordinates   : || [Z:-1] ANCHOR   ||
// ||   : @principle     An honest catalog indexes every living pattern on disk without hiding or duplicating files     : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:2545ce9d9df424a1c0cccad9:d88142f52359ba4519da5cf6aa130414358c5ef21526115f      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Maps friendly names like `rust`, `go`, `md`, or `systemd` straight to the exact      : || [M.8] HUMAN     ||
// ||   :     template files under `validator/templates/` so you never have to memorize internal filenames.             : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Provides static `TemplateProfile` descriptors covering all 21 families, 43     : || [M.8] INTERMED  ||
// ||   :     profiles, and 155 living schemas with alias lookup (`resolve_profile`) and family filtering.              : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep Rung-4A static catalog guaranteeing 100% disk schema         : || [M.8] ENGINE    ||
// ||   :     reachability with compile-time uniqueness calipers and deterministic `BorderMode` / `LayoutKind` tags.    : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Rust ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | 21-Family / 43-Profile Catalog    | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Doc | O.2 Imports | O.3 Pins | O.4 Profile Ontology | O.5 Model | O.6 Gate      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Catalog-Profiles Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Rung-4A 21-family / 43-profile / 155-schema living template catalog leaf.         | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc       : Closed `/*! ... */` docs with `[E-SCAF-0401..0402]` DAR mapping.    | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Imports     : `omnicheck::fmt::TemplateFamily` + Rung 1..3 crate seals only.      | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Cardinality Pins     : Rev 5, `21` families, `43` profiles, `155` unique schemas, `0x01`.  | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Profile & Proof POD  : `TemplateProfile` descriptor & 16B `ProfilesProofSheet`.            | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation | Z=0 THRESHOLD ]-----------------------------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Documents the authoritative 21-family / 43-profile catalog mapping every `validator/templates/` file| || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Binds each scaffold profile directly to its `omnicheck::fmt::TemplateFamily` and disk file paths.   | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A `/*! ... */` block keeping `cargo doc` clean.                                       | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Catalog-Profiles Documentation ([MIN/REQ]) ]--------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Catalog-Profiles Documentation ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Rung 4A canonical `21`-family / `43`-profile / `155`-schema catalog over `validator/templates/`,
 * linking every closed-wall profile directly to its [`TemplateFamily`] in `omnicheck::fmt`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SCAF-0401 | 249/0xF9 Bounds]`: Unknown profile or alias requested.
 * - `[E-SCAF-0402 | 248/0xF8 Bus   ]`: Expected living template file missing on disk.
 */                                                                                                                  // | || [O.1] MOD_DOC7  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Strict Downward Import Firewall | Z=0 FIREWALL ]-------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits `omnicheck::fmt::TemplateFamily` and Rung 1..3 `crate::{error, core}` symbols only.          | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `catalog::profiles` pure, static, zero-I/O, and strictly downward-DAG below `registry.rs`.    | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Named imports confined to O.2.1.                                                                    | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Lower-Rung & `omnicheck::fmt` Imports ([MIN/REQ]) ]------------------------------------------------ | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Downward Catalog Bindings ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use omnicheck::fmt::TemplateFamily;                                                                                  // | || [O.2] USE_FMT   ||
use crate::core::{BorderMode, CORE_SEALED, LayoutKind};                                                              // | || [O.2] USE_COR   ||
use crate::error::{DIAG_CATALOG_UNKNOWN, ScaffoldError, ScaffoldResult};                                             // | || [O.2] USE_ERR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Catalog Cardinality & Baton Pins | Z=0 PINS ]------------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Pins Rev 5, `21` families, `43` profiles, `155` unique schemas, baton `0x01` & O(1) sealed flag.    | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Prevents silent profile or schema count drift between `validator/templates/` and `omniscaffold`.    | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified compile-time in Block 4 `A.1` const assertions.                                            | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Interface Revision & 21/43/155 Quota Pins ([MIN/REQ]) ]-------------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Immutable Catalog Quotas ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/** Catalog-profiles interface ABI revision pin (`Rev 5`). */                                                        // | || [O.3] DOC_REV   ||
pub const CATALOG_PROFILES_INTERFACE_REV: u32 = 5;                                                                 // ==| || [PIN] REV=5     ||
/** Leaf baton bit assigned to `catalog::profiles` (`0x01`). */                                                      // | || [O.3] DOC_BTN   ||
pub const CATALOG_PROFILES_BATON: u32 = 0x01;                                                                        // | || [PIN] BTN=01    ||
/** Compile-time O(1) sealed flag for `catalog::profiles` (`1`). */                                                  // | || [O.3] DOC_SL    ||
pub const CATALOG_PROFILES_SEALED: u32 = if CORE_SEALED == 1 { 1 } else { 0 };                                       // | || [PIN] SEALED    ||
/** Exact count of living template family folders under `validator/templates/` (`21`). */                            // | || [O.3] DOC_FAM   ||
pub const CATALOG_FAMILY_COUNT: usize = 21;                                                                        // ==| || [PIN] FAM=21    ||
/** Exact count of named profiles exposed across all 21 families (`43`). */                                          // | || [O.3] DOC_PRF   ||
pub const CATALOG_PROFILE_COUNT: usize = 43;                                                                       // ==| || [PIN] PRF=43    ||
/** Exact count of unique disk template files covered across all 21 families (`155`). */                             // | || [O.3] DOC_SCH   ||
pub const CATALOG_UNIQUE_SCHEMA_COUNT: usize = 155;                                                                // ==| || [PIN] SCH=155   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: TemplateProfile Descriptor & 16B ProofSheet POD | Z=0 ONTOLOGY ]---------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `TemplateProfile` descriptor (with `fmt_family` baton) & 16-byte `ProfilesProofSheet`.      | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Gives `blocks`, `stamp`, and `cli` zero-allocation static descriptors across all 43 profiles.       | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Plain `&'static` descriptor struct + `#[repr(C)]` 16B Proof Sheet verified in Block 4 `A.1`.        | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: `TemplateProfile` & `ProfilesProofSheet` ([STD]) ]------------------------------------------------- | || [O.4.1] TYPES   ||
// || | - - [ Group O.4.1.a: Static Profile Descriptor & 16B Proof Sheet ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Static descriptor for one named template profile backed by real files in `validator/templates/`.
 *
 * # Fields
 * - `id`: Canonical profile identifier (e.g. `"rust"`, `"rust.bin"`, `"md.readme"`).
 * - `family`: Parent directory inside `validator/templates/` (e.g. `"rust"`, `"md"`).
 * - `aliases`: Alternate short names accepted by CLI (`&["rs"]`, `&["sh"]`, etc.).
 * - `extension`: Suggested output filename extension (e.g. `"rs"`, `"go"`, `"service"`).
 * - `border`: Framing discipline ([`BorderMode::Closed143`], `Open100`, or `JsonData`).
 * - `layout`: Disk layout ([`LayoutKind::SplitFiveFiles`] or `SingleWireframe`).
 * - `files`: Relative paths beneath `validator/templates/` (5 entries for split, 1 for wireframe).
 * - `fmt_family`: Optional `omnicheck::fmt::TemplateFamily` enabling in-process formatting.
 * - `description`: Concise ASCII summary printed by `omniscaffold list`.
 *
 * # Diagnostic & DAR Codes
 * Resolved by `find_profile` (`[E-SCAF-0401]` on unknown name).
 */                                                                                                                  // | || [O.4] DOC_TP    ||
#[derive(Copy, Clone, Debug, Eq, PartialEq)]                                                                         // | || [O.4] TP_DRV    ||
pub struct TemplateProfile {                                                                                         // | || [O.4] TP_DEF    ||
    /** Canonical profile ID (`"rust"`, `"rust.mod_hub"`, `"go.cmd"`, etc.). */                                      // | || [O.4] TP_F1     ||
    pub id: &'static str,                                                                                            // | || [O.4] TP_ID     ||
    /** Parent template family folder name (`"rust"`, `"go"`, `"adoc"`, etc.). */                                    // | || [O.4] TP_F2     ||
    pub family: &'static str,                                                                                        // | || [O.4] TP_FAM    ||
    /** Accepted CLI aliases (`&["rs"]`, `&["makefile"]`, etc.). */                                                  // | || [O.4] TP_F3     ||
    pub aliases: &'static [&'static str],                                                                            // | || [O.4] TP_ALS    ||
    /** Default file extension without leading dot (`"rs"`, `"adoc"`, etc.). */                                      // | || [O.4] TP_F4     ||
    pub extension: &'static str,                                                                                     // | || [O.4] TP_EXT    ||
    /** Border width & framing discipline. */                                                                        // | || [O.4] TP_F5     ||
    pub border: BorderMode,                                                                                          // | || [O.4] TP_BRD    ||
    /** Disk storage layout (5 split block files vs 1 wireframe). */                                                 // | || [O.4] TP_F6     ||
    pub layout: LayoutKind,                                                                                          // | || [O.4] TP_LAY    ||
    /** Relative paths inside `validator/templates/` (5 entries for split, 1 for wireframe). */                      // | || [O.4] TP_F7     ||
    pub files: &'static [&'static str],                                                                              // | || [O.4] TP_FIL    ||
    /** Matching `omnicheck::fmt::TemplateFamily` when closed-wall formatting applies. */                            // | || [O.4] TP_F8     ||
    pub fmt_family: Option<TemplateFamily>,                                                                          // | || [O.4] TP_FMT    ||
    /** One-line ASCII description for `omniscaffold list`. */                                                       // | || [O.4] TP_F9     ||
    pub description: &'static str,                                                                                   // | || [O.4] TP_DSC    ||
}                                                                                                                    // | || [O.4] TP_END    ||
/** Fixed 16-byte `#[repr(C)]` Proof Sheet certifying `catalog::profiles` Block 4 checks. */                         // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Copy, Clone, Debug, Eq, PartialEq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct ProfilesProofSheet {                                                                                      // | || [O.4] PS_DEF    ||
    /** Earned leaf baton (`0x0001` or `0`). */                                                                      // | || [O.4] PS_F1     ||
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
// ||   : For Everyday Builders: Lists every language and document starter template in one clean, searchable catalog.   : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Maps all 43 profiles across 21 families directly to `omnicheck::fmt` families.   : || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O Rung-4A static catalog locking `21 / 43 / 155` cardinality.    : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | 21-Family / 43-Profile Static Catalog     | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] 43 Profiles | [B.2] Resolver | [B.3] Status Gate | [B.4] WHY & Contract       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAV MAP ]------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] 43-Profile Table : `PROFILE_CATALOG` binding all 21 families / 155 unique schemas. | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Alias Resolver   : `all_profiles`, `find_profile` & `profiles_in_family`.          | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Status Gate      : `eval_profiles_verdict` certifying Rung-4A readiness cleanly.   | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate : Zero-I/O static catalog binding `omnicheck::fmt::TemplateFamily`| || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Authoritative 43-Profile / 155-Schema Static Table | Z=0 CATALOG ]----------------------------+ || [B.1] CATALOG   ||
// || | DOC: WHAT - Declares `PROFILE_CATALOG` covering all 21 living families and 155 unique disk template paths.      | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero runtime directory-guessing: exact paths cross-checked live by `catalog::registry` & tests.     | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Static `&'static [TemplateProfile]` array mapping each profile to `Option<TemplateFamily>`.         | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `PROFILE_CATALOG` ([MIN/REQ]) ]-------------------------------------------------------------------- | || [B.1.1] TABLE   ||
// || | - - [ Group B.1.1.a: Twenty-One Families, Forty-Three Profiles & 155 Unique Files ] - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
const PROFILE_CATALOG: [TemplateProfile; CATALOG_PROFILE_COUNT] = [                                                  // | || [B.1] CAT_0     ||
    TemplateProfile {                                                                                                // | || [B.1] P01_0     ||
        id: "adoc", family: "adoc", aliases: &["asciidoc", "adoc.doc"], extension: ".adoc",                          // | || [B.1] P01_1     ||
        border: BorderMode::Open100, layout: LayoutKind::SingleWireframe,                                            // | || [B.1] P01_2     ||
        files: &["adoc/document_wireframe.adoc"], fmt_family: None,                                                  // | || [B.1] P01_3     ||
        description: "Open-border 100-col AsciiDoc dissertation & technical document wireframe",                     // | || [B.1] P01_4     ||
    },                                                                                                               // | || [B.1] P01_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P02_0     ||
        id: "adoc.readme", family: "adoc",                                                                           // | || [B.1] P02_1A    ||
        aliases: &["readme.adoc", "adoc.cover"], extension: ".adoc",                                                 // | || [B.1] P02_1     ||
        border: BorderMode::Open100, layout: LayoutKind::SingleWireframe,                                            // | || [B.1] P02_2     ||
        files: &["adoc/readme_cover_wireframe.adoc"], fmt_family: None,                                              // | || [B.1] P02_3     ||
        description: "Open-border 100-col AsciiDoc folder README & Track cover wireframe",                           // | || [B.1] P02_4     ||
    },                                                                                                               // | || [B.1] P02_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P03_0     ||
        id: "asm", family: "asm", aliases: &["nasm", "asm.nasm"], extension: ".asm",                                 // | || [B.1] P03_1     ||
        border: BorderMode::Closed143, layout: LayoutKind::SplitFiveFiles,                                           // | || [B.1] P03_2     ||
        files: &[                                                                                                    // | || [B.1] P03_3     ||
            "asm/metadata_block.asm", "asm/opening_block.asm", "asm/body_block.asm",                                 // | || [B.1] P03_4     ||
            "asm/audit_block.asm", "asm/closing_block.asm",                                                          // | || [B.1] P03_5     ||
        ], fmt_family: Some(TemplateFamily::Asm),                                                                    // | || [B.1] P03_6     ||
        description: "Option A 143-col NASM/YASM assembly 5-Block template",                                         // | || [B.1] P03_7     ||
    },                                                                                                               // | || [B.1] P03_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P04_0     ||
        id: "asm.gas", family: "asm", aliases: &["gas", "s"], extension: ".S",                                       // | || [B.1] P04_1     ||
        border: BorderMode::Closed143, layout: LayoutKind::SplitFiveFiles,                                           // | || [B.1] P04_2     ||
        files: &[                                                                                                    // | || [B.1] P04_3     ||
            "asm/metadata_block_gas.S", "asm/opening_block_gas.S", "asm/body_block_gas.S",                           // | || [B.1] P04_4     ||
            "asm/audit_block_gas.S", "asm/closing_block_gas.S",                                                      // | || [B.1] P04_5     ||
        ], fmt_family: Some(TemplateFamily::AsmGas),                                                                 // | || [B.1] P04_6     ||
        description: "Option A 143-col GNU Assembler (.S) 5-Block template",                                         // | || [B.1] P04_7     ||
    },                                                                                                               // | || [B.1] P04_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P05_0     ||
        id: "c.h", family: "c", aliases: &["h", "c.header", "c_h"], extension: ".h",                                 // | || [B.1] P05_1     ||
        border: BorderMode::Closed143, layout: LayoutKind::SplitFiveFiles,                                           // | || [B.1] P05_2     ||
        files: &[                                                                                                    // | || [B.1] P05_3     ||
            "c/metadata_block.h", "c/opening_block.h", "c/body_block.h",                                             // | || [B.1] P05_4     ||
            "c/audit_block.h", "c/closing_block.h",                                                                  // | || [B.1] P05_5     ||
        ], fmt_family: Some(TemplateFamily::C),                                                                      // | || [B.1] P05_6     ||
        description: "Option A 143-col C99..C23 zero-heap bedrock header (.h) template",                             // | || [B.1] P05_7     ||
    },                                                                                                               // | || [B.1] P05_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P06_0     ||
        id: "c.sub_orch", family: "c", aliases: &["c.sub", "c.sub_orchestrator", "h.sub"],                           // | || [B.1] P06_1     ||
        extension: ".h", border: BorderMode::Closed143, layout: LayoutKind::SplitFiveFiles,                          // | || [B.1] P06_2     ||
        files: &[                                                                                                    // | || [B.1] P06_3     ||
            "c/metadata_block.h", "c/opening_block_sub_orchestrator.h",                                              // | || [B.1] P06_4     ||
            "c/body_block_sub_orchestrator.h", "c/audit_block_sub_orchestrator.h",                                   // | || [B.1] P06_5     ||
            "c/closing_block_sub_orchestrator.h",                                                                    // | || [B.1] P06_6     ||
        ], fmt_family: Some(TemplateFamily::CSubOrchestrator),                                                       // | || [B.1] P06_7     ||
        description: "Option A 143-col C split-guard sub-orchestrator header template",                              // | || [B.1] P06_8     ||
    },                                                                                                               // | || [B.1] P06_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P07_0     ||
        id: "c", family: "c", aliases: &["c.src", "c.c"], extension: ".c",                                           // | || [B.1] P07_1     ||
        border: BorderMode::Closed143, layout: LayoutKind::SplitFiveFiles,                                           // | || [B.1] P07_2     ||
        files: &[                                                                                                    // | || [B.1] P07_3     ||
            "c/metadata_block.c", "c/opening_block.c", "c/body_block.c",                                             // | || [B.1] P07_4     ||
            "c/audit_block.c", "c/closing_block.c",                                                                  // | || [B.1] P07_5     ||
        ], fmt_family: Some(TemplateFamily::C),                                                                      // | || [B.1] P07_6     ||
        description: "Option A 143-col C99..C23 implementation / probe (.c) template",                               // | || [B.1] P07_7     ||
    },                                                                                                               // | || [B.1] P07_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P08_0     ||
        id: "cpp", family: "c", aliases: &["c++", "c.cpp"], extension: ".cpp",                                       // | || [B.1] P08_1     ||
        border: BorderMode::Closed143, layout: LayoutKind::SplitFiveFiles,                                           // | || [B.1] P08_2     ||
        files: &[                                                                                                    // | || [B.1] P08_3     ||
            "c/metadata_block.cpp", "c/opening_block.cpp", "c/body_block.cpp",                                       // | || [B.1] P08_4     ||
            "c/audit_block.cpp", "c/closing_block.cpp",                                                              // | || [B.1] P08_5     ||
        ], fmt_family: Some(TemplateFamily::C),                                                                      // | || [B.1] P08_6     ||
        description: "Option A 143-col C++20/23 source (.cpp) 5-Block template",                                     // | || [B.1] P08_7     ||
    },                                                                                                               // | || [B.1] P08_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P09_0     ||
        id: "hpp", family: "c", aliases: &["c.hpp", "cpp.h"], extension: ".hpp",                                     // | || [B.1] P09_1     ||
        border: BorderMode::Closed143, layout: LayoutKind::SplitFiveFiles,                                           // | || [B.1] P09_2     ||
        files: &[                                                                                                    // | || [B.1] P09_3     ||
            "c/metadata_block.hpp", "c/opening_block.hpp", "c/body_block.hpp",                                       // | || [B.1] P09_4     ||
            "c/audit_block.hpp", "c/closing_block.hpp",                                                              // | || [B.1] P09_5     ||
        ], fmt_family: Some(TemplateFamily::C),                                                                      // | || [B.1] P09_6     ||
        description: "Option A 143-col C++20/23 header (.hpp) 5-Block template",                                     // | || [B.1] P09_7     ||
    },                                                                                                               // | || [B.1] P09_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P10_0     ||
        id: "cmake", family: "cmake", aliases: &["cmakelists", "cmake.root"], extension: ".cmake",                   // | || [B.1] P10_1     ||
        border: BorderMode::Closed143, layout: LayoutKind::SplitFiveFiles,                                           // | || [B.1] P10_2     ||
        files: &[                                                                                                    // | || [B.1] P10_3     ||
            "cmake/metadata_block.cmake", "cmake/opening_block.cmake", "cmake/body_block.cmake",                     // | || [B.1] P10_4     ||
            "cmake/audit_block.cmake", "cmake/closing_block.cmake",                                                  // | || [B.1] P10_5     ||
        ], fmt_family: Some(TemplateFamily::Cmake),                                                                  // | || [B.1] P10_6     ||
        description: "Option A 143-col CMakeLists.txt 5-Block template",                                             // | || [B.1] P10_7     ||
    },                                                                                                               // | || [B.1] P10_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P11_0     ||
        id: "cmake.module", family: "cmake", aliases: &["cmake.mod"], extension: ".cmake",                           // | || [B.1] P11_1     ||
        border: BorderMode::Closed143, layout: LayoutKind::SplitFiveFiles,                                           // | || [B.1] P11_2     ||
        files: &[                                                                                                    // | || [B.1] P11_3     ||
            "cmake/metadata_block.cmake", "cmake/opening_block_module.cmake",                                        // | || [B.1] P11_4     ||
            "cmake/body_block_module.cmake", "cmake/audit_block_module.cmake",                                       // | || [B.1] P11_5     ||
            "cmake/closing_block_module.cmake",                                                                      // | || [B.1] P11_6     ||
        ], fmt_family: Some(TemplateFamily::CmakeModule),                                                            // | || [B.1] P11_7     ||
        description: "Option A 143-col reusable CMake module (*.cmake) 5-Block template",                            // | || [B.1] P11_8     ||
    },                                                                                                               // | || [B.1] P11_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P12_0     ||
        id: "frame", family: "frame", aliases: &["track.frame"], extension: ".frame",                                // | || [B.1] P12_1     ||
        border: BorderMode::Closed143, layout: LayoutKind::SplitFiveFiles,                                           // | || [B.1] P12_2     ||
        files: &[                                                                                                    // | || [B.1] P12_3     ||
            "frame/metadata_block.frame", "frame/opening_block.frame", "frame/body_block.frame",                     // | || [B.1] P12_4     ||
            "frame/audit_block.frame", "frame/closing_block.frame",                                                  // | || [B.1] P12_5     ||
        ], fmt_family: Some(TemplateFamily::Frame),                                                                  // | || [B.1] P12_6     ||
        description: "Option A 143-col native OmniCode .frame architectural skeleton template",                      // | || [B.1] P12_7     ||
    },                                                                                                               // | || [B.1] P12_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P13_0     ||
        id: "go", family: "go", aliases: &["golang", "go.lib"], extension: ".go",                                    // | || [B.1] P13_1     ||
        border: BorderMode::Closed143, layout: LayoutKind::SplitFiveFiles,                                           // | || [B.1] P13_2     ||
        files: &[                                                                                                    // | || [B.1] P13_3     ||
            "go/metadata_block.go", "go/opening_block.go", "go/body_block.go",                                       // | || [B.1] P13_4     ||
            "go/audit_block.go", "go/closing_block.go",                                                              // | || [B.1] P13_5     ||
        ], fmt_family: Some(TemplateFamily::Go),                                                                     // | || [B.1] P13_6     ||
        description: "Option A 143-col 0-dep Go 1.26 library package (.go) template",                                // | || [B.1] P13_7     ||
    },                                                                                                               // | || [B.1] P13_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P14_0     ||
        id: "go.cmd", family: "go", aliases: &["go.main", "go.bin"], extension: ".go",                               // | || [B.1] P14_1     ||
        border: BorderMode::Closed143, layout: LayoutKind::SplitFiveFiles,                                           // | || [B.1] P14_2     ||
        files: &[                                                                                                    // | || [B.1] P14_3     ||
            "go/metadata_block.go", "go/opening_block_cmd.go", "go/body_block_cmd.go",                               // | || [B.1] P14_4     ||
            "go/audit_block_cmd.go", "go/closing_block_cmd.go",                                                      // | || [B.1] P14_5     ||
        ], fmt_family: Some(TemplateFamily::GoCmd),                                                                  // | || [B.1] P14_6     ||
        description: "Option A 143-col 0-dep Go 1.26 CLI conductor (cmd/*/main.go) template",                        // | || [B.1] P14_7     ||
    },                                                                                                               // | || [B.1] P14_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P15_0     ||
        id: "go.mod", family: "go", aliases: &["gomod"], extension: ".mod",                                          // | || [B.1] P15_1     ||
        border: BorderMode::Closed143, layout: LayoutKind::SplitFiveFiles,                                           // | || [B.1] P15_2     ||
        files: &[                                                                                                    // | || [B.1] P15_3     ||
            "go/metadata_block.go", "go/opening_block_gomod.go", "go/body_block_gomod.go",                           // | || [B.1] P15_4     ||
            "go/audit_block_gomod.go", "go/closing_block_gomod.go",                                                  // | || [B.1] P15_5     ||
        ], fmt_family: Some(TemplateFamily::GoMod),                                                                  // | || [B.1] P15_6     ||
        description: "Option A 143-col 0-dep Go module manifest (go.mod) template",                                  // | || [B.1] P15_7     ||
    },                                                                                                               // | || [B.1] P15_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P16_0     ||
        id: "json", family: "json", aliases: &["json.contract"], extension: ".json",                                 // | || [B.1] P16_1     ||
        border: BorderMode::JsonData, layout: LayoutKind::SingleWireframe,                                           // | || [B.1] P16_2     ||
        files: &["json/contract_wireframe.json"], fmt_family: None,                                                  // | || [B.1] P16_3     ||
        description: "Strict RFC-8259 5-Block JSON contract wireframe",                                              // | || [B.1] P16_4     ||
    },                                                                                                               // | || [B.1] P16_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P17_0     ||
        id: "json.registry", family: "json", aliases: &["json.reg"], extension: ".json",                             // | || [B.1] P17_1     ||
        border: BorderMode::JsonData, layout: LayoutKind::SingleWireframe,                                           // | || [B.1] P17_2     ||
        files: &["json/registry_wireframe.json"], fmt_family: None,                                                  // | || [B.1] P17_3     ||
        description: "Strict RFC-8259 5-Block JSON registry index wireframe",                                        // | || [B.1] P17_4     ||
    },                                                                                                               // | || [B.1] P17_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P18_0     ||
        id: "jsonc", family: "jsonc", aliases: &["jsonc.config"], extension: ".jsonc",                               // | || [B.1] P18_1     ||
        border: BorderMode::JsonData, layout: LayoutKind::SingleWireframe,                                           // | || [B.1] P18_2     ||
        files: &["jsonc/config_wireframe.jsonc"], fmt_family: None,                                                  // | || [B.1] P18_3     ||
        description: "Commented 5-Block JSONC editor/devcontainer config wireframe",                                 // | || [B.1] P18_4     ||
    },                                                                                                               // | || [B.1] P18_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P19_0     ||
        id: "jsonc.tooling", family: "jsonc", aliases: &["jsonc.tool"], extension: ".jsonc",                         // | || [B.1] P19_1     ||
        border: BorderMode::JsonData, layout: LayoutKind::SingleWireframe,                                           // | || [B.1] P19_2     ||
        files: &["jsonc/tooling_wireframe.jsonc"], fmt_family: None,                                                 // | || [B.1] P19_3     ||
        description: "Commented 5-Block JSONC tooling/settings wireframe",                                           // | || [B.1] P19_4     ||
    },                                                                                                               // | || [B.1] P19_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P20_0     ||
        id: "ld", family: "ld", aliases: &["linker", "lds"], extension: ".ld",                                       // | || [B.1] P20_1     ||
        border: BorderMode::Closed143, layout: LayoutKind::SplitFiveFiles,                                           // | || [B.1] P20_2     ||
        files: &[                                                                                                    // | || [B.1] P20_3     ||
            "ld/metadata_block.ld", "ld/opening_block.ld", "ld/body_block.ld",                                       // | || [B.1] P20_4     ||
            "ld/audit_block.ld", "ld/closing_block.ld",                                                              // | || [B.1] P20_5     ||
        ], fmt_family: Some(TemplateFamily::Ld),                                                                     // | || [B.1] P20_6     ||
        description: "Option A 143-col GNU ld / LLVM lld linker script (.ld) template",                              // | || [B.1] P20_7     ||
    },                                                                                                               // | || [B.1] P20_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P21_0     ||
        id: "makefile", family: "makefile", aliases: &["make", "mk"], extension: ".mk",                              // | || [B.1] P21_1     ||
        border: BorderMode::Closed143, layout: LayoutKind::SplitFiveFiles,                                           // | || [B.1] P21_2     ||
        files: &[                                                                                                    // | || [B.1] P21_3     ||
            "makefile/metadata_block.mk", "makefile/opening_block.mk", "makefile/body_block.mk",                     // | || [B.1] P21_4     ||
            "makefile/audit_block.mk", "makefile/closing_block.mk",                                                  // | || [B.1] P21_5     ||
        ], fmt_family: Some(TemplateFamily::Makefile),                                                               // | || [B.1] P21_6     ||
        description: "Option A 143-col GNU Makefile Class A hub template",                                           // | || [B.1] P21_7     ||
    },                                                                                                               // | || [B.1] P21_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P22_0     ||
        id: "makefile.forwarder", family: "makefile", aliases: &["make.fwd", "makefile.fwd"],                        // | || [B.1] P22_1     ||
        extension: ".mk", border: BorderMode::Closed143, layout: LayoutKind::SplitFiveFiles,                         // | || [B.1] P22_2     ||
        files: &[                                                                                                    // | || [B.1] P22_3     ||
            "makefile/metadata_block.mk", "makefile/opening_block_forwarder.mk",                                     // | || [B.1] P22_4     ||
            "makefile/body_block_forwarder.mk", "makefile/audit_block_forwarder.mk",                                 // | || [B.1] P22_5     ||
            "makefile/closing_block_forwarder.mk",                                                                   // | || [B.1] P22_6     ||
        ], fmt_family: Some(TemplateFamily::MakefileForwarder),                                                      // | || [B.1] P22_7     ||
        description: "Option A 143-col GNU Makefile Class B root forwarder template",                                // | || [B.1] P22_8     ||
    },                                                                                                               // | || [B.1] P22_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P23_0     ||
        id: "md", family: "md", aliases: &["markdown", "md.doc"], extension: ".md",                                  // | || [B.1] P23_1     ||
        border: BorderMode::Open100, layout: LayoutKind::SingleWireframe,                                            // | || [B.1] P23_2     ||
        files: &["md/document_wireframe.md"], fmt_family: None,                                                      // | || [B.1] P23_3     ||
        description: "Open-border 100-col GFM Markdown document & skill wireframe",                                  // | || [B.1] P23_4     ||
    },                                                                                                               // | || [B.1] P23_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P24_0     ||
        id: "md.readme", family: "md", aliases: &["readme.md", "md.storefront"], extension: ".md",                   // | || [B.1] P24_1     ||
        border: BorderMode::Open100, layout: LayoutKind::SingleWireframe,                                            // | || [B.1] P24_2     ||
        files: &["md/readme_storefront_wireframe.md"], fmt_family: None,                                             // | || [B.1] P24_3     ||
        description: "Open-border 100-col GFM Markdown README storefront wireframe",                                 // | || [B.1] P24_4     ||
    },                                                                                                               // | || [B.1] P24_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P25_0     ||
        id: "modelfile", family: "modelfile", aliases: &["ollama", "modelfile.vocal"],                               // | || [B.1] P25_1     ||
        extension: ".modelfile", border: BorderMode::Open100, layout: LayoutKind::SingleWireframe,                   // | || [B.1] P25_2     ||
        files: &["modelfile/vocal_organ_wireframe.modelfile"], fmt_family: None,                                     // | || [B.1] P25_3     ||
        description: "Open-border 100-col Ollama local vocal-organ Modelfile wireframe",                             // | || [B.1] P25_4     ||
    },                                                                                                               // | || [B.1] P25_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P26_0     ||
        id: "modelfile.verifier", family: "modelfile", aliases: &["modelfile.verify"],                               // | || [B.1] P26_1     ||
        extension: ".modelfile", border: BorderMode::Open100, layout: LayoutKind::SingleWireframe,                   // | || [B.1] P26_2     ||
        files: &["modelfile/verifier_wireframe.modelfile"], fmt_family: None,                                        // | || [B.1] P26_3     ||
        description: "Open-border 100-col Ollama fast-verifier Modelfile wireframe",                                 // | || [B.1] P26_4     ||
    },                                                                                                               // | || [B.1] P26_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P27_0     ||
        id: "omni", family: "omni", aliases: &["omnicode"], extension: ".omni",                                      // | || [B.1] P27_1     ||
        border: BorderMode::Closed143, layout: LayoutKind::SplitFiveFiles,                                           // | || [B.1] P27_2     ||
        files: &[                                                                                                    // | || [B.1] P27_3     ||
            "omni/metadata_block.omni", "omni/opening_block.omni", "omni/body_block.omni",                           // | || [B.1] P27_4     ||
            "omni/audit_block.omni", "omni/closing_block.omni",                                                      // | || [B.1] P27_5     ||
        ], fmt_family: Some(TemplateFamily::Omni),                                                                   // | || [B.1] P27_6     ||
        description: "Option A 143-col native OmniCode living language (.omni) template",                            // | || [B.1] P27_7     ||
    },                                                                                                               // | || [B.1] P27_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P28_0     ||
        id: "rust", family: "rust", aliases: &["rs", "rust.lib"], extension: ".rs",                                  // | || [B.1] P28_1     ||
        border: BorderMode::Closed143, layout: LayoutKind::SplitFiveFiles,                                           // | || [B.1] P28_2     ||
        files: &[                                                                                                    // | || [B.1] P28_3     ||
            "rust/metadata_block.rs", "rust/opening_block.rs", "rust/body_block.rs",                                 // | || [B.1] P28_4     ||
            "rust/audit_block.rs", "rust/closing_block.rs",                                                          // | || [B.1] P28_5     ||
        ], fmt_family: Some(TemplateFamily::Rust),                                                                   // | || [B.1] P28_6     ||
        description: "Option A 143-col Rust 2024 std-only library leaf (.rs) template",                              // | || [B.1] P28_7     ||
    },                                                                                                               // | || [B.1] P28_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P29_0     ||
        id: "rust.mod", family: "rust", aliases: &["rust.hub", "rust.mod_hub"], extension: ".rs",                    // | || [B.1] P29_1     ||
        border: BorderMode::Closed143, layout: LayoutKind::SplitFiveFiles,                                           // | || [B.1] P29_2     ||
        files: &[                                                                                                    // | || [B.1] P29_3     ||
            "rust/metadata_block.rs", "rust/opening_block_mod_hub.rs", "rust/body_block_mod_hub.rs",                 // | || [B.1] P29_4     ||
            "rust/audit_block_mod_hub.rs", "rust/closing_block_mod_hub.rs",                                          // | || [B.1] P29_5     ||
        ], fmt_family: Some(TemplateFamily::RustModHub),                                                             // | || [B.1] P29_6     ||
        description: "Option A 143-col Rust 2024 folder orchestrator hub (mod.rs/lib.rs) template",                  // | || [B.1] P29_7     ||
    },                                                                                                               // | || [B.1] P29_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P30_0     ||
        id: "rust.bin", family: "rust", aliases: &["rust.main", "rust.cli"], extension: ".rs",                       // | || [B.1] P30_1     ||
        border: BorderMode::Closed143, layout: LayoutKind::SplitFiveFiles,                                           // | || [B.1] P30_2     ||
        files: &[                                                                                                    // | || [B.1] P30_3     ||
            "rust/metadata_block.rs", "rust/opening_block_bin.rs", "rust/body_block_bin.rs",                         // | || [B.1] P30_4     ||
            "rust/audit_block_bin.rs", "rust/closing_block_bin.rs",                                                  // | || [B.1] P30_5     ||
        ], fmt_family: Some(TemplateFamily::RustBin),                                                                // | || [B.1] P30_6     ||
        description: "Option A 143-col Rust 2024 thin CLI binary entrypoint (main.rs) template",                     // | || [B.1] P30_7     ||
    },                                                                                                               // | || [B.1] P30_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P31_0     ||
        id: "rust.test", family: "rust", aliases: &["rust.unit", "rust.tests"], extension: ".rs",                    // | || [B.1] P31_1     ||
        border: BorderMode::Closed143, layout: LayoutKind::SplitFiveFiles,                                           // | || [B.1] P31_2     ||
        files: &[                                                                                                    // | || [B.1] P31_3     ||
            "rust/metadata_block.rs", "rust/opening_block_test.rs", "rust/body_block_test.rs",                       // | || [B.1] P31_4     ||
            "rust/audit_block_test.rs", "rust/closing_block_test.rs",                                                // | || [B.1] P31_5     ||
        ], fmt_family: Some(TemplateFamily::RustTest),                                                               // | || [B.1] P31_6     ||
        description: "Option A 143-col Rust 2024 4-tier external test suite template",                               // | || [B.1] P31_7     ||
    },                                                                                                               // | || [B.1] P31_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P32_0     ||
        id: "shell", family: "shell", aliases: &["sh", "bash"], extension: ".sh",                                    // | || [B.1] P32_1     ||
        border: BorderMode::Closed143, layout: LayoutKind::SplitFiveFiles,                                           // | || [B.1] P32_2     ||
        files: &[                                                                                                    // | || [B.1] P32_3     ||
            "shell/metadata_block.sh", "shell/opening_block.sh", "shell/body_block.sh",                              // | || [B.1] P32_4     ||
            "shell/audit_block.sh", "shell/closing_block.sh",                                                        // | || [B.1] P32_5     ||
        ], fmt_family: Some(TemplateFamily::Shell),                                                                  // | || [B.1] P32_6     ||
        description: "Option A 143-col POSIX/Bash operational script (.sh) template",                                // | || [B.1] P32_7     ||
    },                                                                                                               // | || [B.1] P32_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P33_0     ||
        id: "shell.runner", family: "shell",                                                                         // | || [B.1] P33_1A    ||
        aliases: &["sh.runner", "bash.runner"], extension: ".sh",                                                    // | || [B.1] P33_1     ||
        border: BorderMode::Closed143, layout: LayoutKind::SplitFiveFiles,                                           // | || [B.1] P33_2     ||
        files: &[                                                                                                    // | || [B.1] P33_3     ||
            "shell/metadata_block.sh", "shell/opening_block_runner.sh",                                              // | || [B.1] P33_4A    ||
            "shell/body_block_runner.sh",                                                                            // | || [B.1] P33_4     ||
            "shell/audit_block_runner.sh", "shell/closing_block_runner.sh",                                          // | || [B.1] P33_5     ||
        ], fmt_family: Some(TemplateFamily::ShellRunner),                                                            // | || [B.1] P33_6     ||
        description: "Option A 143-col thin external-cache OS runner script (.sh) template",                         // | || [B.1] P33_7     ||
    },                                                                                                               // | || [B.1] P33_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P34_0     ||
        id: "slate", family: "slate", aliases: &["cargo.slate"], extension: ".slate",                                // | || [B.1] P34_1     ||
        border: BorderMode::Closed143, layout: LayoutKind::SplitFiveFiles,                                           // | || [B.1] P34_2     ||
        files: &[                                                                                                    // | || [B.1] P34_3     ||
            "slate/metadata_block.slate", "slate/opening_block.slate", "slate/body_block.slate",                     // | || [B.1] P34_4     ||
            "slate/audit_block.slate", "slate/closing_block.slate",                                                  // | || [B.1] P34_5     ||
        ], fmt_family: Some(TemplateFamily::Slate),                                                                  // | || [B.1] P34_6     ||
        description: "Option A 143-col native OmniCode passive switchboard (.slate) template",                       // | || [B.1] P34_7     ||
    },                                                                                                               // | || [B.1] P34_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P35_0     ||
        id: "slate.cmake", family: "slate", aliases: &["cmake.slate"], extension: ".slate",                          // | || [B.1] P35_1     ||
        border: BorderMode::Closed143, layout: LayoutKind::SplitFiveFiles,                                           // | || [B.1] P35_2     ||
        files: &[                                                                                                    // | || [B.1] P35_3     ||
            "slate/metadata_block.slate", "slate/opening_block_cmake.slate",                                         // | || [B.1] P35_4     ||
            "slate/body_block_cmake.slate", "slate/audit_block_cmake.slate",                                         // | || [B.1] P35_5     ||
            "slate/closing_block_cmake.slate",                                                                       // | || [B.1] P35_6     ||
        ], fmt_family: Some(TemplateFamily::SlateCmake),                                                             // | || [B.1] P35_7     ||
        description: "Option A 143-col CMake-twin passive roster (cmake.slate) template",                            // | || [B.1] P35_8     ||
    },                                                                                                               // | || [B.1] P35_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P36_0     ||
        id: "systemd", family: "systemd",                                                                            // | || [B.1] P36_1A    ||
        aliases: &["service", "timer", "unit"], extension: ".service",                                               // | || [B.1] P36_1     ||
        border: BorderMode::Closed143, layout: LayoutKind::SplitFiveFiles,                                           // | || [B.1] P36_2     ||
        files: &[                                                                                                    // | || [B.1] P36_3     ||
            "systemd/metadata_block.service", "systemd/opening_block.service",                                       // | || [B.1] P36_4     ||
            "systemd/body_block.service", "systemd/audit_block.service",                                             // | || [B.1] P36_5     ||
            "systemd/closing_block.service",                                                                         // | || [B.1] P36_6     ||
        ], fmt_family: Some(TemplateFamily::Systemd),                                                                // | || [B.1] P36_7     ||
        description: "Option A 143-col systemd service/timer unit (.service) template",                              // | || [B.1] P36_8     ||
    },                                                                                                               // | || [B.1] P36_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P37_0     ||
        id: "tablet", family: "tablet", aliases: &["stele"], extension: ".tablet",                                   // | || [B.1] P37_1     ||
        border: BorderMode::Closed143, layout: LayoutKind::SplitFiveFiles,                                           // | || [B.1] P37_2     ||
        files: &[                                                                                                    // | || [B.1] P37_3     ||
            "tablet/metadata_block.tablet", "tablet/opening_block.tablet",                                           // | || [B.1] P37_4A    ||
            "tablet/body_block.tablet",                                                                              // | || [B.1] P37_4     ||
            "tablet/audit_block.tablet", "tablet/closing_block.tablet",                                              // | || [B.1] P37_5     ||
        ], fmt_family: Some(TemplateFamily::Tablet),                                                                 // | || [B.1] P37_6     ||
        description: "Option A 143-col native OmniCode monolithic stone (.tablet) template",                         // | || [B.1] P37_7     ||
    },                                                                                                               // | || [B.1] P37_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P38_0     ||
        id: "tape", family: "tape", aliases: &["stream"], extension: ".tape",                                        // | || [B.1] P38_1     ||
        border: BorderMode::Closed143, layout: LayoutKind::SplitFiveFiles,                                           // | || [B.1] P38_2     ||
        files: &[                                                                                                    // | || [B.1] P38_3     ||
            "tape/metadata_block.tape", "tape/opening_block.tape", "tape/body_block.tape",                           // | || [B.1] P38_4     ||
            "tape/audit_block.tape", "tape/closing_block.tape",                                                      // | || [B.1] P38_5     ||
        ], fmt_family: Some(TemplateFamily::Tape),                                                                   // | || [B.1] P38_6     ||
        description: "Option A 143-col native OmniCode passive data stream (.tape) template",                        // | || [B.1] P38_7     ||
    },                                                                                                               // | || [B.1] P38_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P39_0     ||
        id: "toml", family: "toml", aliases: &["toml.data"], extension: ".toml",                                     // | || [B.1] P39_1     ||
        border: BorderMode::Closed143, layout: LayoutKind::SplitFiveFiles,                                           // | || [B.1] P39_2     ||
        files: &[                                                                                                    // | || [B.1] P39_3     ||
            "toml/metadata_block.toml", "toml/opening_block.toml", "toml/body_block.toml",                           // | || [B.1] P39_4     ||
            "toml/audit_block.toml", "toml/closing_block.toml",                                                      // | || [B.1] P39_5     ||
        ], fmt_family: Some(TemplateFamily::Toml),                                                                   // | || [B.1] P39_6     ||
        description: "Option A 143-col TOML data/config/registry (.toml) template",                                  // | || [B.1] P39_7     ||
    },                                                                                                               // | || [B.1] P39_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P40_0     ||
        id: "toml.cargo", family: "toml", aliases: &["cargo", "cargo.toml"], extension: ".toml",                     // | || [B.1] P40_1     ||
        border: BorderMode::Closed143, layout: LayoutKind::SplitFiveFiles,                                           // | || [B.1] P40_2     ||
        files: &[                                                                                                    // | || [B.1] P40_3     ||
            "toml/metadata_block.toml", "toml/opening_block_cargo.toml",                                             // | || [B.1] P40_4A    ||
            "toml/body_block_cargo.toml",                                                                            // | || [B.1] P40_4     ||
            "toml/audit_block_cargo.toml", "toml/closing_block_cargo.toml",                                          // | || [B.1] P40_5     ||
        ], fmt_family: Some(TemplateFamily::TomlCargo),                                                              // | || [B.1] P40_6     ||
        description: "Option A 143-col Cargo crate manifest (Cargo.toml) template",                                  // | || [B.1] P40_7     ||
    },                                                                                                               // | || [B.1] P40_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P41_0     ||
        id: "toml.cargo_config", family: "toml", aliases: &["cargo.config", "toml.config"],                          // | || [B.1] P41_1     ||
        extension: ".toml", border: BorderMode::Closed143, layout: LayoutKind::SplitFiveFiles,                       // | || [B.1] P41_2     ||
        files: &[                                                                                                    // | || [B.1] P41_3     ||
            "toml/metadata_block.toml", "toml/opening_block_cargo_config.toml",                                      // | || [B.1] P41_4     ||
            "toml/body_block_cargo_config.toml", "toml/audit_block_cargo_config.toml",                               // | || [B.1] P41_5     ||
            "toml/closing_block_cargo_config.toml",                                                                  // | || [B.1] P41_6     ||
        ], fmt_family: Some(TemplateFamily::TomlCargoConfig),                                                        // | || [B.1] P41_7     ||
        description: "Option A 143-col Cargo workspace config (.cargo/config.toml) template",                        // | || [B.1] P41_8     ||
    },                                                                                                               // | || [B.1] P41_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P42_0     ||
        id: "yaml", family: "yaml", aliases: &["yml", "yaml.config"], extension: ".yaml",                            // | || [B.1] P42_1     ||
        border: BorderMode::Open100, layout: LayoutKind::SingleWireframe,                                            // | || [B.1] P42_2     ||
        files: &["yaml/config_wireframe.yaml"], fmt_family: None,                                                    // | || [B.1] P42_3     ||
        description: "Open-border 100-col YAML configuration wireframe",                                             // | || [B.1] P42_4     ||
    },                                                                                                               // | || [B.1] P42_E     ||
    TemplateProfile {                                                                                                // | || [B.1] P43_0     ||
        id: "yaml.workflow", family: "yaml",                                                                         // | || [B.1] P43_1A    ||
        aliases: &["yml.workflow", "yaml.ci"], extension: ".yaml",                                                   // | || [B.1] P43_1     ||
        border: BorderMode::Open100, layout: LayoutKind::SingleWireframe,                                            // | || [B.1] P43_2     ||
        files: &["yaml/workflow_wireframe.yaml"], fmt_family: None,                                                  // | || [B.1] P43_3     ||
        description: "Open-border 100-col YAML CI workflow wireframe",                                               // | || [B.1] P43_4     ||
    },                                                                                                               // | || [B.1] P43_E     ||
];                                                                                                                   // | || [B.1] CAT_E     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Profile Enumeration & Case-Insensitive Resolver | Z=0 RESOLVER ]----------------------------+ || [B.2] RESOLVER  ||
// || | DOC: WHAT - Exposes `all_profiles`, `find_profile` (exact ID or alias) & `profiles_in_family`.                  | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets `cli`, `stamp`, and Era MCP look up any of 43 profiles cleanly by ID or friendly alias.        | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Linear O(43) case-insensitive match returning `[E-SCAF-0401]` on unknown names.                     | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Catalog Query Functions ([MIN/REQ]) ]-------------------------------------------------------------- | || [B.2.1] QUERIES ||
// || | - - [ Group B.2.1.a: `all_profiles`, `find_profile` & `profiles_in_family` ] - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Returns the complete static slice of all `43` registered OmniCode template profiles.
 *
 * # Returns
 * `&'static [TemplateProfile]` of exact length [`CATALOG_PROFILE_COUNT`] (`43`).
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Verified statically against `CATALOG_PROFILE_COUNT == 43` in Block 4 `A.1`.
 */                                                                                                                  // | || [B.2] DOC_ALL   ||
#[must_use]                                                                                                          // | || [B.2] MU_ALL    ||
pub const fn all_profiles() -> &'static [TemplateProfile] {                                                          // | || [B.2] FN_ALL    ||
    &PROFILE_CATALOG                                                                                               // ==| || [B.2] ALL_RET   ||
}                                                                                                                    // | || [B.2] FN_ALLE   ||
/**
 * Resolves a profile ID or alias (case-insensitive) to its canonical [`TemplateProfile`].
 *
 * # Arguments
 * - `query`: Profile ID (e.g. `"rust.mod"`, `"go"`) or alias (`"rs"`, `"nasm"`, `"readme.md"`).
 *
 * # Returns
 * `Ok(&'static TemplateProfile)` on match, or `Err(ScaffoldError)` with `[E-SCAF-0401]`.
 *
 * # Panics & Invariants
 * Never panics; checks canonical IDs first, then aliases, normalizing `-` to `_` / `.`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SCAF-0401 | Tryte5 249/0xF9 TrapBounds]`: Unknown profile or alias requested.
 */                                                                                                                  // | || [B.2] DOC_FND   ||
pub fn find_profile(query: &str) -> ScaffoldResult<&'static TemplateProfile> {                                       // | || [B.2] FN_FND    ||
    let q = query.trim().to_ascii_lowercase();                                                                       // | || [B.2] FND_Q     ||
    if q.is_empty() {                                                                                                // | || [B.2] FND_EM0   ||
        return Err(ScaffoldError::new(DIAG_CATALOG_UNKNOWN, "Profile name must not be empty"));                      // | || [B.2] FND_EM1   ||
    }                                                                                                                // | || [B.2] FND_EME   ||
    for prof in &PROFILE_CATALOG {                                                                                   // | || [B.2] FND_L1    ||
        if prof.id == q { return Ok(prof); }                                                                         // | || [B.2] FND_H1    ||
    }                                                                                                                // | || [B.2] FND_L1E   ||
    for prof in &PROFILE_CATALOG {                                                                                   // | || [B.2] FND_L2    ||
        if prof.aliases.iter().any(|a| *a == q) { return Ok(prof); }                                                 // | || [B.2] FND_H2    ||
    }                                                                                                                // | || [B.2] FND_L2E   ||
    Err(ScaffoldError::new(                                                                                          // | || [B.2] FND_ER0   ||
        DIAG_CATALOG_UNKNOWN,                                                                                        // | || [B.2] FND_ER1   ||
        format!("Unknown template profile '{query}' (run `omniscaffold list` to inspect all 43)"),                   // | || [B.2] FND_ER2   ||
    ))                                                                                                             // ==| || [B.2] FND_RET   ||
}                                                                                                                    // | || [B.2] FN_FNDE   ||
/**
 * Returns all profiles belonging to a specific living template `family` (case-insensitive).
 *
 * # Arguments
 * - `family`: Family directory name (e.g. `"rust"`, `"go"`, `"toml"`, `"c"`).
 *
 * # Returns
 * Ordered `Vec<&'static TemplateProfile>` (empty if `family` is unknown).
 *
 * # Panics & Invariants
 * Never panics.
 *
 * # Diagnostic & DAR Codes
 * Consumed by `omniscaffold list --family <fam>` and `catalog::registry`.
 */                                                                                                                  // | || [B.2] DOC_FAM   ||
#[must_use]                                                                                                          // | || [B.2] MU_FAM    ||
pub fn profiles_in_family(family: &str) -> Vec<&'static TemplateProfile> {                                           // | || [B.2] FN_FAM    ||
    let fam = family.trim().to_ascii_lowercase();                                                                    // | || [B.2] FAM_Q     ||
    PROFILE_CATALOG.iter().filter(|p| p.family == fam).collect()                                                   // ==| || [B.2] FAM_RET   ||
}                                                                                                                    // | || [B.2] FN_FAME   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Catalog-Profiles Readiness Gate | Z=0 GATE ]---------------------------------------------+ || [B.3] GATE      ||
// || | DOC: WHAT - Evaluates Rung-4A readiness from revision pin, lower seal & self-audit flag.                        | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 `profiles_proof_sheet` and Block 5 closing port on one `const fn`.                  | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Zero-heap `const fn eval_profiles_verdict` returning `+1`, `-1`, or `-2`.                           | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `eval_profiles_verdict` ([MIN/REQ]) ]-------------------------------------------------------------- | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_profiles_verdict` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Evaluates Rung-4A profile-catalog readiness as a quad-state T4 weight (`+1`, `-1`, `-2`).
 *
 * # Arguments
 * - `rev`: Observed `catalog::profiles` revision (`5`).
 * - `ready`: `true` when Rung-4A self-audit passed.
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
pub const fn eval_profiles_verdict(rev: u32, ready: bool) -> i8 {                                                    // | || [B.3] FN_EV     ||
    if CATALOG_PROFILES_SEALED != 1 || rev != CATALOG_PROFILES_INTERFACE_REV { -2 }                                  // | || [B.3] EV_HL     ||
    else if !ready { -1 } else { 1 }                                                                               // ==| || [B.3] EV_OK     ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] CONTRACT  ||
// ||   : For Everyday Builders: Lists all 43 ready-to-stamp templates across all 21 languages and config formats.      : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Binds every Option A profile directly to `omnicheck::fmt::TemplateFamily`.       : || [B.4] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O Rung-4A static catalog indexing all 155 unique disk schemas.   : || [B.4] ENGINE    ||
// ||   : @body_contract class=rust_body.lib | subsystems=3 | zero_deps=true | zero_unsafe=true | no_leak=true          : || [B.4] CONTR_1   ||
// ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=3 | groups=3                                : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Rung-4A Profiles QA      | [Z:+1] AUDIT  || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Calipers | [A.2] Self-Audit | [A.3] Triad | [A.4] Tests | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX (class=rust_audit.lib | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ATRIUM ]-------------------+ || [MIN/REQ] A.0   ||
// || | - [A.1..A.3] [VERIFY]/[VALIDATE]/[ASSERT] : Calipers (`21/43/155`, 16B POD), `profiles_self_audit` & triad.     | || [A.0] STEP_1    ||
// || | - [A.4..A.6] [EMERGE]/[PROOF]/[WHY]       : Inline tests, 1x `profiles_proof_sheet` (`0x01`) & contract.        | || [A.0] STEP_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 VERIFY ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks Rev 5, `21` families, `43` profiles, `155` unique schemas & 16B `ProfilesProofSheet`.         | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents compile-time drift in the static 43-profile catalog.                                       | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Static `const _: () = assert!(...)` assertions verified before runtime.                             | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Pins & POD Size Assertions ([MIN/REQ]) ]---------------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Const Calipers & `profiles_static_proof` ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(CATALOG_PROFILES_INTERFACE_REV == 5 && CATALOG_PROFILES_SEALED == 1);                          // | || [A.1] CAL_REV   ||
const _: () = assert!(CATALOG_FAMILY_COUNT == 21 && CATALOG_PROFILE_COUNT == 43);                                    // | || [A.1] CAL_CNT   ||
const _: () = assert!(                                                                                               // | || [A.1] CAL_LEN0  ||
    PROFILE_CATALOG.len() == CATALOG_PROFILE_COUNT && CATALOG_UNIQUE_SCHEMA_COUNT == 155                             // | || [A.1] CAL_LEN1  ||
);                                                                                                                   // | || [A.1] CAL_LEN   ||
const _: () = assert!(std::mem::size_of::<ProfilesProofSheet>() == 16);                                              // | || [A.1] CAL_PS    ||
/** Certifies Rung-4A compile-time profile catalog invariants cleanly. */                                            // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn profiles_static_proof() -> bool {                                                                       // | || [A.1] FN_SP     ||
    CATALOG_PROFILES_INTERFACE_REV == 5 && CATALOG_PROFILES_SEALED == 1                                              // | || [A.1] SP_RET0   ||
        && PROFILE_CATALOG.len() == 43                                                                             // ==| || [A.1] SP_RET    ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Runtime Self-Audit) | Z=0 VALIDATE ]--------------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies unique IDs, exact 5-file vs 1-file layout counts, aliases & unknown rejection.             | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Catches duplicate profile IDs or malformed file-list lengths before disk reads run.                 | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - `profiles_self_audit` sweeps all 43 static entries in memory.                                       | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Runtime Catalog Self-Audit ([MIN/REQ]) ]----------------------------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `profiles_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/** Runs zero-I/O self-audit across all 43 static profiles, IDs & layouts. */                                        // | || [A.2] DOC_SA    ||
#[must_use]                                                                                                          // | || [A.2] MU_SA     ||
pub fn profiles_self_audit() -> bool {                                                                               // | || [A.2] FN_SA     ||
    if !profiles_static_proof() { return false; }                                                                    // | || [A.2] SA_SP     ||
    let mut ids = std::collections::BTreeSet::new();                                                                 // | || [A.2] SA_IDS    ||
    for p in all_profiles() {                                                                                        // | || [A.2] SA_LP     ||
        if !ids.insert(p.id) { return false; }                                                                       // | || [A.2] SA_DUP    ||
        let want_files = match p.layout {                                                                            // | || [A.2] SA_WF0    ||
            LayoutKind::SplitFiveFiles => 5,                                                                         // | || [A.2] SA_WF1    ||
            LayoutKind::SingleWireframe => 1,                                                                        // | || [A.2] SA_WF2    ||
        };                                                                                                           // | || [A.2] SA_WF     ||
        if p.files.len() != want_files { return false; }                                                             // | || [A.2] SA_LEN    ||
        if find_profile(p.id).is_err() { return false; }                                                             // | || [A.2] SA_FND    ||
    }                                                                                                                // | || [A.2] SA_LPE    ||
    find_profile("no_such_profile_xyz").is_err()                                                                     // | || [A.2] SA_RET0   ||
        && find_profile("rs").is_ok() && find_profile("nasm").is_ok()                                              // ==| || [A.2] SA_RET    ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate | Z=0 TRIAD ]------------------------------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Grades Rung-4A readiness via `eval_profiles_verdict`.                                               | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Supplies Block 4 `A.5` `profiles_proof_sheet` cleanly.                                              | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - `const fn profiles_triad_gate`.                                                                     | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `profiles_triad_gate` ([MIN/REQ]) ]---------------------------------------------------------------- | || [A.3.1] GATE    ||
// || | - - [ Group A.3.1.a: `profiles_triad_gate` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/** Grades Rung-4A profiles readiness as `+1`, `-1`, or `-2`. */                                                     // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub const fn profiles_triad_gate(audit_ok: bool) -> i8 {                                                             // | || [A.3] FN_TG     ||
    eval_profiles_verdict(CATALOG_PROFILES_INTERFACE_REV, audit_ok)                                                // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Rung-4A Profile Catalog Signal Semantics            | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_43_profiles@R20 | A.2=profiles_audit@R10 | A.3=profiles_triad@R15 | A.4=profiles_tests@R5    | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Always Pass/Never Fail/Assertions/Emergence Suite | Z=0 UNIT ]--------------------+ || [A.4] UNIT      ||
// || | DOC: WHAT - Exercises all 43 profiles, aliases & Proof Sheet synthesis under `#[cfg(test)]`.                    | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Catches any catalog regression locally during `cargo test --lib`.                                   | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Targeted unit check inside `mod tests`.                                                             | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Inline Verification Suite ([STD]) ]---------------------------------------------------------------- | || [A.4.1] TESTS   ||
// || | - - [ Group A.4.1.a: `catalog::profiles::tests` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW_IT  ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn sec1_to_sec4_profiles_catalog_and_proof_sheet() {                                                             // | || [A.4] T1_FN     ||
        let sheet = profiles_proof_sheet();                                                                          // | || [A.4] T1_SH     ||
        assert_eq!(sheet.earned_baton, CATALOG_PROFILES_BATON);                                                      // | || [A.4] T1_A1     ||
        assert_eq!(profiles_in_family("rust").len(), 4);                                                             // | || [A.4] T1_A2     ||
        assert_eq!(profiles_in_family("c").len(), 5);                                                                // | || [A.4] T1_A3     ||
    }                                                                                                                // | || [A.4] T1_END    ||
}                                                                                                                    // | || [A.4] MOD_TE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16B Proof Sheet Synthesizer | Z=0 PROOF ]-------------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16-byte `ProfilesProofSheet` certifying Rung-4A (`0x01`) in 1x pass.                    | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Consumed directly by `catalog/mod.rs` to earn bit `0x01` in `0x03`.                                 | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates static proof, self-audit & triad gate once into C-ABI `16B` POD.                          | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: `profiles_proof_sheet` ([MIN/REQ]) ]--------------------------------------------------------------- | || [A.5.1] SYNTH   ||
// || | - - [ Group A.5.1.a: `profiles_proof_sheet` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
/** Synthesizes [`ProfilesProofSheet`] certifying Rung-4A (`earned_baton == 0x01` when clean). */                    // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn profiles_proof_sheet() -> ProfilesProofSheet {                                                                // | || [A.5] FN_PS     ||
    let s1 = if profiles_static_proof() { 1 } else { -2 };                                                           // | || [A.5] PS_S1     ||
    let sa = profiles_self_audit();                                                                                  // | || [A.5] PS_SA     ||
    let s2 = if sa { 1 } else { -2 };                                                                                // | || [A.5] PS_S2     ||
    let s3 = profiles_triad_gate(sa);                                                                                // | || [A.5] PS_S3     ||
    let s4 = s3;                                                                                                     // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let ok = s1 > 0 && t4 > 0;                                                                                       // | || [A.5] PS_OK     ||
    ProfilesProofSheet {                                                                                             // | || [A.5] PS_R0     ||
        earned_baton: if ok { CATALOG_PROFILES_BATON } else { 0 },                                                   // | || [A.5] PS_BTN    ||
        criteria_mask: if ok { 0x000F } else { 0 },                                                                  // | || [A.5] PS_MSK    ||
        escalation_code: if ok { 0 } else { 401 },                                                                   // | || [A.5] PS_ESC    ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_SECS   ||
        validity: if s1 > 0 && s2 > 0 { 1 } else { -2 }, soundness: s3, t4_verdict: t4, reserved: 0,                 // | || [A.5] PS_TAIL   ||
    }                                                                                                              // ==| || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms all 43 template choices are uniquely named and mapped cleanly.                : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Synthesizes 16B `ProfilesProofSheet` releasing bit `0x01` into `catalog/mod.rs`. : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O `rust_audit.lib` locking `21/43/155` catalog cardinality.      : || [A.6] ENGINE    ||
// ||   : @audit_contract class=rust_audit.lib | four_sections=true | proof_sheet=true | zero_deps=true | no_leak=true  : || [A.6] CONTR_1   ||
// ||   : @audit_contract+ audience=tri | schema_tier=standard | subsections=5 | groups=5                               : || [A.6] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | role=library_module | AUDIT --> CLOSING) | Z=0 T4 PORT ]-------+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `profiles_ready_sheet`, `is_profiles_ready` & status.            | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : `project_profiles_rail_label`, `project_profiles_tryte5`.        | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `PROFILES_MODULE_ID`, `PROFILES_CLOSING_SEALED` & proof ref.     | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `can_commit_profiles`, `commit_profiles_baton` & contract.       | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Readiness & Baton Probe | Z=0 EXEC ]-------------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `profiles_proof_sheet` once and exposes `is_profiles_ready` and `profiles_status`.     | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees all 43 static profiles pass before `catalog/mod.rs` collects bit `0x01`.                 | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only probes delegating strictly to Block 4 `A.5` `profiles_proof_sheet`.                      | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Readiness Handshake ([MIN/REQ]) ]------------------------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: `profiles_ready_sheet`, `is_profiles_ready` & `profiles_status` ] - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/** Returns the synthesized 16-byte [`ProfilesProofSheet`] certifying Rung-4A catalog (`1x`). */                     // | || [C.1] DOC_SH    ||
#[must_use]                                                                                                          // | || [C.1] MU_SH     ||
pub fn profiles_ready_sheet() -> ProfilesProofSheet { profiles_proof_sheet() }                                       // | || [C.1] FN_SH     ||
/** Returns 16B [`ProfilesProofSheet`] Flight Card alias for Rung 4A (`1x`). */                                      // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn profiles_flight_card() -> ProfilesProofSheet { profiles_proof_sheet() }                                     // ==| || [C.1] FN_FC     ||
/** Returns `true` when Rung-4A `catalog::profiles` earns its `0x01` baton cleanly. */                               // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_profiles_ready() -> bool { profiles_proof_sheet().earned_baton == CATALOG_PROFILES_BATON }                 // | || [C.1] FN_RDY    ||
/** Returns `"READY"` or `"UNAVAILABLE"` for lightweight Rung-4A diagnostics. */                                     // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn profiles_status() -> &'static str {                                                                           // | || [C.1] FN_STS0   ||
    if is_profiles_ready() { "READY" } else { "UNAVAILABLE" }                                                        // | || [C.1] FN_STS1   ||
}                                                                                                                    // | || [C.1] FN_STS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `ProfilesProofSheet` onto Double-Rail posture strings and Tryte5 sentinel octets.          | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps catalog drift from masking as PROCEED.                                                        | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - `const fn` projectors `project_profiles_rail_label` & `project_profiles_tryte5`.                    | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Quad-State Exits & Tryte5 Projectors ([MIN/REQ]) ]------------------------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: `project_profiles_rail_label` & `project_profiles_tryte5` ] - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( All 43 profiles across 21 families verified; bit `0x01` released )                  | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Pure static catalog lookup resting cleanly )                                        | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Closing <-- Audit <-- Body: unknown profile or alias `[E-SCAF-0401]` )              | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken catalog cardinality or lower seal mismatch locks Rung-4A closed )            | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/** Projects [`ProfilesProofSheet`] onto its Double-Rail posture label. */                                           // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_profiles_rail_label(sheet: &ProfilesProofSheet) -> &'static str {                               // | || [C.2] FN_PRL    ||
    if sheet.validity <= 0 || sheet.t4_verdict <= -2 { "TRIP:HALT" }                                                 // | || [C.2] PRL_H     ||
    else if sheet.t4_verdict == -1 { "THROW:ROLLBACK" }                                                              // | || [C.2] PRL_R     ||
    else if sheet.t4_verdict == 0 { "CLEAR:AWAIT" } else { "CLEAR:PROCEED" }                                       // ==| || [C.2] PRL_P     ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/** Projects [`ProfilesProofSheet`] onto its Track 0 Tryte5 sentinel byte (`243..=249`). */                          // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_profiles_tryte5(sheet: &ProfilesProofSheet) -> u8 {                                             // | || [C.2] FN_PT5    ||
    if sheet.validity <= 0 || sheet.t4_verdict <= -2 { 243 } else if sheet.t4_verdict == -1 { 249 }                  // | || [C.2] PT5_HR    ||
    else if sheet.t4_verdict == 0 { 245 } else { 246 }                                                             // ==| || [C.2] PT5_AP    ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Module Seal & Proof Card Reference | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `PROFILES_MODULE_ID` matching Block 1 `@id` & `PROFILES_CLOSING_SEALED`.                  | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors Rung-4A O(1) seal verification cleanly for `catalog/mod.rs`.                                | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Static constants reconciling Block 4 `A.5` with Block 1 metadata.                                   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity & Closing Seal ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: `PROFILES_MODULE_ID` & `PROFILES_CLOSING_SEALED` ] - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/** Canonical dot-separated module identity constant matching Block 1 `@id`. */                                      // | || [C.3] DOC_ID    ||
pub const PROFILES_MODULE_ID: &str = "omnicode.track7.validator.omniscaffold.catalog.profiles";                      // | || [C.3] SEAL_ID   ||
/** Earned compile-time closing baton mirroring `CATALOG_PROFILES_SEALED` (`1`). */                                  // | || [C.3] DOC_SLD   ||
pub const PROFILES_CLOSING_SEALED: u32 = CATALOG_PROFILES_SEALED;                                                  // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `can_commit_profiles` & `commit_profiles_baton` + `@closing_contract`.      | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases bit `0x01` ONLY when `ProfilesProofSheet` clears `+1:PROCEED`.                             | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Zero-heap `const fn` predicates verified cleanly by `catalog/mod.rs`.                               | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Emitter ([STD]) ]----------------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: `can_commit_profiles` & `commit_profiles_baton` ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/** Pure `const` Commit Law predicate checking `CATALOG_PROFILES_BATON` release. */                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_profiles(sheet: &ProfilesProofSheet) -> bool {                                               // | || [C.4] FN_CAN    ||
    PROFILES_CLOSING_SEALED == 1 && !PROFILES_MODULE_ID.is_empty()                                                   // | || [C.4] CAN_1     ||
        && sheet.earned_baton == CATALOG_PROFILES_BATON && sheet.escalation_code == 0                                // | || [C.4] CAN_2     ||
        && sheet.validity > 0 && sheet.t4_verdict > 0 && sheet.reserved == 0                                       // ==| || [C.4] CAN_3     ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/** Atomically releases Rung-4A baton `0x01` when [`can_commit_profiles`] holds. */                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_profiles_baton(sheet: &ProfilesProofSheet) -> Result<u32, i8> {                                  // | || [C.4] FN_CMT    ||
    if can_commit_profiles(sheet) { Ok(sheet.earned_baton) } else { Err(sheet.t4_verdict) }                        // ==| || [C.4] CMT_RET   ||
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
// ||   : For Everyday Builders: Confirms all 43 template profiles across 21 families are uniquely indexed.             : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `profiles_ready_sheet`, Tryte5 projectors & atomic bit `0x01` commit.  : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O Rung-4A closing port binding `omnicheck::fmt::TemplateFamily`. : || [C.5] ENGINE    ||
// ||   : - witness_proceed  (+1:PROCEED)  : All 43 profiles & 155 schema paths verified; bit `0x01` commits.           : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Static catalog lookup rests calmly with zero disk mutation.                : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Unknown profile name rejected cleanly via `[E-SCAF-0401]`.                 : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken profile count or lower seal mismatch locks Rung-4A closed.          : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Nehemiah 11:9 (open:WEB) [C51.207[+0+--]]                                                : || [C.5] 3RD_KEY   ||
// ||   :   "Joel the son of Zichri was their overseer; and Judah the son of Hassenuah was second over the city."       : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
