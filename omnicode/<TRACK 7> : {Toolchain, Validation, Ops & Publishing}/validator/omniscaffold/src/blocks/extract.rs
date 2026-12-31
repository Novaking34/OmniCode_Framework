// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Scaffold Rung 5A Block 1..5 Extractor   | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, 5-block slicer chassis, seams & laws.     | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Identity Ontology ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omniscaffold/src/blocks/extract.rs                                                     | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omniscaffold.blocks.extract                                            | || [M.2] ID        ||
// || | @group         track7.validator.omniscaffold                                                                    | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 5A - Block 1..5 Slicer & Monotonic Append Validator                                 | || [M.2] LAYER     ||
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
// || | @role          Load Split/Wireframe Block 1..5 Slices & Enforce Monotonic `--append-block` Order                | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-5A Block Slicer Leaf)                        | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(L) single-pass block-boundary scan across split 5-file and single-wireframe templates          | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 (Block 1) | IDEAL=5 (5-Block) | MAX=5 (Blocks)                            | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: error, common, core, catalog | parent: blocks/mod.rs | out: stamp, cli                       | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Rejects out-of-order (`[E-SCAF-0502]`) and duplicate (`[E-SCAF-0503]`) block appends cleanly. | || [M.6] INVAR 2   ||
// || |                3. Preserves exact Block 1..5 walls across both split files and open-border/JSON wireframes.     | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Isaiah 65:21                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "And they shall build houses, and inhabit them; and they shall plant vineyards, and eat the fruit..."       : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Ezekiel 28:26                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "They shall dwell securely therein; yes, they shall build houses, and plant vineyards..."                   : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C77.207[+0+--]] (Isaiah 65:21) | [C87.42[-00+-]] (Ezekiel 28:26) dual-witness coordinates     : || [Z:-1] ANCHOR   ||
// ||   : @principle     Laying Block 1 through Block 5 strictly in order keeps every file structurally inhabitable     : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:b5d792b96cfcf6c2831d30a9:59e9d45b96299123bc44bb3d74e28984fcf9bf8b07899e8c      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Pulls out just Block 1, 2, 3, 4, or 5 from any OmniCode template and blocks you from : || [M.8] HUMAN     ||
// ||   :     accidentally appending Block 4 before Block 3 is written.                                                 : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Provides `load_block_text`, `slice_wireframe_block`, `detect_present_blocks`,  : || [M.8] INTERMED  ||
// ||   :     and `validate_append_order` with typed `[E-SCAF-05xx]` error returns.                                     : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep Rung-5A block slicer supporting all 43 split & wireframe     : || [M.8] ENGINE    ||
// ||   :     profiles (`md`, `adoc`, `yaml`, `json`, `jsonc`, `modelfile` + 15 split closed-wall families).            : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Rust ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | 5-Block Disk Loader & Slicer      | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Doc | O.2 Imports | O.3 Pins | O.4 Proof POD | O.5 Model | O.6 Gate             || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Blocks-Extract Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Rung-5A disk block loader & single-wireframe Block 1..5 boundary slicer.          | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc       : Closed `/*! ... */` docs with `[E-SCAF-0501]` slicing codes.        | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Imports     : `std::{fs, path::Path}` + Rungs `1..4` (`error..catalog`).          | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Slicer Pins          : Rev 5, leaf baton `0x01`, open-border `tag::block-*` markers.       | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Proof Sheet POD      : Fixed 16-byte `ExtractProofSheet` certifying Rung-5A invariants.    | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation | Z=0 THRESHOLD ]-----------------------------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Documents Block `1..=5` extraction across both `SplitFiveFiles` and `SingleWireframe` profiles.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Lets every family (`.rs`, `.md`, `.adoc`, `.json`, `.yaml`, `Modelfile`) emit clean single blocks.  | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A `/*! ... */` block keeping `cargo doc` clean.                                       | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Blocks-Extract Documentation ([MIN/REQ]) ]----------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Blocks-Extract Documentation ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Rung 5A Block `1..=5` disk loader and wireframe slicer for all `43` `omniscaffold` profiles.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SCAF-0402 | 248/0xF8 Bus]`: Backing template file missing or unreadable on disk.
 * - `[E-SCAF-0501 | 251/0xFB Crc]`: Requested block boundary could not be located in wireframe.
 */                                                                                                                  // | || [O.1] MOD_DOC7  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Strict Downward Import Firewall | Z=0 FIREWALL ]-------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits strictly `std::{fs, path::Path}` and Rung `1..4` crate modules.                              | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Rung 5A strictly downward below `blocks::order`, `stamp/`, and `cli/`.                        | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports inside O.2.1 only.                                                           | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard FS & Lower-Rung Imports ([MIN/REQ]) ]----------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Downward Slicer Bindings ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::fs;                                                                                                         // | || [O.2] USE_FS    ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PTH   ||
