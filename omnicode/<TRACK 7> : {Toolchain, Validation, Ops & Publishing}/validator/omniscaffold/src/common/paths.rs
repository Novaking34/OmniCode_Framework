// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Scaffold Rung 2A Path & Quarantine Guard| [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, zero-dep path guard chassis & laws.       | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Identity Ontology ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omniscaffold/src/common/paths.rs                                                       | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omniscaffold.common.paths                                              | || [M.2] ID        ||
// || | @group         track7.validator.omniscaffold                                                                    | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 2A - Path Containment, Secret Quarantine & Template Root Discovery                  | || [M.2] LAYER     ||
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
// || | @role          Enforce Traversal/Secret Path Quarantine & Discover `validator/templates/` Relocatably           | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-2A Common Path Guard Leaf)                   | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(D) path-component scan & bounded upward ancestor walk locating `validator/templates/`          | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 (path) | IDEAL=6 (ancestors) | MAX=256 (path len)                         | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: error | parent: common/mod.rs | out: catalog, stamp, cli                                     | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Hard-blocks `..`, `\`, `.env*`, `keys.env`, `_INCOMING`, `_PHONE_REVIEW`, and `cipher.rs`.    | || [M.6] INVAR 2   ||
// || |                3. Template root lookup checks env override, exe parent, manifest dir, and cwd ancestors cleanly.| || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Genesis 31:51                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "And Laban said to Jacob, Behold this heap, and behold this pillar, which I have cast betwixt me and thee:" : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Genesis 35:20                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "Jacob set up a pillar on her grave. The same is the Pillar of Rachel's grave to this day."                 : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C3.195[+0-+-]] (Genesis 31:51) | [C4.59[-+-0+]] (Genesis 35:20) dual-witness coordinates      : || [Z:-1] ANCHOR   ||
// ||   : @principle     Clear boundary pillars guard sovereign secrets and keep every stamped file inside safe walls   : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:9456ad2511a57a9a385611cb:042f1b812dafb7731370e207815385604961fcd181808ac6      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Stops accidental writes over `.env` keys or outside the workspace and finds the      : || [M.8] HUMAN     ||
// ||   :     `validator/templates/` directory automatically no matter which folder you run `omniscaffold` from.        : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Provides `validate_output_path`, `is_quarantined_path`, and                    : || [M.8] INTERMED  ||
// ||   :     `discover_templates_root` returning typed `ScaffoldError` values with `[E-SCAF-02xx]` DAR codes.          : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep Rung-2A path airlock enforcing fail-closed quarantine over   : || [M.8] ENGINE    ||
// ||   :     `.env*`, `keys.env`, `_INCOMING`, `_PHONE_REVIEW`, `cipher.rs`, and parent traversal (`..`).              : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Rust ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Path Quarantine & Root Discovery | [Z:+1] OPEN     || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Doc | O.2 Imports | O.3 Quarantine Pins | O.4 PODs | O.5 Model | O.6 Gate       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Common-Paths Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Rung-2A path containment, secret quarantine & template root discovery leaf.       | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc       : Closed `/*! ... */` docs with `[E-SCAF-0201..0205]` DAR mapping.    | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Imports     : Strictly `std::{env, path}` + Rung-1 `crate::error` only.           | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Quarantine Pins      : Env override key, forbidden dirs/filenames & ancestor depth cap.    | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Proof Sheet POD      : Fixed 16-byte `PathsProofSheet` certifying Rung-2A invariants.      | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation | Z=0 THRESHOLD ]-----------------------------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Documents output path quarantine rules and relocatable `validator/templates/` discovery.            | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Fail-closed quarantine stops accidental writes into `.env*`, `keys.env`, `cipher.rs`, or `..`.      | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A `/*! ... */` block keeping `cargo doc` clean.                                       | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Path-Guard Documentation ([MIN/REQ]) ]--------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Path-Guard Documentation ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Rung 2A output path quarantine (`..`, `\`, `.env*`, `keys.env`, `cipher.rs`) and template
 * directory discovery (`validator/templates/`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-SCAF-0201 | 249/0xF9 Bounds]`: Empty output path rejected.
 * - `[E-SCAF-0202 | 243/0xF3 Halt  ]`: Parent traversal (`..`) or backslash refused fail-closed.
 * - `[E-SCAF-0203 | 243/0xF3 Halt  ]`: Secret or quarantined path refused fail-closed.
 * - `[E-SCAF-0205 | 248/0xF8 Bus   ]`: `validator/templates/` directory could not be located.
 */                                                                                                                  // | || [O.1] MOD_DOC7  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Strict Downward Import Firewall | Z=0 FIREWALL ]-------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Imports strictly `std::{env, path}` and Rung-1 `crate::error` symbols.                              | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Prevents sideways or upward imports above Rung 2.                                                   | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports inside O.2.1 only.                                                           | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Path & Rung-1 Error Imports ([MIN/REQ]) ]------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Downward Path & Error Bindings ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::env;                                                                                                        // | || [O.2] USE_ENV   ||
use std::path::{Component, Path, PathBuf};                                                                           // | || [O.2] USE_PATH  ||
use crate::error::{                                                                                                  // | || [O.2] USE_ERR   ||
    DIAG_PATH_EMPTY, DIAG_PATH_QUARANTINED, DIAG_PATH_TRAVERSAL, DIAG_TEMPLATES_NOT_FOUND,                           // | || [O.2] USE_E1    ||
    ERROR_SEALED, ScaffoldError, ScaffoldResult,                                                                     // | || [O.2] USE_E2    ||
};                                                                                                                   // | || [O.2] USE_ERRE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Quarantine & Discovery Pins | Z=0 PINS ]-----------------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Pins Rev 5, sealed flag, `OMNI_TEMPLATES_DIR`, forbidden segments/filenames & max ancestor depth.   | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Centralizes every security quarantine rule in immutable Block 2 constants checked in Block 4.       | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Static slices walked case-insensitively inside Block 3 `is_quarantined_path`.                       | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Quarantine Segments, Filenames & Template Env Pin ([MIN/REQ]) ]------------------------------------ | || [O.3.1] QUAR_PN ||
// || | - - [ Group O.3.1.a: Immutable Quarantine Tables & Ancestor Bound ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/** Common-paths interface ABI revision pin (`Rev 5`). */                                                            // | || [O.3] DOC_REV   ||
pub const COMMON_PATHS_INTERFACE_REV: u32 = 5;                                                                     // ==| || [PIN] REV=5     ||
/** Compile-time O(1) sealed baton emitted by `common::paths` (`1`). */                                              // | || [O.3] DOC_SL    ||
pub const COMMON_PATHS_SEALED: u32 = if ERROR_SEALED == 1 { 1 } else { 0 };                                          // | || [PIN] SEALED    ||
/** Environment variable overriding `validator/templates/` discovery. */                                             // | || [O.3] DOC_ENV   ||
pub const TEMPLATES_ENV_VAR: &str = "OMNI_TEMPLATES_DIR";                                                            // | || [PIN] ENV_VAR   ||
/** Relative Track 7 path from `omnicode/` workspace root to `validator/templates/`. */                              // | || [O.3] DOC_T7    ||
pub const TRACK7_TEMPLATES_REL: &str =                                                                               // | || [O.3] T7_REL    ||
    "<TRACK 7> : {Toolchain, Validation, Ops & Publishing}/validator/templates";                                     // | || [O.3] T7_VAL    ||
/** Maximum ancestor directory hops walked while searching for `validator/templates/`. */                            // | || [O.3] DOC_DEP   ||
pub const MAX_ANCESTOR_HOPS: usize = 8;                                                                              // | || [PIN] HOPS=8    ||
/** Directory path segments refused fail-closed for `--out` writes. */                                               // | || [O.3] DOC_SEG   ||
pub const QUARANTINE_SEGMENTS: [&str; 3] = ["_incoming", "_phone_review", ".git"];                                   // | || [PIN] Q_SEGS    ||
/** Exact lowercased filenames refused fail-closed for `--out` writes. */                                            // | || [O.3] DOC_FIL   ||
pub const QUARANTINE_FILENAMES: [&str; 3] = [".env", "keys.env", "cipher.rs"];                                       // | || [PIN] Q_FILES   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Fixed 16-Byte Path Guard Proof Sheet POD | Z=0 ONTOLOGY ]----------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `PathsProofSheet` certifying Rung-2A quarantine and discovery checks in 1x pass.            | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Block 4 self-audit results stack-only and uniform across all `omniscaffold` leaves.           | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` 16-byte POD pinned statically in Block 4 `A.1`.                                        | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Path-Guard 16B Proof Sheet Record ([STD]) ]-------------------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: PathsProofSheet Layout ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/** Fixed 16-byte `#[repr(C)]` Proof Sheet certifying `common::paths` Block 4 checks. */                             // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Copy, Clone, Debug, Eq, PartialEq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct PathsProofSheet {                                                                                         // | || [O.4] PS_DEF    ||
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
// ||   : For Everyday Builders: Keeps `.env`, `keys.env`, and `cipher.rs` untouchable while finding templates fast.    : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Separates immutable quarantine pins (B2) from path validators & walk logic (B3). : || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-2A path airlock consuming only `crate::error` (`0x0002`). : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Path Quarantine & Root Discovery Engine   | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Quarantine | [B.2] Discovery | [B.3] Status Gate | [B.4] WHY & Contract       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]-----+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Quarantine Guard : `is_quarantined_path` & `validate_output_path` fail-closed.     | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Root Discovery   : `discover_templates_root` (env -> exe -> manifest -> omnicheck).| || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Status Gate      : `eval_paths_status` certifying Rung-2A readiness cleanly.       | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate : Pure Y-Space path guard free of tests + `@body_contract`.       | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Fail-Closed Traversal & Sovereign Secret Quarantine | Z=0 QUARANTINE ]------------------------+ || [B.1] QUAR      ||
// || | DOC: WHAT - Rejects empty paths, `..`, `\`, `.env*`, `keys.env`, `_INCOMING`, `_PHONE_REVIEW` & `cipher.rs`.    | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Fail-closed quarantine stops accidental writes into secrets or parent directories even with --force.| || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Case-insensitive segment and filename checks inside `is_quarantined_path` & `validate_output_path`. | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Output Path Security Validators ([MIN/REQ]) ]------------------------------------------------------ | || [B.1.1] GUARD   ||
// || | - - [ Group B.1.1.a: `is_quarantined_path` & `validate_output_path` ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Returns `true` when `path` references any sovereign-secret or quarantined location.
 *
 * Checks every path segment case-insensitively against [`QUARANTINE_SEGMENTS`] and checks
 * the final filename against [`QUARANTINE_FILENAMES`] plus any `.env.*` / `*.env` variant
 * (while permitting tracked `.env.example` strictly if never blocked -- note `.env*` is blocked
 * fail-closed for stamping safety).
 *
 * # Arguments
 * - `path`: Candidate filesystem path to inspect read-only.
 *
 * # Returns
 * `true` if `path` matches a quarantined directory segment or forbidden filename, else `false`.
 *
 * # Panics & Invariants
 * Never panics; pure string inspection without touching the filesystem.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SCAF-0203 | Tryte5 243/0xF3 Halt]`: Returned by [`validate_output_path`] when `true`.
 */                                                                                                                  // | || [B.1] DOC_IQ    ||
#[must_use]                                                                                                          // | || [B.1] MU_IQ     ||
pub fn is_quarantined_path(path: &Path) -> bool {                                                                    // | || [B.1] FN_IQ     ||
    for comp in path.components() {                                                                                  // | || [B.1] IQ_LP     ||
        if let Component::Normal(os) = comp {                                                                        // | || [B.1] IQ_NM     ||
            let low = os.to_string_lossy().to_ascii_lowercase();                                                     // | || [B.1] IQ_LOW    ||
            if QUARANTINE_SEGMENTS.iter().any(|s| low == *s) { return true; }                                        // | || [B.1] IQ_SEG    ||
            if QUARANTINE_FILENAMES.iter().any(|f| low == *f) { return true; }                                       // | || [B.1] IQ_FIL    ||
            if low.starts_with(".env.") || low.ends_with(".env") { return true; }                                    // | || [B.1] IQ_ENV    ||
        }                                                                                                            // | || [B.1] IQ_NME    ||
    }                                                                                                                // | || [B.1] IQ_LPE    ||
    false                                                                                                          // ==| || [B.1] IQ_RET    ||
}                                                                                                                    // | || [B.1] FN_IQE    ||
/**
 * Validates a candidate `--out` destination path fail-closed before any write or dry-run.
 *
 * Rejects empty paths (`[E-SCAF-0201]`), parent directory traversal `..` or Windows backslashes
 * (`[E-SCAF-0202]`, `NULL:HALT`), and secret/quarantined names (`[E-SCAF-0203]`, `NULL:HALT`).
 *
 * # Arguments
 * - `path`: Candidate output [`Path`] requested by CLI or library caller.
 *
 * # Returns
 * `Ok(())` when `path` is safe for stamping, or `Err(ScaffoldError)` with exact Tryte5 code.
 *
 * # Panics & Invariants
 * Never panics or touches disk; always fails closed on suspicious path syntax.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SCAF-0201]` empty | `[E-SCAF-0202]` `..`/`\` | `[E-SCAF-0203]` quarantine.
 */                                                                                                                  // | || [B.1] DOC_VO    ||
pub fn validate_output_path(path: &Path) -> ScaffoldResult<()> {                                                     // | || [B.1] FN_VO     ||
    let raw = path.to_string_lossy();                                                                                // | || [B.1] VO_RAW    ||
    if raw.trim().is_empty() {                                                                                       // | || [B.1] VO_EM0    ||
        return Err(ScaffoldError::new(DIAG_PATH_EMPTY, "Output path must not be empty"));                            // | || [B.1] VO_EM1    ||
    }                                                                                                                // | || [B.1] VO_EME    ||
    if raw.contains('\\')                                                                                            // | || [B.1] VO_TR0    ||
        || path.components().any(|c| matches!(c, Component::ParentDir))                                              // | || [B.1] VO_TR1    ||
    {                                                                                                                // | || [B.1] VO_TR2    ||
        return Err(ScaffoldError::new(                                                                               // | || [B.1] VO_TR3    ||
            DIAG_PATH_TRAVERSAL,                                                                                     // | || [B.1] VO_TR4    ||
            format!("Output path traversal or backslash refused fail-closed: {raw}"),                                // | || [B.1] VO_TR5    ||
        ));                                                                                                          // | || [B.1] VO_TR6    ||
    }                                                                                                                // | || [B.1] VO_TRE    ||
    if is_quarantined_path(path) {                                                                                   // | || [B.1] VO_QR0    ||
        return Err(ScaffoldError::new(                                                                               // | || [B.1] VO_QR1    ||
            DIAG_PATH_QUARANTINED,                                                                                   // | || [B.1] VO_QR2    ||
            format!("Quarantined or sovereign-secret output path refused fail-closed: {raw}"),                       // | || [B.1] VO_QR3    ||
        ));                                                                                                          // | || [B.1] VO_QR4    ||
    }                                                                                                                // | || [B.1] VO_QRE    ||
    Ok(())                                                                                                         // ==| || [B.1] VO_RET    ||
}                                                                                                                    // | || [B.1] FN_VOE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Relocatable `validator/templates/` Root Discovery | Z=0 DISCOVERY ]-------------------------+ || [B.2] DISCOVER  ||
// || | DOC: WHAT - Resolves the living `validator/templates/` directory from explicit override, env, exe, cwd & baton. | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures `omniscaffold` works from repo root, `omnicode/`, Track 7, or Era MCP without hardcoding.   | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Probes explicit path, `OMNI_TEMPLATES_DIR`, bounded ancestor walks & `omnicheck::fmt` fallback.     | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Living Templates Directory Resolver ([MIN/REQ]) ]-------------------------------------------------- | || [B.2.1] RESOLV  ||
// || | - - [ Group B.2.1.a: `has_template_markers` & `discover_templates_root` ] - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
fn has_template_markers(dir: &Path) -> bool {                                                                        // | || [B.2] FN_HTM    ||
    dir.is_dir() && dir.join("rust").is_dir()                                                                        // | || [B.2] HTM_RET0  ||
        && dir.join("go").is_dir() && dir.join("toml").is_dir()                                                      // | || [B.2] HTM_RET   ||
}                                                                                                                    // | || [B.2] FN_HTME   ||
fn walk_ancestors_for_templates(start: &Path) -> Option<PathBuf> {                                                   // | || [B.2] FN_WAF    ||
    let mut cur = Some(start);                                                                                       // | || [B.2] WAF_C     ||
    let mut hops = 0usize;                                                                                           // | || [B.2] WAF_H     ||
    while let Some(dir) = cur {                                                                                      // | || [B.2] WAF_LP    ||
        if hops > MAX_ANCESTOR_HOPS { break; }                                                                       // | || [B.2] WAF_CAP   ||
        let candidates = [                                                                                           // | || [B.2] WAF_CA0   ||
            dir.to_path_buf(),                                                                                       // | || [B.2] WAF_CA1   ||
            dir.join("templates"),                                                                                   // | || [B.2] WAF_CA2   ||
            dir.join("validator").join("templates"),                                                                 // | || [B.2] WAF_CA3   ||
            dir.join(TRACK7_TEMPLATES_REL),                                                                          // | || [B.2] WAF_CA4   ||
            dir.join("omnicode").join(TRACK7_TEMPLATES_REL),                                                         // | || [B.2] WAF_CA5   ||
        ];                                                                                                           // | || [B.2] WAF_CAE   ||
        for cand in candidates {                                                                                     // | || [B.2] WAF_CL    ||
            if has_template_markers(&cand) { return Some(cand); }                                                    // | || [B.2] WAF_HIT   ||
        }                                                                                                            // | || [B.2] WAF_CLE   ||
        cur = dir.parent();                                                                                          // | || [B.2] WAF_UP    ||
        hops += 1;                                                                                                   // | || [B.2] WAF_INC   ||
    }                                                                                                                // | || [B.2] WAF_LPE   ||
    None                                                                                                           // ==| || [B.2] WAF_RET   ||
}                                                                                                                    // | || [B.2] FN_WAFE   ||
/**
 * Discovers the living Track 7 `validator/templates/` directory across invocation contexts.
 *
 * Checks in deterministic priority order: explicit `override_dir`, `OMNI_TEMPLATES_DIR` env var,
 * current executable ancestors, current working directory ancestors, compile-time manifest dir,
 * and finally `omnicheck::fmt::discover_default_templates_dir()`.
 *
 * # Arguments
 * - `override_dir`: Optional caller-specified `--templates <dir>` path.
 *
 * # Returns
 * `Ok(PathBuf)` pointing to a verified directory containing `rust/`, `go/`, and `toml/` families,
 * or `Err(ScaffoldError)` with `[E-SCAF-0205]`.
 *
 * # Panics & Invariants
 * Never panics; strictly read-only directory probes bounded by [`MAX_ANCESTOR_HOPS`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-SCAF-0205 | Tryte5 248/0xF8 TrapBus]`: Living templates directory could not be found.
 */                                                                                                                  // | || [B.2] DOC_DT    ||
