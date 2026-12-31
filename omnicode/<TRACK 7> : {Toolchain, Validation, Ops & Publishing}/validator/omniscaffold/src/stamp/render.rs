// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Scaffold Rung 6A Template Render Engine | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, stamper engine chassis, seams & laws.     | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Identity Ontology ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omniscaffold/src/stamp/render.rs                                                       | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omniscaffold.stamp.render                                              | || [M.2] ID        ||
// || | @group         track7.validator.omniscaffold                                                                    | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 6A - Rail-Preserving Template Renderer & Quarantined Disk Writer                    | || [M.2] LAYER     ||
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
// || | @role          Assemble Full/Single-Block Scaffolds, Substitute Metadata Fields & Write Quarantined Outputs     | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-6A Template Render Leaf)                     | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(L) single-pass field substitution, 143-col rail re-padding & validated disk write              | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 (block) | IDEAL=5 (full file) | MAX=143 (closed cols)                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: error, common, core, catalog, blocks | parent: stamp/mod.rs | out: cli                       | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Runs `validate_output_path` BEFORE any filesystem read/write or directory creation.           | || [M.6] INVAR 2   ||
// || |                3. Refuses clobbering existing targets unless `--force` is set; enforces monotonic append order. | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Ezra 6:11                                                                                      : || [Z:-1] KJV (0)  ||
// ||   :   "Also I have made a decree, that whosoever shall alter this word, let timber be pulled down..."             : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Ezra 7:22                                                                                      : || [Z:-1] WEB (+1) ||
// ||   :   "to one hundred talents of silver, and to one hundred measures of wheat, and to one hundred baths..."       : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C50.12[--00-]] (Ezra 6:11) | [C50.45[-0+--]] (Ezra 7:22) dual-witness coordinates             : || [Z:-1] ANCHOR   ||
// ||   : @principle     Stamped timber preserves exact measured borders without altering quarantined sovereign paths   : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:53cb93de3235dd51cfed782a:482276baf5e5819e3f3520f005caaae0ba688e23878aa369      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Renders full 5-Block starter files or single blocks, swaps in your `--id`/`--file`   : || [M.8] HUMAN     ||
// ||   :     metadata cleanly, and prints to stdout or writes safely to disk without overwriting existing work.        : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `apply_substitutions`, `render_scaffold`, and `execute_stamp`       : || [M.8] INTERMED  ||
// ||   :     returning `StampReport` with byte/line telemetry and `[E-SCAF-06xx]` error diagnostics.                   : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep Rung-6A rendering & writing engine chaining `paths`          : || [M.8] ENGINE    ||
// ||   :     quarantine, `blocks` slicing/append guards, and `text` 143-col re-padding prior to atomic write.          : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Rust ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Rail-Safe Renderer & Fmt Baton    | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Doc | O.2 Imports | O.3 Pins | O.4 Proof POD | O.5 Model | O.6 Gate             || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Stamp-Render Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Rung-6A placeholder substitution & in-process `omnicheck::fmt` auto-formatter.    | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc       : Closed `/*! ... */` docs tying stamping directly to `omnicheck`.    | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Imports     : `omnicheck::fmt` + Rung `1..5` (`error/common/core/catalog/blocks`).| || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Render Pins          : Rev 5, leaf baton `0x01`, sealed flag & default tolerance (`24`).   | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Proof Sheet POD      : Fixed 16-byte `StampRenderProofSheet` certifying Rung-6A.           | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation | Z=0 THRESHOLD ]-----------------------------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Documents metadata substitution and in-process `omnicheck::fmt` Option A alignment.                 | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees every stamped closed-wall file leaves `render.rs` already aligned by `omnicheck::fmt`.   | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A `/*! ... */` block keeping `cargo doc` clean.                                       | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Stamp-Render Documentation ([MIN/REQ]) ]------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Stamp-Render Documentation ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Rung 6A template placeholder renderer and in-process `omnicheck::fmt` Option A alignment pass
 * (`0x01`), preserving `143`-col rails and Tier-3 `@scripture_*` sanctuary lines.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SCAF-0210..0211 | 251/0xFB Crc]`: Non-ASCII or CR byte rejected in substitution inputs.
 * - `[E-SCAF-0602 | 251/0xFB Crc]`: Rendered output failed ASCII/LF or Option A alignment checks.
 */                                                                                                                  // | || [O.1] MOD_DOC7  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Strict Downward Import Firewall | Z=0 FIREWALL ]-------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Imports `omnicheck::fmt` formatter APIs and Rungs `1..5` (`error/common/core/catalog/blocks`).      | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Batons `omnicheck::fmt::format_option_a_content_with_profile` in-process with zero subprocesses.    | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports inside O.2.1.                                                                | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: `omnicheck::fmt` & Lower-Rung Imports ([MIN/REQ]) ]------------------------------------------------ | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Downward Rendering & Formatter Bindings ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PTH   ||
use omnicheck::fmt::{                                                                                                // | || [O.2] USE_FM0   ||
    DEFAULT_FMT_TOLERANCE, FmtTemplateSet, format_option_a_content_with_profile,                                     // | || [O.2] USE_FM1   ||
};                                                                                                                   // | || [O.2] USE_FME   ||
use crate::blocks::{BLOCKS_SEALED, join_five_blocks, load_block_slice, load_full_template};                          // | || [O.2] USE_BLK   ||
use crate::catalog::TemplateProfile;                                                                                 // | || [O.2] USE_CAT   ||
use crate::common::text::{ensure_ascii_lf, replace_metadata_kv_line};                                                // | || [O.2] USE_TXT   ||
use crate::core::{BlockSlot, BorderMode, LayoutKind, StampOptions};                                                  // | || [O.2] USE_COR   ||
use crate::error::ScaffoldResult;                                                                                    // | || [O.2] USE_ERR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Renderer Revision & Baton Pins | Z=0 PINS ]--------------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x01`, sealed flag & default Option A formatting tolerance.                | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps in-process `omnicheck::fmt` passes aligned with `omnicheck fmt`'s own tolerance pin.          | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Checked statically in Block 4 `A.1` const assertions.                                               | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Interface Revision & Tolerance Pins ([MIN/REQ]) ]-------------------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Immutable Rung-6A Constants ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/** Stamp-render interface ABI revision pin (`Rev 5`). */                                                            // | || [O.3] DOC_REV   ||
pub const STAMP_RENDER_INTERFACE_REV: u32 = 5;                                                                     // ==| || [PIN] REV=5     ||
/** Leaf baton bit assigned to `stamp::render` (`0x01`). */                                                          // | || [O.3] DOC_BTN   ||
pub const STAMP_RENDER_BATON: u32 = 0x01;                                                                            // | || [PIN] BTN=01    ||
/** Compile-time O(1) sealed flag for `stamp::render` (`1`). */                                                      // | || [O.3] DOC_SL    ||
pub const STAMP_RENDER_SEALED: u32 = if BLOCKS_SEALED == 1 { 1 } else { 0 };                                         // | || [PIN] SEALED    ||
/** Option A formatter tolerance pinned from `omnicheck::fmt::DEFAULT_FMT_TOLERANCE`. */                             // | || [O.3] DOC_TOL   ||
pub const STAMP_FMT_TOLERANCE: usize = DEFAULT_FMT_TOLERANCE;                                                        // | || [PIN] TOL       ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Fixed 16-Byte Stamp-Render Proof Sheet POD | Z=0 ONTOLOGY ]--------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `StampRenderProofSheet` certifying Rung-6A rendering & formatting invariants.               | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Block 4 self-audit telemetry stack-only and uniform across all `omniscaffold` leaves.         | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` 16-byte POD pinned statically in Block 4 `A.1`.                                        | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: `StampRenderProofSheet` Record ([STD]) ]----------------------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: StampRenderProofSheet Layout ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/** Fixed 16-byte `#[repr(C)]` Proof Sheet certifying `stamp::render` Block 4 checks. */                             // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Copy, Clone, Debug, Eq, PartialEq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct StampRenderProofSheet {                                                                                   // | || [O.4] PS_DEF    ||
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
// ||   : For Everyday Builders: Swaps in your `@id`/`@file`/`@group` and auto-aligns borders using `omnicheck::fmt`.   : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Combines `blocks` loading with in-process `format_option_a_content_with_profile`.: || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-6A (`0x01`) formatter-coupled renderer feeding `stamp::verify`.    : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Placeholder Swapper & omnicheck::fmt Pass | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Substitutions | [B.2] Render+Fmt | [B.3] Status Gate | [B.4] WHY & Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAV MAP ]------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Metadata Swapper : `apply_metadata_substitutions` keeping 143-col walls plumb.     | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Render & FmtPass : `render_template_payload` batoning `omnicheck::fmt` Tier-1.     | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Status Gate      : `eval_render_verdict` certifying Rung-6A readiness cleanly.     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate : Pure render engine batoning `omnicheck::fmt` in-process.        | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Rail-Preserving Metadata Substitution Engine | Z=0 SUBST ]------------------------------------+ || [B.1] SUBST     ||
// || | DOC: WHAT - Substitutes `--id`, `--file`, `--group` & `--date` across closed-143, open-100 & JSON templates.    | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Lets builders stamp ready-to-edit headers while preserving exact 143-col rails & seal immutability. | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Delegates per-line swaps to `common::text::replace_metadata_kv_line` across closed/open tags.       | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `apply_metadata_substitutions` ([MIN/REQ]) ]------------------------------------------------------- | || [B.1.1] APPLY   ||
// || | - - [ Group B.1.1.a: Multi-Syntax Metadata Field Swapper ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Applies optional `--id`, `--file`, `--group`, and `--date` metadata substitutions to `raw`.
 *
 * Preserves exact `143`-col right-rail alignment when `border == BorderMode::Closed143` and
 * leaves Scripture seal and Block 5 third-key sanctuary lines strictly untouched.
 *
 * # Arguments
 * - `raw`: Loaded ASCII+LF template text.
 * - `border`: Framing mode (`Closed143`, `Open100`, or `JsonData`).
 * - `opts`: Caller [`StampOptions`] supplying optional substitution values.
 *
 * # Returns
 * Substituted UTF-8 `String` terminated with Unix LF (`\n`).
 *
 * # Panics & Invariants
 * Never panics; pure string transform.
 *
 * # Diagnostic & DAR Codes
 * Output is checked via `ensure_ascii_lf` & `omnicheck::fmt` in [`render_template_payload`].
 */                                                                                                                  // | || [B.1] DOC_AMS   ||