use crate::catalog::{CATALOG_SEALED, TemplateProfile};                                                               // | || [O.2] USE_CAT   ||
use crate::common::text::ensure_ascii_lf;                                                                            // | || [O.2] USE_TXT   ||
use crate::core::{BlockSlot, LayoutKind};                                                                            // | || [O.2] USE_COR   ||
use crate::error::{                                                                                                  // | || [O.2] USE_ER0   ||
    DIAG_BLOCK_PARSE_FAIL, DIAG_CATALOG_MISSING_FILE, ScaffoldError, ScaffoldResult,                                 // | || [O.2] USE_ER1   ||
};                                                                                                                   // | || [O.2] USE_ERE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Slicer Revision, Wireframe Tag & Baton Pins | Z=0 PINS ]-------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Pins Rev 5, leaf baton `0x01`, sealed flag & open-border `tag::block-*` / JSON block key markers.   | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Centralizes block boundary markers across `.adoc`, `.md`, `.yaml`, `.json`, `.jsonc` & `Modelfile`. | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Static 5-element arrays checked compile-time in Block 4 `A.1`.                                      | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Interface Revision & Wireframe Block Markers ([MIN/REQ]) ]----------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Immutable Block-Boundary Markers ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/** Blocks-extract interface ABI revision pin (`Rev 5`). */                                                          // | || [O.3] DOC_REV   ||
pub const BLOCKS_EXTRACT_INTERFACE_REV: u32 = 5;                                                                   // ==| || [PIN] REV=5     ||
/** Leaf baton bit assigned to `blocks::extract` (`0x01`). */                                                        // | || [O.3] DOC_BTN   ||
pub const BLOCKS_EXTRACT_BATON: u32 = 0x01;                                                                          // | || [PIN] BTN=01    ||
/** Compile-time O(1) sealed flag for `blocks::extract` (`1`). */                                                    // | || [O.3] DOC_SL    ||
pub const BLOCKS_EXTRACT_SEALED: u32 = if CATALOG_SEALED == 1 { 1 } else { 0 };                                      // | || [PIN] SEALED    ||
/** Canonical open-border `tag::block-*` start markers for Blocks `1..=5`. */                                        // | || [O.3] DOC_OT    ||
pub const OPEN_BLOCK_START_TAGS: [&str; 5] = [                                                                       // | || [O.3] OT_0      ||
    "tag::block-1-metadata[]",                                                                                       // | || [O.3] OT_1      ||
    "tag::block-2-axioms[]",                                                                                         // | || [O.3] OT_2      ||
    "tag::block-3-theorem[]",                                                                                        // | || [O.3] OT_3      ||
    "tag::block-4-proofs[]",                                                                                         // | || [O.3] OT_4      ||
    "tag::block-5-statement[]",                                                                                      // | || [O.3] OT_5      ||
];                                                                                                                   // | || [O.3] OT_E      ||
/** Canonical JSON top-level block object keys for Blocks `1..=5`. */                                                // | || [O.3] DOC_JK    ||
pub const JSON_BLOCK_KEYS: [&str; 5] = [                                                                             // | || [O.3] JK_0      ||
    "\"block_1_metadata\"",                                                                                          // | || [O.3] JK_1      ||
    "\"block_2_opening\"",                                                                                           // | || [O.3] JK_2      ||
    "\"block_3_body\"",                                                                                              // | || [O.3] JK_3      ||
    "\"block_4_audit\"",                                                                                             // | || [O.3] JK_4      ||
    "\"block_5_closing\"",                                                                                           // | || [O.3] JK_5      ||
];                                                                                                                   // | || [O.3] JK_E      ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Fixed 16-Byte Extract Proof Sheet POD | Z=0 ONTOLOGY ]-------------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `ExtractProofSheet` certifying Rung-5A block extraction invariants.                         | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Block 4 self-audit telemetry stack-only and uniform across all `omniscaffold` leaves.         | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` 16-byte POD verified statically in Block 4 `A.1`.                                      | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: `ExtractProofSheet` Record ([STD]) ]--------------------------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: ExtractProofSheet Layout ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/** Fixed 16-byte `#[repr(C)]` Proof Sheet certifying `blocks::extract` Block 4 checks. */                           // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Copy, Clone, Debug, Eq, PartialEq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct ExtractProofSheet {                                                                                       // | || [O.4] PS_DEF    ||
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
// ||   : For Everyday Builders: Pulls any single Block 1..5 cleanly from either 5-file or wireframe template families. : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Centralizes `BLOCK 1..5:`, `tag::block-*` & JSON key slicing markers in B2.      : || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-5A (`0x01`) read-only loader feeding `blocks::order` & `stamp/`.   : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Split & Wireframe 5-Block Slicer          | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Wireframe Slice | [B.2] Disk Loader | [B.3] Status Gate | [B.4] Contract      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAV MAP ]------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Wireframe Slicer : `extract_wireframe_block` slicing open-100 & JSON wireframes.   | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Disk Loaders     : `load_block_slice` & `load_full_template` across all 43 sets.   | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Status Gate      : `eval_extract_verdict` certifying Rung-5A readiness cleanly.    | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate : Pure single-block slicer honoring 1-block/file/turn discipline. | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Single-Wireframe Block 1..5 Slicer | Z=0 SLICER ]---------------------------------------------+ || [B.1] SLICER    ||
// || | DOC: WHAT - Extracts exact Block `1..=5` slices from open-border (`.adoc/.md/.yaml/.modelfile/.jsonc`) & JSON.  | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Enables `--block 1..5` and `--append-block` on every single-wireframe family just like 5-file sets. | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Locates exact top-level block boundary headers and extracts `[start..next_start)` cleanly.          | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `extract_wireframe_block` ([MIN/REQ]) ]------------------------------------------------------------ | || [B.1.1] SLICE   ||
// || | - - [ Group B.1.1.a: Boundary Marker Detector & `extract_wireframe_block` ] - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
fn is_wireframe_block_header(line: &str, slot: BlockSlot, pure_json: bool) -> bool {                                 // | || [B.1] FN_WBH    ||
    if pure_json {                                                                                                   // | || [B.1] WBH_JS0   ||
        let key = JSON_BLOCK_KEYS[slot.as_index()];                                                                  // | || [B.1] WBH_JS1   ||
        let trimmed = line.trim_start();                                                                             // | || [B.1] WBH_JS2   ||
        return line.starts_with("  \"") && trimmed.starts_with(key) && trimmed.contains(": {");                      // | || [B.1] WBH_JS3   ||
    }                                                                                                                // | || [B.1] WBH_JSE   ||
    let t = line.trim_start();                                                                                       // | || [B.1] WBH_T     ||
    let banner = slot.banner_marker();                                                                               // | || [B.1] WBH_BN    ||
    let has_open_prefix = t.starts_with("// ===[ ")                                                                  // | || [B.1] WBH_PFX0  ||
        || t.starts_with("<!-- ===[ ") || t.starts_with("# ===[ ");                                                  // | || [B.1] WBH_PFX   ||
    has_open_prefix && t.contains(banner)                                                                          // ==| || [B.1] WBH_RET   ||
}                                                                                                                    // | || [B.1] FN_WBHE   ||
/**
 * Extracts a single Universal Block (`1..=5`) slice from a single-wireframe template buffer.
 *
 * Handles pure RFC-8259 JSON (`"block_1_metadata": {` .. `"block_5_closing": {`) as well as
 * open-border `.adoc`, `.md`, `.jsonc`, `.yaml`, and `.modelfile` (`=== [ BLOCK K: ... ]`).
 *
 * # Arguments
 * - `raw`: Complete single-wireframe template text (pure ASCII + LF).
 * - `slot`: Target [`BlockSlot`] (`1..=5`) to extract.
 *
 * # Returns
 * `Ok(String)` containing the exact slice terminated with `\n`, or `Err(ScaffoldError)` with
 * `[E-SCAF-0501]` if block boundary headers are missing.
 *
 * # Panics & Invariants
 * Never panics; zero disk I/O; includes Block 1 preamble lines (such as JSON `{` or frontmatter).
 *
 * # Diagnostic & DAR Codes
 * - `[E-SCAF-0501 | Tryte5 251/0xFB TrapCrc]`: Requested block boundary not found in wireframe.
 */                                                                                                                  // | || [B.1] DOC_EWB   ||