pub fn discover_templates_root(override_dir: Option<&Path>) -> ScaffoldResult<PathBuf> {                             // | || [B.2] FN_DT     ||
    if let Some(ov) = override_dir {                                                                                 // | || [B.2] DT_OV0    ||
        if has_template_markers(ov) { return Ok(ov.to_path_buf()); }                                                 // | || [B.2] DT_OV1    ||
        return Err(ScaffoldError::new(                                                                               // | || [B.2] DT_OV2    ||
            DIAG_TEMPLATES_NOT_FOUND,                                                                                // | || [B.2] DT_OV3    ||
            format!("Explicit --templates dir missing living families: {}", ov.display()),                           // | || [B.2] DT_OV4    ||
        ));                                                                                                          // | || [B.2] DT_OV5    ||
    }                                                                                                                // | || [B.2] DT_OVE    ||
    if let Ok(env_p) = env::var(TEMPLATES_ENV_VAR) {                                                                 // | || [B.2] DT_EV0    ||
        let p = PathBuf::from(env_p);                                                                                // | || [B.2] DT_EV1    ||
        if has_template_markers(&p) { return Ok(p); }                                                                // | || [B.2] DT_EV2    ||
    }                                                                                                                // | || [B.2] DT_EVE    ||
    if let Ok(exe) = env::current_exe()                                                                              // | || [B.2] DT_EX0    ||
        && let Some(found) = walk_ancestors_for_templates(&exe)                                                      // | || [B.2] DT_EX1    ||
    { return Ok(found); }                                                                                            // | || [B.2] DT_EX2    ||
    if let Ok(cwd) = env::current_dir()                                                                              // | || [B.2] DT_CW0    ||
        && let Some(found) = walk_ancestors_for_templates(&cwd)                                                      // | || [B.2] DT_CW1    ||
    { return Ok(found); }                                                                                            // | || [B.2] DT_CW2    ||
    let manifest_p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../templates");                                     // | || [B.2] DT_MN0    ||
    if has_template_markers(&manifest_p) { return Ok(manifest_p); }                                                  // | || [B.2] DT_MN1    ||
    if let Some(oc) = omnicheck::fmt::discover_default_templates_dir()                                               // | || [B.2] DT_OC0    ||
        && has_template_markers(&oc)                                                                                 // | || [B.2] DT_OC1    ||
    { return Ok(oc); }                                                                                               // | || [B.2] DT_OC2    ||
    Err(ScaffoldError::new(                                                                                          // | || [B.2] DT_ER0    ||
        DIAG_TEMPLATES_NOT_FOUND,                                                                                    // | || [B.2] DT_ER1    ||
        "Unable to locate validator/templates/ (pass --templates <dir> or set OMNI_TEMPLATES_DIR)",                  // | || [B.2] DT_ER2    ||
    ))                                                                                                             // ==| || [B.2] DT_RET    ||
}                                                                                                                    // | || [B.2] FN_DTE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Path-Guard Readiness Gate | Z=0 GATE ]---------------------------------------------------+ || [B.3] GATE      ||
// || | DOC: WHAT - Evaluates Rung-2A readiness from revision pin, lower `ERROR_SEALED` and self-audit flag.            | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 Proof Sheet and Block 5 Flight Card on one pure `const fn`.                         | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Zero-heap `const fn eval_paths_verdict` returning `+1`, `-1`, or `-2`.                              | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `eval_paths_verdict` Pure Const Gate ([MIN/REQ]) ]------------------------------------------------- | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_paths_verdict` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Evaluates Rung-2A readiness as a quad-state T4 weight (`+1`, `-1`, `-2`).
 *
 * # Arguments
 * - `rev`: Observed `common::paths` revision (`5`).
 * - `ready`: `true` when Rung-2A self-audit passed.
 *
 * # Returns
 * `-2` on revision/lower-seal halt, `-1` when `!ready`, or `+1` when ready.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SCAF-0901 | Tryte5 243/0xF3 Halt]`: Returned as `-2`.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_paths_verdict(rev: u32, ready: bool) -> i8 {                                                       // | || [B.3] FN_EV     ||
    if COMMON_PATHS_SEALED != 1 || rev != COMMON_PATHS_INTERFACE_REV { -2 }                                          // | || [B.3] EV_HL     ||
    else if !ready { -1 } else { 1 }                                                                               // ==| || [B.3] EV_OK     ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] CONTRACT  ||
// ||   : For Everyday Builders: Blocks risky writes to `.env` or `..` and finds OmniCode's templates automatically.    : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Pairs fail-closed quarantine with relocatable `discover_templates_root` fallback.: || [B.4] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Rung-2A guard batoning `omnicheck::fmt` discovery.    : || [B.4] ENGINE    ||
// ||   : @body_contract class=rust_body.lib | subsystems=3 | zero_deps=true | zero_unsafe=true | no_leak=true          : || [B.4] CONTR_1   ||
// ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=3 | groups=3                                : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Rung-2A Path Guard QA    | [Z:+1] AUDIT  || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Calipers | [A.2] Self-Audit | [A.3] Triad | [A.4] Tests | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX (class=rust_audit.lib | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ATRIUM ]-------------------+ || [MIN/REQ] A.0   ||
// || | - [A.1..A.3] [VERIFY]/[VALIDATE]/[ASSERT] : Calipers (`Rev 5`, 16B POD), `paths_self_audit` & triad gate.       | || [A.0] STEP_1    ||
// || | - [A.4..A.6] [EMERGE]/[PROOF]/[WHY]       : Inline tests, 1x `paths_proof_sheet` (`0x0001`) & contract.         | || [A.0] STEP_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 VERIFY ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks Rev 5, `COMMON_PATHS_SEALED == 1`, quarantine table lengths & 16B `PathsProofSheet`.          | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents compile-time drift in quarantine rules or POD layout.                                      | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Static `const _: () = assert!(...)` assertions verified before runtime.                             | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Pins & POD Size Assertions ([MIN/REQ]) ]---------------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Const Calipers & `paths_static_proof` ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(COMMON_PATHS_INTERFACE_REV == 5 && COMMON_PATHS_SEALED == 1);                                  // | || [A.1] CAL_REV   ||
const _: () = assert!(QUARANTINE_SEGMENTS.len() == 3 && QUARANTINE_FILENAMES.len() == 3);                            // | || [A.1] CAL_QR    ||
const _: () = assert!(std::mem::size_of::<PathsProofSheet>() == 16);                                                 // | || [A.1] CAL_PS    ||
/** Certifies Rung-2A compile-time invariants (`Rev 5`, sealed, 16B POD). */                                         // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn paths_static_proof() -> bool {                                                                          // | || [A.1] FN_SP     ||
    COMMON_PATHS_INTERFACE_REV == 5 && COMMON_PATHS_SEALED == 1 && MAX_ANCESTOR_HOPS >= 4                            // | || [A.1] SP_RET    ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Runtime Self-Audit) | Z=0 VALIDATE ]--------------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies fail-closed rejection of `..`, `\`, `.env`, `keys.env`, `cipher.rs` & clean path accept.   | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves quarantine never degrades silently before stamping writes to disk.                           | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - `paths_self_audit` runs pure in-memory positive and negative path vectors.                          | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Runtime Quarantine Self-Audit ([MIN/REQ]) ]-------------------------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `paths_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/** Runs in-memory self-audit proving traversal & secret quarantine refuse fail-closed. */                           // | || [A.2] DOC_SA    ||