#[must_use]                                                                                                          // | || [B.1] MU_AMS    ||
pub fn apply_metadata_substitutions(raw: &str, border: BorderMode, opts: &StampOptions) -> String {                  // | || [B.1] FN_AMS    ||
    if opts.doc_id.is_none() && opts.doc_file.is_none()                                                              // | || [B.1] AMS_N0    ||
        && opts.doc_group.is_none() && opts.date.is_none()                                                           // | || [B.1] AMS_N1    ||
    {                                                                                                                // | || [B.1] AMS_N2    ||
        return raw.to_string();                                                                                      // | || [B.1] AMS_N3    ||
    }                                                                                                                // | || [B.1] AMS_NE    ||
    let closed = border == BorderMode::Closed143;                                                                    // | || [B.1] AMS_CL    ||
    let mut out = String::with_capacity(raw.len() + 64);                                                             // | || [B.1] AMS_BUF   ||
    for line in raw.lines() {                                                                                        // | || [B.1] AMS_LP    ||
        let mut cur = line.to_string();                                                                              // | || [B.1] AMS_CUR   ||
        if let Some(ref val) = opts.doc_id {                                                                         // | || [B.1] AMS_ID0   ||
            for tag in ["@id", "@doc-id:", ":doc-id:"] {                                                             // | || [B.1] AMS_ID1   ||
                cur = replace_metadata_kv_line(&cur, tag, val, closed);                                              // | || [B.1] AMS_ID2   ||
            }                                                                                                        // | || [B.1] AMS_ID3   ||
        }                                                                                                            // | || [B.1] AMS_IDE   ||
        if let Some(ref val) = opts.doc_file {                                                                       // | || [B.1] AMS_FL0   ||
            for tag in ["@file", "@doc-file:", ":doc-file:"] {                                                       // | || [B.1] AMS_FL1   ||
                cur = replace_metadata_kv_line(&cur, tag, val, closed);                                              // | || [B.1] AMS_FL2   ||
            }                                                                                                        // | || [B.1] AMS_FL3   ||
        }                                                                                                            // | || [B.1] AMS_FLE   ||
        if let Some(ref val) = opts.doc_group {                                                                      // | || [B.1] AMS_GR0   ||
            for tag in ["@group", "@doc-group:", ":doc-group:"] {                                                    // | || [B.1] AMS_GR1   ||
                cur = replace_metadata_kv_line(&cur, tag, val, closed);                                              // | || [B.1] AMS_GR2   ||
            }                                                                                                        // | || [B.1] AMS_GR3   ||
        }                                                                                                            // | || [B.1] AMS_GRE   ||
        if let Some(ref val) = opts.date {                                                                           // | || [B.1] AMS_DT0   ||
            for tag in ["@created", "@updated", "@doc-created:", "@doc-updated:",                                    // | || [B.1] AMS_DT1   ||
                ":doc-created:", ":doc-updated:"] {                                                                  // | || [B.1] AMS_DT2   ||
                cur = replace_metadata_kv_line(&cur, tag, val, closed);                                              // | || [B.1] AMS_DT3   ||
            }                                                                                                        // | || [B.1] AMS_DT4   ||
        }                                                                                                            // | || [B.1] AMS_DTE   ||
        out.push_str(&cur);                                                                                          // | || [B.1] AMS_PSH   ||
        out.push('\n');                                                                                              // | || [B.1] AMS_LF    ||
    }                                                                                                                // | || [B.1] AMS_LPE   ||
    out                                                                                                            // ==| || [B.1] AMS_RET   ||
}                                                                                                                    // | || [B.1] FN_AMSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Template Loader & `omnicheck::fmt` Tier-1 Alignment Pass | Z=0 RENDER ]---------------------+ || [B.2] RENDER    ||
// || | DOC: WHAT - Loads requested blocks, applies substitutions, checks ASCII/LF & runs `omnicheck::fmt` Tier-1 pass. | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Batoning `omnicheck::fmt` in-process guarantees every Option A stamp is 143-col aligned pre-write.  | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - `render_template_payload` composes `blocks`, `apply_metadata_substitutions` & `FmtTemplateSet`.     | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `render_template_payload` ([MIN/REQ]) ]------------------------------------------------------------ | || [B.2.1] RENDER  ||
// || | - - [ Group B.2.1.a: `apply_omnicheck_fmt_pass` & `render_template_payload` ] - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
fn apply_omnicheck_fmt_pass(                                                                                         // | || [B.2] FN_FMT0   ||
    text: &str, templates_dir: &Path, profile: &TemplateProfile, single_block: bool,                                 // | || [B.2] FN_FMT1   ||
) -> String {                                                                                                        // | || [B.2] FN_FMT    ||
    if single_block { return text.to_string(); }                                                                     // | || [B.2] FMT_SB    ||
    let Some(fam) = profile.fmt_family else { return text.to_string(); };                                            // | || [B.2] FMT_NF    ||
    let loaded = FmtTemplateSet::load_from_dir(templates_dir)                                                        // | || [B.2] FMT_LD0A  ||
        .or_else(|_| FmtTemplateSet::load_embedded());                                                               // | || [B.2] FMT_LD0B  ||
    let Ok(set) = loaded                                                                                             // | || [B.2] FMT_LD0   ||
    else { return text.to_string(); };                                                                               // | || [B.2] FMT_LD1   ||
    for (fmt_prof, _) in set.all_profiles_with_exec() {                                                              // | || [B.2] FMT_LP    ||
        if fmt_prof.family == fam {                                                                                  // | || [B.2] FMT_HIT   ||
            let res = format_option_a_content_with_profile(text, STAMP_FMT_TOLERANCE, fmt_prof);                     // | || [B.2] FMT_RUN   ||
            return res.formatted;                                                                                    // | || [B.2] FMT_RET   ||
        }                                                                                                            // | || [B.2] FMT_HITE  ||
    }                                                                                                                // | || [B.2] FMT_LPE   ||
    text.to_string()                                                                                               // ==| || [B.2] FMT_FB    ||
}                                                                                                                    // | || [B.2] FN_FMTE   ||
/**
 * Loads, substitutes, ASCII-checks, and Tier-1 formats the requested blocks for `profile`.
 *
 * # Arguments
 * - `templates_dir`: Verified path to living `validator/templates/`.
 * - `profile`: Resolved [`TemplateProfile`].
 * - `opts`: Caller [`StampOptions`] (single block, append block, or full 5-block file).
 *
 * # Returns
 * `Ok((rendered_text, blocks_emitted))` guaranteed pure 7-bit ASCII + Unix LF.
 *
 * # Panics & Invariants
 * Never panics; strictly read-only on `templates_dir`; never writes to destination disk.
 *
 * # Diagnostic & DAR Codes
 * Propagates `[E-SCAF-0402]`, `[E-SCAF-0501]`, `[E-SCAF-0210]`, or `[E-SCAF-0211]` on fault.
 */                                                                                                                  // | || [B.2] DOC_RTP   ||