pub fn extract_wireframe_block(raw: &str, slot: BlockSlot) -> ScaffoldResult<String> {                               // | || [B.1] FN_EWB    ||
    let lines: Vec<&str> = raw.lines().collect();                                                                    // | || [B.1] EWB_LN    ||
    let pure_json = raw.trim_start().starts_with('{') && !raw.contains("// ===[ BLOCK 1:");                          // | || [B.1] EWB_JS    ||
    let mut starts: [Option<usize>; 5] = [None; 5];                                                                  // | || [B.1] EWB_ST    ||
    for (idx, line) in lines.iter().enumerate() {                                                                    // | || [B.1] EWB_LP    ||
        for s in BlockSlot::all() {                                                                                  // | || [B.1] EWB_SL    ||
            if starts[s.as_index()].is_none() && is_wireframe_block_header(line, s, pure_json) {                     // | || [B.1] EWB_HIT   ||
                starts[s.as_index()] = Some(idx);                                                                    // | || [B.1] EWB_SET   ||
            }                                                                                                        // | || [B.1] EWB_HITE  ||
        }                                                                                                            // | || [B.1] EWB_SLE   ||
    }                                                                                                                // | || [B.1] EWB_LPE   ||
    let s_idx = slot.as_index();                                                                                     // | || [B.1] EWB_SI    ||
    let Some(mut start_line) = starts[s_idx] else {                                                                  // | || [B.1] EWB_MS0   ||
        return Err(ScaffoldError::new(                                                                               // | || [B.1] EWB_MS1   ||
            DIAG_BLOCK_PARSE_FAIL,                                                                                   // | || [B.1] EWB_MS2   ||
            format!(                                                                                                 // | || [B.1] EWB_MS3A  ||
                "Wireframe missing Block {} ({}) boundary header",                                                   // | || [B.1] EWB_MS3B  ||
                slot.as_num(), slot.canonical_name(),                                                                // | || [B.1] EWB_MS3C  ||
            ),                                                                                                       // | || [B.1] EWB_MS3   ||
        ));                                                                                                          // | || [B.1] EWB_MS4   ||
    };                                                                                                               // | || [B.1] EWB_MSE   ||
    if slot == BlockSlot::Metadata { start_line = 0; }                                                               // | || [B.1] EWB_B1    ||
    let mut end_line = lines.len();                                                                                  // | || [B.1] EWB_END   ||
    if let Some(&pos) = starts.iter().skip(s_idx + 1).flatten().next() {                                             // | || [B.1] EWB_NL    ||
        end_line = pos;                                                                                              // | || [B.1] EWB_NF    ||
    }                                                                                                                // | || [B.1] EWB_NLE   ||
    while end_line > start_line && lines[end_line - 1].trim().is_empty() { end_line -= 1; }                          // | || [B.1] EWB_TRM   ||
    let mut out = lines[start_line..end_line].join("\n");                                                            // | || [B.1] EWB_JN    ||
    out.push('\n');                                                                                                  // | || [B.1] EWB_LF    ||
    Ok(out)                                                                                                        // ==| || [B.1] EWB_RET   ||
}                                                                                                                    // | || [B.1] FN_EWBE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Disk Template Loaders (`load_block_slice` & `load_full_template`) | Z=0 LOADERS ]-----------+ || [B.2] LOADERS   ||
// || | DOC: WHAT - Reads split 5-file blocks or full single-wireframes from `templates_dir` and validates ASCII/LF.    | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Gives `stamp::render` one unified block-loading contract across all 21 families / 43 profiles.      | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Switches cleanly on `profile.layout` (`SplitFiveFiles` vs `SingleWireframe`).                       | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `load_block_slice` & `load_full_template` ([MIN/REQ]) ]-------------------------------------------- | || [B.2.1] LOAD    ||
// || | - - [ Group B.2.1.a: Read-Only Disk Template Loaders ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
fn read_checked_template(path: &Path) -> ScaffoldResult<String> {                                                    // | || [B.2] FN_RCT    ||
    let raw = fs::read_to_string(path).map_err(|e| ScaffoldError::new(                                               // | || [B.2] RCT_RD    ||
        DIAG_CATALOG_MISSING_FILE, format!("Failed reading template {}: {e}", path.display()),                       // | || [B.2] RCT_ERR   ||
    ))?;                                                                                                             // | || [B.2] RCT_RDE   ||
    ensure_ascii_lf(&raw)?;                                                                                          // | || [B.2] RCT_HYG   ||
    Ok(raw)                                                                                                        // ==| || [B.2] RCT_RET   ||
}                                                                                                                    // | || [B.2] FN_RCTE   ||
/**
 * Loads one requested Universal Block (`1..=5`) for `profile` from `templates_dir`.
 *
 * # Arguments
 * - `templates_dir`: Verified living `validator/templates/` directory.
 * - `profile`: Resolved [`TemplateProfile`].
 * - `slot`: Requested [`BlockSlot`] (`1..=5`).
 *
 * # Returns
 * `Ok(String)` containing the verified ASCII+LF block slice, or `Err(ScaffoldError)`.
 *
 * # Panics & Invariants
 * Never panics; strictly read-only disk access.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SCAF-0402]` missing template | `[E-SCAF-0501]` missing wireframe block header.
 */                                                                                                                  // | || [B.2] DOC_LBS   ||