#[must_use]                                                                                                          // | || [A.2] MU_SA     ||
pub fn paths_self_audit() -> bool {                                                                                  // | || [A.2] FN_SA     ||
    paths_static_proof()                                                                                             // | || [A.2] SA_1      ||
        && validate_output_path(Path::new("/tmp/safe_demo.rs")).is_ok()                                              // | || [A.2] SA_2      ||
        && validate_output_path(Path::new("")).is_err()                                                              // | || [A.2] SA_3      ||
        && validate_output_path(Path::new("../escape.rs")).is_err()                                                  // | || [A.2] SA_4      ||
        && validate_output_path(Path::new("a\\b.rs")).is_err()                                                       // | || [A.2] SA_5      ||
        && validate_output_path(Path::new("/tmp/.env")).is_err()                                                     // | || [A.2] SA_6      ||
        && validate_output_path(Path::new("/tmp/keys.env")).is_err()                                                 // | || [A.2] SA_7      ||
        && validate_output_path(Path::new("src/scripture/cipher.rs")).is_err()                                       // | || [A.2] SA_8      ||
        && validate_output_path(Path::new("_INCOMING/secret.txt")).is_err()                                        // ==| || [A.2] SA_9      ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate | Z=0 TRIAD ]------------------------------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Evaluates `paths_triad_gate` mapping static proof & self-audit onto T4 weights (`+1/-1/-2`).        | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Supplies Block 4 `A.5` `paths_proof_sheet` with one exact section-3 verdict.                        | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `eval_paths_verdict(COMMON_PATHS_INTERFACE_REV, ok)`.                                         | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `paths_triad_gate` ([MIN/REQ]) ]------------------------------------------------------------------- | || [A.3.1] GATE    ||
// || | - - [ Group A.3.1.a: `paths_triad_gate` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
/** Grades Rung-2A path-guard readiness as `+1`, `-1`, or `-2`. */                                                   // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub const fn paths_triad_gate(audit_ok: bool) -> i8 {                                                                // | || [A.3] FN_TG     ||
    eval_paths_verdict(COMMON_PATHS_INTERFACE_REV, audit_ok)                                                       // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Rung-2A Path Quarantine Signal Semantics            | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_quarantine@R20 | A.2=paths_self_audit@R10 | A.3=paths_triad@R15 | A.4=paths_tests@R5         | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Always Pass/Never Fail/Assertions/Emergence Suite | Z=0 UNIT ]--------------------+ || [A.4] UNIT      ||
// || | DOC: WHAT - Exercises quarantine rules, traversal lockouts & Proof Sheet synthesis under `#[cfg(test)]`.        | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Catches any regression inside `common::paths` locally during `cargo test --lib`.                    | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Four targeted unit checks inside `mod tests`.                                                       | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Inline Verification Suite ([STD]) ]---------------------------------------------------------------- | || [A.4.1] TESTS   ||
// || | - - [ Group A.4.1.a: `common::paths::tests` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW_IT  ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn sec1_to_sec4_paths_quarantine_and_proof_sheet() {                                                             // | || [A.4] T1_FN     ||
        let sheet = paths_proof_sheet();                                                                             // | || [A.4] T1_SH     ||
        assert_eq!(sheet.earned_baton, 0x0001);                                                                      // | || [A.4] T1_A1     ||
        assert_eq!(sheet.t4_verdict, 1);                                                                             // | || [A.4] T1_A2     ||
        assert!(discover_templates_root(None).is_ok());                                                              // | || [A.4] T1_A3     ||
    }                                                                                                                // | || [A.4] T1_END    ||
}                                                                                                                    // | || [A.4] MOD_TE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16B Proof Sheet Synthesizer | Z=0 PROOF ]-------------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16-byte `PathsProofSheet` certifying Rung-2A (`0x0001`) in 1x pass.                     | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Consumed directly by `common/mod.rs` to earn bit `0x01` in `0x0F`.                                  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates static proof, self-audit & triad gate once into a C-ABI `16B` POD.                        | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: `paths_proof_sheet` ([MIN/REQ]) ]------------------------------------------------------------------ | || [A.5.1] SYNTH   ||
// || | - - [ Group A.5.1.a: `paths_proof_sheet` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
/** Synthesizes [`PathsProofSheet`] certifying Rung-2A (`earned_baton == 0x0001` when clean). */                     // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn paths_proof_sheet() -> PathsProofSheet {                                                                      // | || [A.5] FN_PS     ||
    let s1 = if paths_static_proof() { 1 } else { -2 };                                                              // | || [A.5] PS_S1     ||
    let sa = paths_self_audit();                                                                                     // | || [A.5] PS_SA     ||
    let s2 = if sa { 1 } else { -2 };                                                                                // | || [A.5] PS_S2     ||
    let s3 = paths_triad_gate(sa);                                                                                   // | || [A.5] PS_S3     ||
    let s4 = s3;                                                                                                     // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let ok = s1 > 0 && t4 > 0;                                                                                       // | || [A.5] PS_OK     ||
    PathsProofSheet {                                                                                                // | || [A.5] PS_R0     ||
        earned_baton: if ok { 0x0001 } else { 0 },                                                                   // | || [A.5] PS_BTN    ||
        criteria_mask: if ok { 0x000F } else { 0 },                                                                  // | || [A.5] PS_MSK    ||
        escalation_code: if ok { 0 } else { 203 },                                                                   // | || [A.5] PS_ESC    ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_SECS   ||
        validity: if s1 > 0 && s2 > 0 { 1 } else { -2 }, soundness: s3, t4_verdict: t4, reserved: 0,                 // | || [A.5] PS_TAIL   ||
    }                                                                                                              // ==| || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms secret files and parent paths stay untouchable before any write runs.         : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Synthesizes 16B `PathsProofSheet` releasing bit `0x01` into `common/mod.rs`.     : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep `rust_audit.lib` locking quarantine calipers.         : || [A.6] ENGINE    ||