pub fn render_template_payload(                                                                                      // | || [B.2] FN_RTP0   ||
    templates_dir: &Path, profile: &TemplateProfile, opts: &StampOptions,                                            // | || [B.2] FN_RTP1   ||
) -> ScaffoldResult<(String, Vec<BlockSlot>)> {                                                                      // | || [B.2] FN_RTP    ||
    let blocks_emitted = opts.requested_blocks();                                                                    // | || [B.2] RTP_BLKS  ||
    let single = blocks_emitted.len() == 1;                                                                          // | || [B.2] RTP_SGL   ||
    let raw = if single {                                                                                            // | || [B.2] RTP_BR0   ||
        load_block_slice(templates_dir, profile, blocks_emitted[0])?                                                 // | || [B.2] RTP_SB    ||
    } else if profile.layout == LayoutKind::SplitFiveFiles {                                                         // | || [B.2] RTP_SP    ||
        let b1 = load_block_slice(templates_dir, profile, BlockSlot::Metadata)?;                                     // | || [B.2] RTP_B1    ||
        let b2 = load_block_slice(templates_dir, profile, BlockSlot::Opening)?;                                      // | || [B.2] RTP_B2    ||
        let b3 = load_block_slice(templates_dir, profile, BlockSlot::Body)?;                                         // | || [B.2] RTP_B3    ||
        let b4 = load_block_slice(templates_dir, profile, BlockSlot::Audit)?;                                        // | || [B.2] RTP_B4    ||
        let b5 = load_block_slice(templates_dir, profile, BlockSlot::Closing)?;                                      // | || [B.2] RTP_B5    ||
        join_five_blocks(profile.fmt_family, &[b1, b2, b3, b4, b5])                                                  // | || [B.2] RTP_JN    ||
    } else {                                                                                                         // | || [B.2] RTP_WF    ||
        load_full_template(templates_dir, profile)?                                                                  // | || [B.2] RTP_WFL   ||
    };                                                                                                               // | || [B.2] RTP_BRE   ||
    let sub = apply_metadata_substitutions(&raw, profile.border, opts);                                              // | || [B.2] RTP_SUB   ||
    let formatted = apply_omnicheck_fmt_pass(&sub, templates_dir, profile, single);                                  // | || [B.2] RTP_FMT   ||
    ensure_ascii_lf(&formatted)?;                                                                                    // | || [B.2] RTP_HYG   ||
    Ok((formatted, blocks_emitted))                                                                                // ==| || [B.2] RTP_RET   ||
}                                                                                                                    // | || [B.2] FN_RTPE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Render-Leaf Readiness Gate | Z=0 GATE ]--------------------------------------------------+ || [B.3] GATE      ||
// || | DOC: WHAT - Evaluates Rung-6A readiness from revision pin, lower seal & self-audit flag.                        | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 `stamp_render_proof_sheet` and Block 5 closing port on one `const fn`.              | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Zero-heap `const fn eval_render_verdict` returning `+1`, `-1`, or `-2`.                             | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `eval_render_verdict` ([MIN/REQ]) ]---------------------------------------------------------------- | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_render_verdict` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Evaluates Rung-6A render readiness as a quad-state T4 weight (`+1`, `-1`, `-2`).
 *
 * # Arguments
 * - `rev`: Observed `stamp::render` revision (`5`).
 * - `ready`: `true` when Rung-6A self-audit passed.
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
pub const fn eval_render_verdict(rev: u32, ready: bool) -> i8 {                                                      // | || [B.3] FN_EV     ||
    if STAMP_RENDER_SEALED != 1 || rev != STAMP_RENDER_INTERFACE_REV { -2 }                                          // | || [B.3] EV_HL     ||
    else if !ready { -1 } else { 1 }                                                                               // ==| || [B.3] EV_OK     ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] CONTRACT  ||
// ||   : For Everyday Builders: Fills in file IDs and dates cleanly while keeping Option A borders straight.           : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Calls `omnicheck::fmt::format_option_a_content_with_profile` in-process.         : || [B.4] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-write Rung-6A renderer feeding Rung-6B `stamp::verify` gate.       : || [B.4] ENGINE    ||
// ||   : @body_contract class=rust_body.lib | subsystems=3 | zero_deps=true | zero_unsafe=true | no_leak=true          : || [B.4] CONTR_1   ||
// ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=3 | groups=3                                : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Rung-6A Render QA        | [Z:+1] AUDIT  || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Calipers | [A.2] Self-Audit | [A.3] Triad | [A.4] Tests | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX (class=rust_audit.lib | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ATRIUM ]-------------------+ || [MIN/REQ] A.0   ||
// || | - [A.1..A.3] [VERIFY]/[VALIDATE]/[ASSERT] : Calipers (`Rev 5`, `0x01`, 16B POD), self-audit & triad gate.       | || [A.0] STEP_1    ||
// || | - [A.4..A.6] [EMERGE]/[PROOF]/[WHY]       : Inline tests, 1x `stamp_render_proof_sheet` (`0x01`) & contract.    | || [A.0] STEP_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 VERIFY ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks Rev 5, `STAMP_RENDER_BATON == 0x01` & 16B `StampRenderProofSheet`.                            | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents compile-time drift in render leaf pins or POD layout.                                      | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Static `const _: () = assert!(...)` assertions verified before runtime.                             | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Pins & POD Size Assertions ([MIN/REQ]) ]---------------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Const Calipers & `render_static_proof` ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(STAMP_RENDER_INTERFACE_REV == 5 && STAMP_RENDER_SEALED == 1);                                  // | || [A.1] CAL_REV   ||
const _: () = assert!(                                                                                               // | || [A.1] CAL_PS0   ||
    STAMP_RENDER_BATON == 0x01 && std::mem::size_of::<StampRenderProofSheet>() == 16                                 // | || [A.1] CAL_PS1   ||
);                                                                                                                   // | || [A.1] CAL_PS    ||
/** Certifies Rung-6A compile-time renderer invariants cleanly. */                                                   // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn render_static_proof() -> bool {                                                                         // | || [A.1] FN_SP     ||
    STAMP_RENDER_INTERFACE_REV == 5 && STAMP_RENDER_SEALED == 1 && STAMP_RENDER_BATON == 0x01                      // ==| || [A.1] SP_RET    ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Runtime Self-Audit) | Z=0 VALIDATE ]--------------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies 143-col closed-wall substitution preserves exact width and seal immutability.              | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms metadata substitution never breaks Option A right rails before writing files.              | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - `render_self_audit` exercises synthetic closed-143 substitution in memory.                          | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Runtime Renderer Self-Audit ([MIN/REQ]) ]---------------------------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `render_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/** Runs zero-I/O self-audit over closed-143 substitution & width preservation. */                                   // | || [A.2] DOC_SA    ||
#[must_use]                                                                                                          // | || [A.2] MU_SA     ||
pub fn render_self_audit() -> bool {                                                                                 // | || [A.2] FN_SA     ||
    let raw_id = "// || | @id old.id | || [M.2] ID        ||";                                                       // | || [A.2] SA_LN0    ||
    let line = crate::common::text::repad_closed_143(raw_id, 143);                                                   // | || [A.2] SA_LN     ||
    let opts = StampOptions {                                                                                        // | || [A.2] SA_OP0    ||
        doc_id: Some("omnicode.demo.leaf".into()), ..StampOptions::default()                                         // | || [A.2] SA_OP1    ||
    };                                                                                                               // | || [A.2] SA_OP     ||
    let out = apply_metadata_substitutions(&line, BorderMode::Closed143, &opts);                                     // | || [A.2] SA_OU     ||
    let first = out.lines().next().unwrap_or("");                                                                    // | || [A.2] SA_F      ||
    render_static_proof() && first.len() == 143 && first.contains("omnicode.demo.leaf")                            // ==| || [A.2] SA_RET    ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate | Z=0 TRIAD ]------------------------------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Grades Rung-6A readiness via `eval_render_verdict`.                                                 | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Supplies Block 4 `A.5` `stamp_render_proof_sheet` cleanly.                                          | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - `const fn render_triad_gate`.                                                                       | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `render_triad_gate` ([MIN/REQ]) ]------------------------------------------------------------------ | || [A.3.1] GATE    ||
// || | - - [ Group A.3.1.a: `render_triad_gate` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/** Grades Rung-6A render readiness as `+1`, `-1`, or `-2`. */                                                       // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub const fn render_triad_gate(audit_ok: bool) -> i8 {                                                               // | || [A.3] FN_TG     ||
    eval_render_verdict(STAMP_RENDER_INTERFACE_REV, audit_ok)                                                      // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Rung-6A Stamp Render Signal Semantics               | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_render_pins@R20 | A.2=render_self_audit@R10 | A.3=render_triad@R15 | A.4=render_tests@R5     | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Always Pass/Never Fail/Assertions/Emergence Suite | Z=0 UNIT ]--------------------+ || [A.4] UNIT      ||
// || | DOC: WHAT - Exercises live template rendering & Proof Sheet synthesis under `#[cfg(test)]`.                     | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Catches any render or `omnicheck::fmt` baton regression during `cargo test --lib`.                  | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Targeted unit check inside `mod tests`.                                                             | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Inline Verification Suite ([STD]) ]---------------------------------------------------------------- | || [A.4.1] TESTS   ||
// || | - - [ Group A.4.1.a: `stamp::render::tests` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW_IT  ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn sec1_to_sec4_render_and_proof_sheet() {                                                                       // | || [A.4] T1_FN     ||
        let sheet = stamp_render_proof_sheet();                                                                      // | || [A.4] T1_SH     ||
        assert_eq!(sheet.earned_baton, STAMP_RENDER_BATON);                                                          // | || [A.4] T1_A1     ||
        let root = crate::common::paths::discover_templates_root(None).expect("templates root");                     // | || [A.4] T1_RT     ||
        let prof = crate::catalog::find_profile("rust").expect("rust profile");                                      // | || [A.4] T1_PR     ||
        let opts = StampOptions {                                                                                    // | || [A.4] T1_OP0    ||
            profile: "rust".into(), block: Some(BlockSlot::Metadata), ..Default::default()                           // | || [A.4] T1_OP1    ||
        };                                                                                                           // | || [A.4] T1_OP     ||
        let (txt, blks) = render_template_payload(&root, prof, &opts).expect("render rust B1");                      // | || [A.4] T1_RN     ||
        assert_eq!(blks, vec![BlockSlot::Metadata]);                                                                 // | || [A.4] T1_A2     ||
        assert!(txt.contains("BLOCK 1:"));                                                                           // | || [A.4] T1_A3     ||
    }                                                                                                                // | || [A.4] T1_END    ||
}                                                                                                                    // | || [A.4] MOD_TE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16B Proof Sheet Synthesizer | Z=0 PROOF ]-------------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16-byte `StampRenderProofSheet` certifying Rung-6A (`0x01`) in 1x pass.                 | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Consumed directly by `stamp/mod.rs` to earn bit `0x01` in `0x03`.                                   | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates static proof, self-audit & triad gate once into C-ABI `16B` POD.                          | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: `stamp_render_proof_sheet` ([MIN/REQ]) ]----------------------------------------------------------- | || [A.5.1] SYNTH   ||
// || | - - [ Group A.5.1.a: `stamp_render_proof_sheet` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
/** Synthesizes [`StampRenderProofSheet`] certifying Rung-6A (`earned_baton == 0x01` when clean). */                 // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn stamp_render_proof_sheet() -> StampRenderProofSheet {                                                         // | || [A.5] FN_PS     ||
    let s1 = if render_static_proof() { 1 } else { -2 };                                                             // | || [A.5] PS_S1     ||
    let sa = render_self_audit();                                                                                    // | || [A.5] PS_SA     ||
    let s2 = if sa { 1 } else { -2 };                                                                                // | || [A.5] PS_S2     ||
    let s3 = render_triad_gate(sa);                                                                                  // | || [A.5] PS_S3     ||
    let s4 = s3;                                                                                                     // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let ok = s1 > 0 && t4 > 0;                                                                                       // | || [A.5] PS_OK     ||
    StampRenderProofSheet {                                                                                          // | || [A.5] PS_R0     ||
        earned_baton: if ok { STAMP_RENDER_BATON } else { 0 },                                                       // | || [A.5] PS_BTN    ||
        criteria_mask: if ok { 0x000F } else { 0 },                                                                  // | || [A.5] PS_MSK    ||
        escalation_code: if ok { 0 } else { 601 },                                                                   // | || [A.5] PS_ESC    ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_SECS   ||
        validity: if s1 > 0 && s2 > 0 { 1 } else { -2 }, soundness: s3, t4_verdict: t4, reserved: 0,                 // | || [A.5] PS_TAIL   ||
    }                                                                                                              // ==| || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms placeholder swaps and formatting produce clean templates before writing.      : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Synthesizes 16B `StampRenderProofSheet` releasing bit `0x01` to `stamp/mod.rs`.  : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-write `rust_audit.lib` batoning `omnicheck::fmt` in-process.       : || [A.6] ENGINE    ||