pub fn load_block_slice(                                                                                             // | || [B.2] FN_LBS0   ||
    templates_dir: &Path, profile: &TemplateProfile, slot: BlockSlot,                                                // | || [B.2] FN_LBS1   ||
) -> ScaffoldResult<String> {                                                                                        // | || [B.2] FN_LBS    ||
    match profile.layout {                                                                                           // | || [B.2] LBS_M     ||
        LayoutKind::SplitFiveFiles => {                                                                              // | || [B.2] LBS_SP0   ||
            let Some(rel) = profile.files.get(slot.as_index()) else {                                                // | || [B.2] LBS_SP1   ||
                return Err(ScaffoldError::new(                                                                       // | || [B.2] LBS_SP2   ||
                    DIAG_BLOCK_PARSE_FAIL,                                                                           // | || [B.2] LBS_SP3   ||
                    format!("Profile '{}' missing block {} file path", profile.id, slot.as_num()),                   // | || [B.2] LBS_SP4   ||
                ));                                                                                                  // | || [B.2] LBS_SP5   ||
            };                                                                                                       // | || [B.2] LBS_SP6   ||
            read_checked_template(&templates_dir.join(rel))                                                          // | || [B.2] LBS_SP7   ||
        }                                                                                                            // | || [B.2] LBS_SPE   ||
        LayoutKind::SingleWireframe => {                                                                             // | || [B.2] LBS_WF0   ||
            let full = load_full_template(templates_dir, profile)?;                                                  // | || [B.2] LBS_WF1   ||
            extract_wireframe_block(&full, slot)                                                                     // | || [B.2] LBS_WF2   ||
        }                                                                                                            // | || [B.2] LBS_WFE   ||
    }                                                                                                              // ==| || [B.2] LBS_ME    ||
}                                                                                                                    // | || [B.2] FN_LBSE   ||
/**
 * Loads the complete single-wireframe template file for `profile` from `templates_dir`.
 *
 * # Arguments
 * - `templates_dir`: Verified living `validator/templates/` directory.
 * - `profile`: Resolved [`TemplateProfile`] (`SingleWireframe` or fallback first file).
 *
 * # Returns
 * `Ok(String)` containing the verified ASCII+LF wireframe contents.
 *
 * # Panics & Invariants
 * Never panics; strictly read-only disk access.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SCAF-0402 | Tryte5 248/0xF8 TrapBus]`: Missing or unreadable wireframe file.
 */                                                                                                                  // | || [B.2] DOC_LFT   ||