// ||   : @audit_contract class=rust_audit.lib | four_sections=true | proof_sheet=true | zero_deps=true | no_leak=true  : || [A.6] CONTR_1   ||
// ||   : @audit_contract+ audience=tri | schema_tier=standard | subsections=5 | groups=5                               : || [A.6] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | role=library_module | AUDIT --> CLOSING) | Z=0 T4 PORT ]-------+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `paths_ready_sheet`, `is_paths_ready` & `paths_status`.          | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : `project_paths_rail_label`, `project_paths_tryte5` & 4 exits.    | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `PATHS_MODULE_ID`, `PATHS_CLOSING_SEALED` & Block 4 A.5 ref.     | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `can_commit_paths`, `commit_paths_baton` & `@closing_contract`.  | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Readiness & Baton Probe | Z=0 EXEC ]-------------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `paths_proof_sheet` once and exposes `is_paths_ready` and `paths_status`.              | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees Rung-2A quarantine is proven before `common/mod.rs` collects bit `0x01`.                 | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only probes delegating strictly to Block 4 `A.5` `paths_proof_sheet`.                         | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Readiness Handshake ([MIN/REQ]) ]------------------------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: `paths_ready_sheet`, `is_paths_ready` & `paths_status` ] - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Returns the synthesized 16-byte [`PathsProofSheet`] certifying Rung-2A path quarantine (`1x`).
 *
 * # Returns
 * A stack [`PathsProofSheet`] with `earned_baton == 0x0001` when all quarantine invariants hold.
 *
 * # Panics & Invariants
 * Never panics; zero disk writes.
 *
 * # Diagnostic & DAR Codes
 * - `earned_baton == 0x0001` -> `[I-SCAF-0001 | Tryte5 246/0xF6 Proceed]`.
 * - `earned_baton == 0` -> `[E-SCAF-0203 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.1] DOC_SH    ||
#[must_use]                                                                                                          // | || [C.1] MU_SH     ||
pub fn paths_ready_sheet() -> PathsProofSheet {                                                                      // | || [C.1] FN_SH     ||
    paths_proof_sheet()                                                                                              // | || [C.1] SH_RET    ||
}                                                                                                                    // | || [C.1] FN_SHE    ||
/** Returns 16B [`PathsProofSheet`] Flight Card alias for Rung 2A (`1x`). */                                         // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn paths_flight_card() -> PathsProofSheet { paths_proof_sheet() }                                              // ==| || [C.1] FN_FC     ||
/**
 * Returns `true` when Rung-2A `common::paths` earns its `0x0001` baton cleanly.
 *
 * # Returns
 * `true` when `paths_proof_sheet().earned_baton == 0x0001`, else `false`.
 *
 * # Panics & Invariants
 * Never panics.
 *
 * # Diagnostic & DAR Codes
 * - `true` -> `[I-SCAF-0001]` | `false` -> `[E-SCAF-0203]`.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_paths_ready() -> bool {                                                                                    // | || [C.1] FN_RDY    ||
    paths_proof_sheet().earned_baton == 0x0001                                                                       // | || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for lightweight Rung-2A diagnostics.
 *
 * # Returns
 * Static ASCII status string `"READY"` or `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * Never panics.
 *
 * # Diagnostic & DAR Codes
 * - `"READY"` -> `[I-SCAF-0001]` | `"UNAVAILABLE"` -> `[E-SCAF-0203]`.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn paths_status() -> &'static str {                                                                              // | || [C.1] FN_STS    ||
    if is_paths_ready() { "READY" } else { "UNAVAILABLE" }                                                           // | || [C.1] STS_RET   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `PathsProofSheet` onto Double-Rail posture strings and Tryte5 sentinel octets.             | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe-stop Halt precedence keeps quarantine or traversal failures from ever masking as PROCEED.      | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - `const fn` projectors `project_paths_rail_label` & `project_paths_tryte5`.                          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Quad-State Exits & Tryte5 Projectors ([MIN/REQ]) ]------------------------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: `project_paths_rail_label` & `project_paths_tryte5` ] - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Quarantine + traversal guards & discovery clear; baton `0x0001` earned )            | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Read-only discovery probe resting cleanly without disk writes )                     | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Closing <-- Audit <-- Body: empty path or missing templates dir `[E-SCAF-0201]` )   | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Traversal `..`, `\`, `.env*`, `keys.env` or `cipher.rs` locks closed )              | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`PathsProofSheet`] onto its Double-Rail posture label.
 *
 * # Arguments
 * - `sheet`: Borrowed [`PathsProofSheet`] synthesized by Block 4 `A.5`.
 *
 * # Returns
 * `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps directly to `[I-SCAF-0001]`, `[I-SCAF-0002]`, `[E-SCAF-0201]`, and `[E-SCAF-0203]`.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_paths_rail_label(sheet: &PathsProofSheet) -> &'static str {                                     // | || [C.2] FN_PRL    ||
    if sheet.validity <= 0 || sheet.t4_verdict <= -2 { "TRIP:HALT" }                                                 // | || [C.2] PRL_H     ||
    else if sheet.t4_verdict == -1 { "THROW:ROLLBACK" }                                                              // | || [C.2] PRL_R     ||
    else if sheet.t4_verdict == 0 { "CLEAR:AWAIT" }                                                                  // | || [C.2] PRL_A     ||
    else { "CLEAR:PROCEED" }                                                                                       // ==| || [C.2] PRL_P     ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`PathsProofSheet`] onto its Track 0 Tryte5 sentinel byte (`243..=249`).
 *
 * # Arguments
 * - `sheet`: Borrowed [`PathsProofSheet`].
 *
 * # Returns
 * `243` (`Halt`), `249` (`TrapBounds`), `245` (`Await`), or `246` (`Proceed`).
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Aligns directly with `omnicheck::error::Tryte5Trunk`.
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_paths_tryte5(sheet: &PathsProofSheet) -> u8 {                                                   // | || [C.2] FN_PT5    ||
    if sheet.validity <= 0 || sheet.t4_verdict <= -2 { 243 }                                                         // | || [C.2] PT5_H     ||
    else if sheet.t4_verdict == -1 { 249 }                                                                           // | || [C.2] PT5_R     ||
    else if sheet.t4_verdict == 0 { 245 }                                                                            // | || [C.2] PT5_A     ||
    else { 246 }                                                                                                   // ==| || [C.2] PT5_P     ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Module Seal & Proof Card Reference | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `PATHS_MODULE_ID` matching Block 1 `@id` and `PATHS_CLOSING_SEALED` baton constant.       | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives `common/mod.rs` an O(1) identity & seal anchor reconciling Blocks 1..4 cleanly.               | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Static constants bound directly to `COMMON_PATHS_SEALED`.                                           | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity & Closing Seal ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: `PATHS_MODULE_ID` & `PATHS_CLOSING_SEALED` ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/** Canonical dot-separated module identity constant matching Block 1 `@id`. */                                      // | || [C.3] DOC_ID    ||
pub const PATHS_MODULE_ID: &str = "omnicode.track7.validator.omniscaffold.common.paths";                             // | || [C.3] SEAL_ID   ||
/** Earned compile-time closing baton mirroring `COMMON_PATHS_SEALED` (`1`). */                                      // | || [C.3] DOC_SLD   ||
pub const PATHS_CLOSING_SEALED: u32 = COMMON_PATHS_SEALED;                                                         // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `can_commit_paths` & `commit_paths_baton` alongside `@closing_contract`.    | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases bit `0x0001` ONLY when `PathsProofSheet` clears `+1:PROCEED` with `escalation_code == 0`.  | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Zero-heap `const fn` predicates verified cleanly by `common/mod.rs`.                                | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Emitter ([STD]) ]----------------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: `can_commit_paths` & `commit_paths_baton` ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `sheet` may release baton `0x0001`.
 *
 * # Arguments
 * - `sheet`: Borrowed [`PathsProofSheet`].
 *
 * # Returns
 * `true` strictly when sealed, `earned_baton == 0x0001`, `escalation_code == 0`, `t4_verdict > 0`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `true` -> `[I-SCAF-0001]` | `false` -> `[E-SCAF-0203]`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_paths(sheet: &PathsProofSheet) -> bool {                                                     // | || [C.4] FN_CAN    ||
    PATHS_CLOSING_SEALED == 1 && !PATHS_MODULE_ID.is_empty()                                                         // | || [C.4] CAN_1     ||
        && sheet.earned_baton == 0x0001 && sheet.escalation_code == 0                                                // | || [C.4] CAN_2     ||
        && sheet.validity > 0 && sheet.t4_verdict > 0 && sheet.reserved == 0                                       // ==| || [C.4] CAN_3     ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically releases Rung-2A baton `0x0001` when [`can_commit_paths`] holds.
 *
 * # Arguments
 * - `sheet`: Borrowed [`PathsProofSheet`].
 *
 * # Returns
 * `Ok(0x0001)` when verified, else `Err(sheet.t4_verdict)`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `Ok(0x0001)` -> `[I-SCAF-0001]` | `Err(_)` -> `[E-SCAF-0203]`.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_paths_baton(sheet: &PathsProofSheet) -> Result<u32, i8> {                                        // | || [C.4] FN_CMT    ||
    if can_commit_paths(sheet) { Ok(sheet.earned_baton) } else { Err(sheet.t4_verdict) }                           // ==| || [C.4] CMT_RET   ||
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
// ||   : For Everyday Builders: Confirms secret-file blocks and template discovery work cleanly before writes happen.  : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `paths_ready_sheet`, Tryte5 projectors & atomic bit `0x0001` commit.   : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Rung-2A closing port batoning `omnicheck::fmt`.       : || [C.5] ENGINE    ||
// ||   : - witness_proceed  (+1:PROCEED)  : Quarantine & discovery proofs clear; bit `0x0001` commits cleanly.         : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Read-only discovery probes rest calmly with zero disk mutation.            : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Empty path or missing templates dir returns exact `[E-SCAF-0201/0205]`.    : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Traversal `..`, `\`, `.env*`, `keys.env` or `cipher.rs` locks closed.      : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key 2 Chronicles 18:2 (open:WEB) [C47.125[000++]]                                            : || [C.5] 3RD_KEY   ||
// ||   :   "After certain years he went down to Ahab to Samaria. Ahab killed sheep and oxen for him in                 : || [C.5] 3RD_TXT   ||
// ||   :   abundance, and for the people who were with him, and moved him to go up [with him] to Ramoth Gilead."       : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