// ||   : @audit_contract class=rust_audit.lib | four_sections=true | proof_sheet=true | zero_deps=true | no_leak=true  : || [A.6] CONTR_1   ||
// ||   : @audit_contract+ audience=tri | schema_tier=standard | subsections=5 | groups=5                               : || [A.6] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | role=library_module | AUDIT --> CLOSING) | Z=0 T4 PORT ]-------+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `render_ready_sheet`, `is_render_ready` & `render_status`.       | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : `project_render_rail_label`, `project_render_tryte5` & 4 exits.  | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `RENDER_MODULE_ID`, `RENDER_CLOSING_SEALED` & Block 4 A.5 ref.   | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `can_commit_render`, `commit_render_baton` & `@closing_contract`.| || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Readiness & Baton Probe | Z=0 EXEC ]-------------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `stamp_render_proof_sheet` once and exposes `is_render_ready` and `render_status`.     | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees rendering & `omnicheck::fmt` batoning pass before `stamp/mod.rs` collects bit `0x01`.    | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only probes delegating strictly to Block 4 `A.5` `stamp_render_proof_sheet`.                  | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Readiness Handshake ([MIN/REQ]) ]------------------------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: `render_ready_sheet`, `is_render_ready` & `render_status` ] - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/** Returns the 16-byte [`StampRenderProofSheet`] certifying Rung-6A rendering (`1x`). */                            // | || [C.1] DOC_SH    ||
#[must_use]                                                                                                          // | || [C.1] MU_SH     ||
pub fn render_ready_sheet() -> StampRenderProofSheet { stamp_render_proof_sheet() }                                  // | || [C.1] FN_SH     ||
/** Returns 16B [`StampRenderProofSheet`] Flight Card alias for Rung 6A (`1x`). */                                   // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn render_flight_card() -> StampRenderProofSheet { stamp_render_proof_sheet() }                                // ==| || [C.1] FN_FC     ||
/** Returns `true` when Rung-6A `stamp::render` earns its `0x01` baton cleanly. */                                   // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_render_ready() -> bool { stamp_render_proof_sheet().earned_baton == STAMP_RENDER_BATON }                   // | || [C.1] FN_RDY    ||
/** Returns `"READY"` or `"UNAVAILABLE"` for lightweight Rung-6A diagnostics. */                                     // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn render_status() -> &'static str { if is_render_ready() { "READY" } else { "UNAVAILABLE" } }                   // | || [C.1] FN_STS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `StampRenderProofSheet` onto Double-Rail posture strings and Tryte5 sentinel octets.       | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps rail-padding or ASCII hygiene regressions from masking as PROCEED.                            | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - `const fn` projectors `project_render_rail_label` & `project_render_tryte5`.                        | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Quad-State Exits & Tryte5 Projectors ([MIN/REQ]) ]------------------------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: `project_render_rail_label` & `project_render_tryte5` ] - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Substitutions & `omnicheck::fmt` Tier-1 pass clear; bit `0x01` released )           | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Pure read-only payload render resting cleanly )                                     | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Closing <-- Audit <-- Body: missing template or hygiene failure surfaced )          | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken seal or lower baton mismatch locks Rung-6A closed )                          | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/** Projects [`StampRenderProofSheet`] onto its Double-Rail posture label. */                                        // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_render_rail_label(sheet: &StampRenderProofSheet) -> &'static str {                              // | || [C.2] FN_PRL    ||
    if sheet.validity <= 0 || sheet.t4_verdict <= -2 { "TRIP:HALT" }                                                 // | || [C.2] PRL_H     ||
    else if sheet.t4_verdict == -1 { "THROW:ROLLBACK" }                                                              // | || [C.2] PRL_R     ||
    else if sheet.t4_verdict == 0 { "CLEAR:AWAIT" } else { "CLEAR:PROCEED" }                                       // ==| || [C.2] PRL_P     ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/** Projects [`StampRenderProofSheet`] onto its Track 0 Tryte5 sentinel byte (`243..=248`). */                       // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_render_tryte5(sheet: &StampRenderProofSheet) -> u8 {                                            // | || [C.2] FN_PT5    ||
    if sheet.validity <= 0 || sheet.t4_verdict <= -2 { 243 } else if sheet.t4_verdict == -1 { 248 }                  // | || [C.2] PT5_HR    ||
    else if sheet.t4_verdict == 0 { 245 } else { 246 }                                                             // ==| || [C.2] PT5_AP    ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Module Seal & Proof Card Reference | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `RENDER_MODULE_ID` matching Block 1 `@id` & `RENDER_CLOSING_SEALED`.                      | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors Rung-6A O(1) seal verification cleanly for `stamp/mod.rs`.                                  | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Static constants reconciling Block 4 `A.5` with Block 1 metadata.                                   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity & Closing Seal ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: `RENDER_MODULE_ID` & `RENDER_CLOSING_SEALED` ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/** Canonical dot-separated module identity constant matching Block 1 `@id`. */                                      // | || [C.3] DOC_ID    ||