pub fn load_full_template(                                                                                           // | || [B.2] FN_LFT0   ||
    templates_dir: &Path, profile: &TemplateProfile,                                                                 // | || [B.2] FN_LFT1   ||
) -> ScaffoldResult<String> {                                                                                        // | || [B.2] FN_LFT    ||
    let Some(rel) = profile.files.first() else {                                                                     // | || [B.2] LFT_0     ||
        return Err(ScaffoldError::new(                                                                               // | || [B.2] LFT_E1    ||
            DIAG_CATALOG_MISSING_FILE,                                                                               // | || [B.2] LFT_E2A   ||
            format!("Profile '{}' declares zero template files", profile.id),                                        // | || [B.2] LFT_E2    ||
        ));                                                                                                          // | || [B.2] LFT_E3    ||
    };                                                                                                               // | || [B.2] LFT_1     ||
    read_checked_template(&templates_dir.join(rel))                                                                // ==| || [B.2] LFT_RET   ||
}                                                                                                                    // | || [B.2] FN_LFTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Extract-Leaf Readiness Gate | Z=0 GATE ]-------------------------------------------------+ || [B.3] GATE      ||
// || | DOC: WHAT - Evaluates Rung-5A readiness from revision pin, lower seal & self-audit flag.                        | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 `extract_proof_sheet` and Block 5 closing port on one `const fn`.                   | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Zero-heap `const fn eval_extract_verdict` returning `+1`, `-1`, or `-2`.                            | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `eval_extract_verdict` ([MIN/REQ]) ]--------------------------------------------------------------- | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_extract_verdict` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/** Evaluates Rung-5A block-slicer readiness as a quad-state T4 weight (`+1`, `-1`, `-2`). */                        // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_extract_verdict(rev: u32, ready: bool) -> i8 {                                                     // | || [B.3] FN_EV     ||
    if BLOCKS_EXTRACT_SEALED != 1 || rev != BLOCKS_EXTRACT_INTERFACE_REV { -2 }                                      // | || [B.3] EV_RET0   ||
    else if !ready { -1 } else { 1 }                                                                               // ==| || [B.3] EV_RET    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] CONTRACT  ||
// ||   : For Everyday Builders: Pulls one clean block (1..5) from any language or config wireframe without guesswork.  : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Handles both 5-file Option A sets and all 6 single-wireframe formats uniformly.  : || [B.4] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Read-only Rung-5A slicer interlocked on `CATALOG_SEALED == 1`.          : || [B.4] ENGINE    ||
// ||   : @body_contract class=rust_body.lib | subsystems=3 | zero_deps=true | zero_unsafe=true | no_leak=true          : || [B.4] CONTR_1   ||
// ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=3 | groups=3                                : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Rung-5A Extract QA       | [Z:+1] AUDIT  || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Calipers | [A.2] Self-Audit | [A.3] Triad | [A.4] Tests | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX (class=rust_audit.lib | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ATRIUM ]-------------------+ || [MIN/REQ] A.0   ||
// || | - [A.1..A.3] [VERIFY]/[VALIDATE]/[ASSERT] : Calipers (`5` open/JSON markers, 16B POD), self-audit & triad.      | || [A.0] STEP_1    ||
// || | - [A.4..A.6] [EMERGE]/[PROOF]/[WHY]       : Inline tests, 1x `extract_proof_sheet` (`0x01`) & `@audit_contract`.| || [A.0] STEP_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 VERIFY ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks Rev 5, `5` open & JSON markers, `BLOCKS_EXTRACT_BATON == 0x01` & 16B `ExtractProofSheet`.     | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents compile-time marker table or POD layout drift before slicing runs.                         | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Static `const _: () = assert!(...)` assertions verified before runtime.                             | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Pins & POD Size Assertions ([MIN/REQ]) ]---------------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Const Calipers & `extract_static_proof` ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(BLOCKS_EXTRACT_INTERFACE_REV == 5 && BLOCKS_EXTRACT_SEALED == 1);                              // | || [A.1] CAL_REV   ||
const _: () = assert!(OPEN_BLOCK_START_TAGS.len() == 5 && JSON_BLOCK_KEYS.len() == 5);                               // | || [A.1] CAL_MRK   ||
const _: () = assert!(                                                                                               // | || [A.1] CAL_PS0   ||
    BLOCKS_EXTRACT_BATON == 0x01 && std::mem::size_of::<ExtractProofSheet>() == 16                                   // | || [A.1] CAL_PS1   ||
);                                                                                                                   // | || [A.1] CAL_PS    ||
/** Certifies Rung-5A compile-time block-slicer invariants cleanly. */                                               // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn extract_static_proof() -> bool {                                                                        // | || [A.1] FN_SP     ||
    BLOCKS_EXTRACT_INTERFACE_REV == 5 && BLOCKS_EXTRACT_SEALED == 1 && JSON_BLOCK_KEYS.len() == 5                  // ==| || [A.1] SP_RET    ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Runtime Self-Audit) | Z=0 VALIDATE ]--------------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies open-border & pure-JSON wireframe slicing across Blocks 1..5 plus missing-header error.    | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms `--block 1..5` slicing works across both comment and JSON wireframes deterministically.    | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - `extract_self_audit` slices synthetic `.adoc` and `.json` wireframes purely in memory.              | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Runtime Slicer Self-Audit ([MIN/REQ]) ]------------------------------------------------------------ | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `extract_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/** Runs zero-I/O self-audit over open-border and pure-JSON single-wireframe slicing. */                             // | || [A.2] DOC_SA    ||
#[must_use]                                                                                                          // | || [A.2] MU_SA     ||
pub fn extract_self_audit() -> bool {                                                                                // | || [A.2] FN_SA     ||
    let open = "// ===[ BLOCK 1: M ]===\na\n// ===[ BLOCK 2: O ]===\nb\n";                                           // | || [A.2] SA_OP     ||
    let json = concat!(                                                                                              // | || [A.2] SA_JS0    ||
        "{\n  \"block_1_metadata\": {\n    \"x\": 1\n  },\n",                                                        // | || [A.2] SA_JS1    ||
        "  \"block_2_opening\": {\n  }\n}\n",                                                                        // | || [A.2] SA_JS2    ||
    );                                                                                                               // | || [A.2] SA_JS     ||
    let ok_open = extract_wireframe_block(open, BlockSlot::Opening)                                                  // | || [A.2] SA_O10    ||
        .is_ok_and(|s| s.contains("BLOCK 2:"));                                                                      // | || [A.2] SA_O1     ||
    let ok_json = extract_wireframe_block(json, BlockSlot::Metadata)                                                 // | || [A.2] SA_J10    ||
        .is_ok_and(|s| s.contains("block_1_metadata"));                                                              // | || [A.2] SA_J1     ||
    let bad = extract_wireframe_block("no markers here\n", BlockSlot::Body).is_err();                                // | || [A.2] SA_BD     ||
    extract_static_proof() && ok_open && ok_json && bad                                                            // ==| || [A.2] SA_RET    ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate | Z=0 TRIAD ]------------------------------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Grades Rung-5A readiness via `eval_extract_verdict`.                                                | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Supplies Block 4 `A.5` `extract_proof_sheet` cleanly.                                               | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - `const fn extract_triad_gate`.                                                                      | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `extract_triad_gate` ([MIN/REQ]) ]----------------------------------------------------------------- | || [A.3.1] GATE    ||
// || | - - [ Group A.3.1.a: `extract_triad_gate` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
/** Grades Rung-5A extract readiness as `+1`, `-1`, or `-2`. */                                                      // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub const fn extract_triad_gate(audit_ok: bool) -> i8 {                                                              // | || [A.3] FN_TG     ||
    eval_extract_verdict(BLOCKS_EXTRACT_INTERFACE_REV, audit_ok)                                                   // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Rung-5A Block Extract Signal Semantics              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_markers@R20 | A.2=extract_self_audit@R10 | A.3=extract_triad_gate@R15 | A.4=extract_tests@R5 | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Always Pass/Never Fail/Assertions/Emergence Suite | Z=0 UNIT ]--------------------+ || [A.4] UNIT      ||
// || | DOC: WHAT - Exercises live disk slicing across `.rs`, `.md`, `.json` & `.yaml` under `#[cfg(test)]`.            | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Proves all 6 single-wireframe families slice cleanly against real templates.                        | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Targeted unit check inside `mod tests`.                                                             | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Inline Verification Suite ([STD]) ]---------------------------------------------------------------- | || [A.4.1] TESTS   ||
// || | - - [ Group A.4.1.a: `blocks::extract::tests` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW_IT  ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn sec1_to_sec4_extract_live_wireframes_and_proof_sheet() {                                                      // | || [A.4] T1_FN     ||
        let sheet = extract_proof_sheet();                                                                           // | || [A.4] T1_SH     ||
        assert_eq!(sheet.earned_baton, BLOCKS_EXTRACT_BATON);                                                        // | || [A.4] T1_A1     ||
        let root = crate::common::paths::discover_templates_root(None).expect("templates root");                     // | || [A.4] T1_RT     ||
        for id in ["adoc", "md", "json", "jsonc", "yaml", "modelfile"] {                                             // | || [A.4] T1_LP     ||
            let prof = crate::catalog::find_profile(id).expect("wireframe profile");                                 // | || [A.4] T1_PF     ||
            for slot in BlockSlot::all() {                                                                           // | || [A.4] T1_SL     ||
                let s = load_block_slice(&root, prof, slot).expect("slice ok");                                      // | || [A.4] T1_LD     ||
                assert!(!s.trim().is_empty(), "{id} block {}", slot.as_num());                                       // | || [A.4] T1_A2     ||
            }                                                                                                        // | || [A.4] T1_SLE    ||
        }                                                                                                            // | || [A.4] T1_LPE    ||
    }                                                                                                                // | || [A.4] T1_END    ||
}                                                                                                                    // | || [A.4] MOD_TE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16B Proof Sheet Synthesizer | Z=0 PROOF ]-------------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16-byte `ExtractProofSheet` certifying Rung-5A (`0x01`) in 1x pass.                     | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Consumed directly by `blocks/mod.rs` to earn bit `0x01` in `0x03`.                                  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates static proof, self-audit & triad gate once into C-ABI `16B` POD.                          | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: `extract_proof_sheet` ([MIN/REQ]) ]---------------------------------------------------------------- | || [A.5.1] SYNTH   ||
// || | - - [ Group A.5.1.a: `extract_proof_sheet` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
/** Synthesizes [`ExtractProofSheet`] certifying Rung-5A (`earned_baton == 0x01` when clean). */                     // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn extract_proof_sheet() -> ExtractProofSheet {                                                                  // | || [A.5] FN_PS     ||
    let s1 = if extract_static_proof() { 1 } else { -2 };                                                            // | || [A.5] PS_S1     ||
    let sa = extract_self_audit();                                                                                   // | || [A.5] PS_SA     ||
    let s2 = if sa { 1 } else { -2 };                                                                                // | || [A.5] PS_S2     ||
    let s3 = extract_triad_gate(sa);                                                                                 // | || [A.5] PS_S3     ||
    let s4 = s3;                                                                                                     // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let ok = s1 > 0 && t4 > 0;                                                                                       // | || [A.5] PS_OK     ||
    ExtractProofSheet {                                                                                              // | || [A.5] PS_R0     ||
        earned_baton: if ok { BLOCKS_EXTRACT_BATON } else { 0 },                                                     // | || [A.5] PS_BTN    ||
        criteria_mask: if ok { 0x000F } else { 0 },                                                                  // | || [A.5] PS_MSK    ||
        escalation_code: if ok { 0 } else { 501 },                                                                   // | || [A.5] PS_ESC    ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_SECS   ||
        validity: if s1 > 0 && s2 > 0 { 1 } else { -2 }, soundness: s3, t4_verdict: t4, reserved: 0,                 // | || [A.5] PS_TAIL   ||
    }                                                                                                              // ==| || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Proves every single block slices cleanly out of both code sets and wireframes.         : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Synthesizes 16B `ExtractProofSheet` releasing bit `0x01` into `blocks/mod.rs`.   : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-write `rust_audit.lib` testing all 6 wireframe formats live.       : || [A.6] ENGINE    ||