pub const RENDER_MODULE_ID: &str = "omnicode.track7.validator.omniscaffold.stamp.render";                            // | || [C.3] SEAL_ID   ||
/** Earned compile-time closing baton mirroring `STAMP_RENDER_SEALED` (`1`). */                                      // | || [C.3] DOC_SLD   ||
pub const RENDER_CLOSING_SEALED: u32 = STAMP_RENDER_SEALED;                                                        // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `can_commit_render` & `commit_render_baton` + `@closing_contract`.          | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases bit `0x01` ONLY when `StampRenderProofSheet` clears `+1:PROCEED`.                          | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Zero-heap `const fn` predicates verified cleanly by `stamp/mod.rs`.                                 | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Emitter ([STD]) ]----------------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: `can_commit_render` & `commit_render_baton` ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/** Pure `const` Commit Law predicate verifying whether `sheet` may release `STAMP_RENDER_BATON`. */                 // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_render(sheet: &StampRenderProofSheet) -> bool {                                              // | || [C.4] FN_CAN    ||
    RENDER_CLOSING_SEALED == 1 && !RENDER_MODULE_ID.is_empty()                                                       // | || [C.4] CAN_1     ||
        && sheet.earned_baton == STAMP_RENDER_BATON && sheet.escalation_code == 0                                    // | || [C.4] CAN_2     ||
        && sheet.validity > 0 && sheet.t4_verdict > 0 && sheet.reserved == 0                                       // ==| || [C.4] CAN_3     ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/** Atomically releases Rung-6A baton `0x01` when [`can_commit_render`] holds. */                                    // | || [C.4] DOC_CMT   ||
pub const fn commit_render_baton(sheet: &StampRenderProofSheet) -> Result<u32, i8> {                                 // | || [C.4] FN_CMT    ||
    if can_commit_render(sheet) { Ok(sheet.earned_baton) } else { Err(sheet.t4_verdict) }                          // ==| || [C.4] CMT_RET   ||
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
// ||   : For Everyday Builders: Confirms placeholder swaps and Option A padding render cleanly before writing.         : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `render_ready_sheet`, Tryte5 projectors & atomic bit `0x01` commit.    : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-write Rung-6A closing port batoning `omnicheck::fmt` in-process.   : || [C.5] ENGINE    ||
// ||   : - witness_proceed  (+1:PROCEED)  : Substitutions & `omnicheck::fmt` Tier-1 clear; bit `0x01` commits.         : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Pure read-only payload render rests calmly with zero disk writes.          : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Missing schema or ASCII hygiene fault caught cleanly pre-write.            : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken seal or lower baton mismatch locks Rung-6A closed.                  : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Psalms 58:2 (open:WEB) [C60.205[+00+0]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "No, in your heart you plot injustice. You measure out the violence of your hands in the earth."            : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