// ||   : @audit_contract class=rust_audit.lib | four_sections=true | proof_sheet=true | zero_deps=true | no_leak=true  : || [A.6] CONTR_1   ||
// ||   : @audit_contract+ audience=tri | schema_tier=standard | subsections=5 | groups=5                               : || [A.6] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING STATEMENT BLOCK | [OUT] OMNICODE | AUDIT --> CLOSING | Rung-5A Extract Exit         | [Z:+1] CLOSE || [Z:+1] CLOSING  ||
// || Level 2 Ports: [C.0] Index | [C.1] Ready | [C.2] Project | [C.3] Seal | [C.4] Commit & 3rd Key | [C.5] Contract     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: EXIT INDEX (class=rust_closing.lib | C.0 -> C.1..C.5 | CLOSING --> NEXT) | Z=0 INDEX ]-----------------+ || [MIN/REQ] C.0   ||
// || | - [C.1..C.2] Ready gate (`extract_ready_sheet`, `is_extract_ready`) & triad projections.                        | || [C.0] STEP_1    ||
// || | - [C.3..C.5] Module seal (`EXTRACT_CLOSING_SEALED`), `commit_extract_baton`, 3rd key & `@closing_contract`.     | || [C.0] STEP_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] Execution Readiness & Proof-Sheet Exit Gate | Z=0 READY ]---------------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Exposes `extract_ready_sheet`, `is_extract_ready` & `extract_status` over `extract_proof_sheet`.    | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Lets `blocks/mod.rs` consume Rung-5A proof status cleanly without duplicating logic.                | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Thin wrappers over Block 4 `A.5` `extract_proof_sheet()`.                                           | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `extract_ready_sheet`, `is_extract_ready` & `extract_status` ([MIN/REQ]) ]------------------------- | || [C.1.1] READY   ||
// || | - - [ Group C.1.1.a: Ready Exit Accessors ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/** Returns the cached 16-byte [`ExtractProofSheet`] certifying Rung-5A readiness. */                                // | || [C.1] DOC_RS    ||
#[must_use]                                                                                                          // | || [C.1] MU_RS     ||
pub fn extract_ready_sheet() -> ExtractProofSheet { extract_proof_sheet() }                                        // ==| || [C.1] FN_RS     ||
/** Returns 16B [`ExtractProofSheet`] Flight Card alias for Rung 5A (`1x`). */                                       // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn extract_flight_card() -> ExtractProofSheet { extract_proof_sheet() }                                        // ==| || [C.1] FN_FC     ||
/** Returns `true` strictly when Rung 5A earns `BLOCKS_EXTRACT_BATON` (`0x01`). */                                   // | || [C.1] DOC_IR    ||
#[must_use]                                                                                                          // | || [C.1] MU_IR     ||
pub fn is_extract_ready() -> bool { extract_proof_sheet().earned_baton == BLOCKS_EXTRACT_BATON }                   // ==| || [C.1] FN_IR     ||
/** Returns quad-state T4 verdict (`+1`, `-1`, `-2`) for `blocks::extract`. */                                       // | || [C.1] DOC_ST    ||
#[must_use]                                                                                                          // | || [C.1] MU_ST     ||
pub fn extract_status() -> i8 { extract_proof_sheet().t4_verdict }                                                 // ==| || [C.1] FN_ST     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Tri-Audience Readiness Projections | Z=0 PROJECT ]-------------------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects Rung-5A readiness for human dashboards, intermediate telemetry & DAR agents.               | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps status formatting uniform across all `omniscaffold` leaves.                                   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Zero-heap `const fn` / static string projections.                                                   | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Human, Telemetry & DAR Projections ([STD]) ]------------------------------------------------------- | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: Tri-Audience Projections ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Split & 6 wireframe block extractors verified; baton `0x01` earned )                | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Pure in-memory block slicer resting cleanly at standby )                            | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Closing <-- Audit <-- Body: malformed block slice rejected `[E-SCAF-0501]` )        | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Static caliper or `CATALOG_SEALED` drift locks Rung 5A closed )                     | || [C.2] POS_4     ||
/** Returns a concise human-readable readiness line for `blocks::extract`. */                                        // | || [C.2] DOC_PH    ||
#[must_use]                                                                                                          // | || [C.2] MU_PH     ||
pub const fn project_extract_human(verdict: i8) -> &'static str {                                                    // | || [C.2] FN_PH     ||
    if verdict > 0 {                                                                                                 // | || [C.2] PH_IF     ||
        "blocks::extract READY (split + 6 wireframe formats)"                                                        // | || [C.2] PH_OK     ||
    } else {                                                                                                         // | || [C.2] PH_EL     ||
        "blocks::extract FAULT"                                                                                      // | || [C.2] PH_ERR    ||
    }                                                                                                              // ==| || [C.2] PH_RET    ||
}                                                                                                                    // | || [C.2] FN_PHE    ||
/** Returns the DAR Tryte5 trunk byte (`246` proceed vs `251` crc) for `blocks::extract`. */                         // | || [C.2] DOC_PD    ||
#[must_use]                                                                                                          // | || [C.2] MU_PD     ||
pub const fn project_extract_dar_trunk(verdict: i8) -> u8 { if verdict > 0 { 246 } else { 251 } }                  // ==| || [C.2] FN_PD     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [SEAL] Module Identity & O(1) Closing Seal | Z=0 SEAL ]------------------------------------------------+ || [C.3] SEAL      ||
// || | DOC: WHAT - Publishes `EXTRACT_MODULE_ID` and `EXTRACT_CLOSING_SEALED` (`1`).                                   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors Rung-5A identity inside `src/registry.toml` and `blocks/mod.rs`.                            | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Static constants verified by `can_commit_extract`.                                                  | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module ID & Closing Seal Constants ([MIN/REQ]) ]--------------------------------------------------- | || [C.3.1] SEAL    ||
// || | - - [ Group C.3.1.a: Identity & O(1) Seal ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/** Canonical OmniCode module identifier for `blocks::extract`. */                                                   // | || [C.3] DOC_ID    ||
pub const EXTRACT_MODULE_ID: &str = "omnicode.track7.validator.omniscaffold.blocks.extract";                       // ==| || [C.3] SEAL_ID   ||
/** O(1) closing seal (`1` iff `BLOCKS_EXTRACT_SEALED == 1`). */                                                     // | || [C.3] DOC_SL    ||
pub const EXTRACT_CLOSING_SEALED: u32 = BLOCKS_EXTRACT_SEALED;                                                     // ==| || [C.3] SEALED    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Baton Release & Triadic 3rd Key Reconciliation | Z=0 COMMIT ]---------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Releases Rung-5A baton `0x01` strictly when `ExtractProofSheet` clears (`+1:PROCEED`).              | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Closes the `extract` -> `order` -> `blocks/mod.rs` ladder cleanly with ALGO-02 3rd key witness.     | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_extract` + `commit_extract_baton` + `@scripture_third_key`.                             | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: `can_commit_extract` & `commit_extract_baton` ([MIN/REQ]) ]---------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: Baton Commit & 3rd Key Witness ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
/** Returns `true` strictly when `sheet` clears Rung-5A verification (`0x01`). */                                    // | || [C.4] DOC_CC    ||
#[must_use]                                                                                                          // | || [C.4] MU_CC     ||
pub const fn can_commit_extract(sheet: &ExtractProofSheet) -> bool {                                                 // | || [C.4] FN_CC     ||
    EXTRACT_CLOSING_SEALED == 1 && sheet.t4_verdict > 0                                                              // | || [C.4] CC_RET0   ||
        && sheet.earned_baton == BLOCKS_EXTRACT_BATON                                                              // ==| || [C.4] CC_RET    ||
}                                                                                                                    // | || [C.4] FN_CCE    ||
/** Commits Rung-5A leaf baton (`0x01`) or `0` on fault. */                                                          // | || [C.4] DOC_CB    ||
#[must_use]                                                                                                          // | || [C.4] MU_CB     ||
pub fn commit_extract_baton() -> u32 {                                                                               // | || [C.4] FN_CB     ||
    let sheet = extract_proof_sheet();                                                                               // | || [C.4] CB_SH     ||
    if can_commit_extract(&sheet) { sheet.earned_baton } else { 0 }                                                // ==| || [C.4] CB_RET    ||
}                                                                                                                    // | || [C.4] FN_CBE    ||
// || | @scripture_third_key Zechariah 14:8 (open:WEB) [C94.242[+++++]]                                                 | || [C.4] THIRD_KEY ||
// || | @scripture_third_key_text "It will happen in that day, that living waters will go out from Jerusalem; half of   | || [C.4] KEY_TXT   ||
// || |   them toward the eastern sea, and half of them toward the western sea; in summer and in winter will it be."    | || [C.4] KEY_TXT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WHY] Tri-Audience WHY & Closing Contract (CLOSING --> NEXT) | Z=-1 SANCTUARY ] - - - - - - - - - - -+ || [C.5] CONTRACT  ||
// ||   : For Everyday Builders: Confirms single-block slicing is proven across split and wireframe templates.          : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Commits Rung-5A baton `0x01` cleanly into `blocks/mod.rs` (`0x03 -> 0x0020`).    : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep `rust_closing.lib` closing Rung 5A on `CPI- : -SI (CLEAR)`.    : || [C.5] ENGINE    ||
// ||   : - witness_proceed  (+1:PROCEED)  : Split & 6 wireframe extractors verified; bit `0x01` commits cleanly.       : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : In-memory block slicer rests cleanly without disk side effects.            : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Missing or malformed block markers return `[E-SCAF-0501]`.                 : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken seal or `CATALOG_SEALED` drift locks Rung 5A closed.                : || [C.5] WIT_NULL  ||
// ||   : @closing_contract class=rust_closing.lib | flight_card=true | double_rail=true | t4_positions=4               : || [C.5] CONTR_1   ||
// ||   : @closing_contract+ witness_states=4 | third_key=true | zero_deps=true | no_leak=true | audience=tri           : || [C.5] CONTR_2   ||
// ||   : @closing_contract+ schema_tier=standard | subsections=4 | groups=4                                            : || [C.5] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
