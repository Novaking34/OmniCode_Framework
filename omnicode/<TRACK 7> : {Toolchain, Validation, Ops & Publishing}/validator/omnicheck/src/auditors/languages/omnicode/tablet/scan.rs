// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7C .tablet Auditor Scan Leaf       | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, std-only zero_deps chassis, seams & laws. | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Identity Ontology ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omnicheck/src/auditors/languages/omnicode/tablet/scan.rs                               | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.languages.omnicode.tablet.scan                      | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.omnicode.tablet                                    | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7C (`0x0008`) - Native `.tablet` Byte-Indexed Pillar, Wall & Stele Scanner (`0x02`) | || [M.2] LAYER     ||
// || | @archetype     rust_lib | rust_auditor | std_only | zero_deps | zero_unsafe | tier_1_working                    | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_module ] | Option A 143+1 LF = 144 B | Rust 2024                           | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-27                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-27                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Rust Seams ([MIN/REQ]) ]------------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck` Wing 7C Native `.tablet` Capsule)             | || [M.4] SYSTEM    ||
// || | @role          Byte-Scan `.tablet` Vaults for Wall Widths, Central Pillar Continuity, Inner Rooms & W^X Safety  | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7C `.tablet` Scan Leaf)                      | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) direct 7-bit ASCII byte-indexed scanner over classic 100-col & Option A 143-col `.tablet`   | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x02 (scan) | IDEAL=O(N) Byte Collider | MAX=Track 0 43-Pair Stele Suite    | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: tablet/mod.rs | below: tablet/types.rs + Rungs 1..6 (`0x007F`) | out: tablet/verify.rs   | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Checks exact vault widths, central pillar column, inner walls `[3, 75]`, and blank-line bans. | || [M.6] INVAR 2   ||
// || |                3. Detects Option A `143`-col Stele vs classic `100`-col Vault, W^X `#!`, and sibling TOML pair. | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Ezekiel 13:14                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "So will I break down the wall that ye have daubed with untempered morter, and bring it down to the ground, : || [Z:-1] KJV_TXT  ||
// ||   :    so that the foundation thereof shall be discovered..."                                                     : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web 2 Samuel 11:21                                                                                 : || [Z:-1] WEB (+1) ||
// ||   :   "who struck Abimelech the son of Jerubbesheth? Didn't a woman cast an upper millstone on him from the wall, : || [Z:-1] WEB_TXT  ||
// ||   :    so that he died at Thebez? Why did you go so near the wall?..."                                            : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C85.67[-+000]] (Ezekiel 13:14) | [C34.18[--+--]] (2 Samuel 11:21) dual-witness coordinates    : || [Z:-1] ANCHOR   ||
// ||   : @principle     Byte-indexed `.tablet` wall scanning exposes every misaligned column or untempered pillar gap  : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:6ba912e9a76c175c032d70a5:7969f1dfb31c6fb9a05a51d26c135af8910c8be25632f14b      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Scans engraved `.tablet` data walls byte by byte so even a single shifted space,     : || [M.8] HUMAN     ||
// ||   :     stray blank line, or broken central pillar is pinpointed cleanly.                                         : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `scan_tablet_content()` populating `TabletScanOutcome` with vault   : || [M.8] INTERMED  ||
// ||   :     width mismatches, pillar continuity breaks, Block 1..5 monotonic hits, W^X checks & stele markers.        : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Wing-7C `.tablet` scan leaf (`0x02`) strictly downward over           : || [M.8] ENGINE    ||
// ||   :     `tablet::types` (`0x01`) and Rungs `1..6` (`0x007F`), feeding pure observations into `tablet::verify`.    : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, `.tablet` collider scanner contract, and ALGO-02 V2 witness locked; yielding Hemisphere X.          : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Native .tablet Collider Scanner   | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Mod Doc | [O.2] Imports | [O.3] Pins | [O.4] Proof PODs | [O.5..6] Posture    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index (class=rust_opening.lib | O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------------+ || [MIN/REQ] O.0   ||
// || | - [O.1] Module Doc  : Inner `/*! ... */` documentation for Wing-7C `omnicode::tablet::scan`.                    | || [O.0] ITEM_1    ||
// || | - [O.2] Imports     : Downward `tablet::types`, `core` vault geometry & `rules::RuleSet`.                       | || [O.0] ITEM_2    ||
// || | - [O.3] Pins        : Rev 5, leaf `0x02`, and `TABLET_SCAN_MODULE_ID`.                                          | || [O.0] ITEM_3    ||
// || | - [O.4] Proof PODs  : Fixed 12-byte `TabletScanFlightCard` & 16-byte `TabletScanProofSheet` PODs.               | || [O.0] ITEM_4    ||
// || | - [O.5..6] Posture  : Tri-Audience mental model and `@intake_posture` gate into Block 3.                        | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module-Level Rustdoc Header | Z=0 DOCS ]---------------------------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Documents Wing-7C `omnicode::tablet::scan` byte-indexed collider & identity extractor.              | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Separates read-only geometric & identity scanning cleanly from `CheckReport` policy emission.       | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Inner `/*! ... */` module rustdoc verified cleanly under `cargo doc -D warnings`.                   | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Inner Module Documentation ([MIN/REQ]) ]----------------------------------------------------------- | || [O.1.1] DOC     ||
// || | - - [ Group O.1.1.a: `omnicode::tablet::scan` Module Rustdoc ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Byte-indexed stone-vault wall collider, Inner Room box tracker, and data-pair identity
 * extractor for `.tablet` files (`auditors::languages::omnicode::tablet::scan`).
 *
 * # Purpose
 * Provides pure read-only helpers (`parse_outer_block_num`, `parse_inner_room_coords`,
 * `extract_tablet_data_identity`, `scan_tablet_content`) across classic 100-col, legacy 140-col,
 * and Option A 143-col `.tablet` vaults without mutating any report state.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0401 | Tryte5 249/0xF9 TrapBounds]`: Outer wall, width, and central pillar faults.
 * - `[E-OMNI-0403 | Tryte5 244/0xF4 Rollback]`: Unclosed rooms, misordered rooms & `#!` shebang.
 * - `[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`: Scanner self-audit or Proof Sheet fault.
 */                                                                                                                  // | || [O.1] MOD_DOCE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Approved Downward Crate Imports | Z=0 IMPORTS ]--------------------------------------------------------+ || [O.2] IMPORTS   ||
// || | DOC: WHAT - Imports `tablet::types`, `core` vault geometry helpers & `rules::RuleSet`.                          | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Maintains strict downward DAG (`types` `0x01` -> `scan` `0x02`) with zero upward coupling.          | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports only (`zero_deps`, zero glob imports).                                       | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Approved Downward Scanner Imports ([MIN/REQ]) ]---------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Downward `tablet::types`, `core` & `rules` Imports ] - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use super::types::{                                                                                                  // | || [O.2] USE_TY0   ||
    TABLET_TYPES_SEALED, TabletGeometryClass, TabletLeafStatus, TabletScanOutcome,                                   // | || [O.2] USE_TY1   ||
    classify_tablet_geometry,                                                                                        // | || [O.2] USE_TY2   ||
};                                                                                                                   // | || [O.2] USE_TYE   ||
use crate::core::{                                                                                                   // | || [O.2] USE_CR0   ||
    DataPairIdentity, SOVEREIGN_VAULT_COLS, is_supported_vault_width, vault_pillar_idx_for_width,                    // | || [O.2] USE_CR1   ||
    vault_room_right_idx_for_width,                                                                                  // | || [O.2] USE_CR2   ||
};                                                                                                                   // | || [O.2] USE_CRE   ||
use crate::rules::RuleSet;                                                                                           // | || [O.2] USE_RL    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Leaf Baton & Module Identity Pins | Z=0 CONSTANTS ]--------------------------------+ || [O.3] PINS      ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x02`, and `TABLET_SCAN_MODULE_ID`.                                        | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors downward `TABLET_TYPES_SEALED` and `0x02` baton bit in Block 4 `A.1`.                       | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Static `pub const` pins checked at compile time prior to runtime scans.                             | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Baton & Module Identity Pins ([MIN/REQ]) ]----------------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Immutable `tablet::scan` Constants ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/**
 * Interface revision pin locked by Wing-7C `tablet::scan` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed to `5u32`; verified at compile time in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`: Revision drift halts scanner commit.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const TABLET_SCAN_INTERFACE_REV: u32 = 5;                                                                      // ==| || [PIN] REV=5     ||
/**
 * Intra-capsule leaf baton bit owned by `tablet::scan` (`0x02`).
 *
 * # Value & Invariants
 * Disjoint bit `0x02` OR-ed with `types` (`0x01`) and `verify` (`0x04`) into `0x07`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`: Unset bit blocks `tablet/mod.rs` rollup.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const TABLET_SCAN_BATON_BIT: u32 = 0x02;                                                                       // ==| || [PIN] BIT=0x02  ||
/**
 * Canonical dot-separated module identifier for `tablet::scan` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Fixed ASCII string:
 * `"omnicode.track7.validator.omnicheck.auditors.languages.omnicode.tablet.scan"`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`: Verified non-empty in Block 4 `A.1`.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const TABLET_SCAN_MODULE_ID: &str =                                                                              // | || [O.3] MID_0     ||
    "omnicode.track7.validator.omnicheck.auditors.languages.omnicode.tablet.scan";                                 // ==| || [PIN] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: C-ABI Flight Card & Proof Sheet PODs | Z=0 ONTOLOGY ]--------------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Declares exact 12-byte `TabletScanFlightCard` & 16-byte `TabletScanProofSheet` PODs.                | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Carries zero-heap O(1) scanner readiness upward to `tablet/mod.rs`.                                 | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` zero-padding layouts locked statically in Block 4 `A.1`.                               | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: `TabletScanFlightCard` & `TabletScanProofSheet` ([STD]) ]------------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: 12B Flight Card & 16B Proof Sheet PODs ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `tablet::scan`.
 *
 * # Fields
 * - `baton_bit`: Disjoint leaf baton (`TABLET_SCAN_BATON_BIT == 0x02`).
 * - `interface_rev`: Locked Rev-5 ABI pin (`5`).
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `lower_types_sealed` / `reserved`: Downward `TABLET_TYPES_SEALED` (`1`) & zero tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`: Refuses `0x02` commit on ABI or audit drift.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct TabletScanFlightCard {                                                                                    // | || [O.4] FC_DEF    ||
    /**
     * Disjoint leaf baton bit (`TABLET_SCAN_BATON_BIT == 0x02`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub baton_bit: u32,                                                                                              // | || [POD] BATON     ||
    /**
     * Locked Rev-5 interface revision pin (`5`).
     */                                                                                                              // | || [O.4] FC_F2     ||
    pub interface_rev: u32,                                                                                          // | || [POD] REV       ||
    /**
     * Macro CPI- rail clarity (`+1` clear, `-2` trip).
     */                                                                                                              // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /**
     * Micro -SI execution verdict (`+1`, `0`, `-1`, `-2`).
     */                                                                                                              // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /**
     * Downward `TABLET_TYPES_SEALED` witness (`1` when sealed).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub lower_types_sealed: u8,                                                                                      // | || [POD] LOWER     ||
    /**
     * Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized in `tablet::scan`.
 *
 * # Fields
 * - `earned_baton`: Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
 * - `criteria_mask`: 4-bit section pass mask (`0x000F` full pass).
 * - `escalation_code`: Zero when clean, else `404` (`DIAG_OMNI_TABLET_SELF_AUDIT_HALT`).
 * - `sec1_verify..sec4_emerge`: Section 1..4 verdicts (`+1/0/-1/-2`).
 * - `validity` / `soundness` / `t4_verdict` / `reserved`: Formal proof summary and zero pad.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `16` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`: Non-zero `escalation_code = 404`.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct TabletScanProofSheet {                                                                                    // | || [O.4] PS_DEF    ||
    /**
     * Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Section 1..Section 4 (`0x000F` full pass).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else `404` (`DIAG_OMNI_TABLET_SELF_AUDIT_HALT`).
     */                                                                                                              // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /**
     * Section 1 compile-time caliper verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /**
     * Section 2 runtime self-audit verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /**
     * Section 3 triad gate verdict (`+1`, `0`, `-1`, or `-2`).
     */                                                                                                              // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /**
     * Section 4 emergent leaf readiness verdict (`+1`, `0`, `-1`, or `-2`).
     */                                                                                                              // | || [O.4] PS_F7     ||
    pub sec4_emerge: i8,                                                                                             // | || [POD] PS_S4     ||
    /**
     * Formal validity (`+1` VALID, `-1` INVALID, `-2` CONFUSED).
     */                                                                                                              // | || [O.4] PS_F8     ||
    pub validity: i8,                                                                                                // | || [POD] PS_VAL    ||
    /**
     * Live soundness (`+1` SOUND, `0` AWAIT, `-1` UNSOUND).
     */                                                                                                              // | || [O.4] PS_F9     ||
    pub soundness: i8,                                                                                               // | || [POD] PS_SND    ||
    /**
     * Monotone meet (`min`) across `sec1_verify..sec4_emerge`.
     */                                                                                                              // | || [O.4] PS_F10    ||
    pub t4_verdict: i8,                                                                                              // | || [POD] PS_T4     ||
    /**
     * Explicit zero alignment tail locking exact 16-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] PS_F11    ||
    pub reserved: u8,                                                                                                // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Walks `.tablet` lines checking every outer wall, middle pillar, and inner room frame.  : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Implements `extract_tablet_data_identity` & `scan_tablet_content` purely in O(N).: || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Wing-7C leaf (`0x02`) downward over `tablet::types` (`0x01`). : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | .tablet Collider & Identity Scanner       | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Parsers & Identity | [B.2] Wall Collider | [B.3] Status Gate | [B.4] Contract || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION ]---------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Parsers & ID    : `parse_outer_block_num`, `parse_inner_room_coords` & `extract_tablet_*`.   | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Wall Collider   : `scan_tablet_content` checking walls, pillars & Inner Room boxes in O(N).  | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Status Gate     : `eval_tablet_scan_status` mapping ABI rev & audit onto `TabletLeafStatus`. | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Aud WHY     : Zero-`#[test]` Body boundary + `@body_contract` handoff to Block 4.        | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Outer Block, Inner Room & Data-Pair Identity Extractors | Z=0 PARSERS ]-----------------------+ || [B.1] PARSERS   ||
// || | DOC: WHAT - Parses `BLOCK N:`, `ROOM X.Y:`, and Block 1/2 `DataPairIdentity` + Block 5 `t4_state`.              | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Shared by Track 0/7 pairing checks (`track::pairing`) and `scan_tablet_content` with zero drift.    | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Byte-slice lookups supporting both classic 100-col and Option A 140/143-col Sovereign Vellum rows.  | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Block/Room Coordinate Parsers & `extract_tablet_data_identity` ([MIN/REQ]) ]----------------------- | || [B.1.1] EXTRACT ||
// || | - - [ Group B.1.1.a: `parse_outer_block_num`, `parse_inner_room_coords` & Identity ] - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Parses outer `BLOCK N:` header number (`1..=5`) when `line` sits outside Inner Rooms.
 *
 * # Arguments
 * - `line`: Single `.tablet` line slice.
 * - `room_l_idx`: 0-based Inner Room left wall byte index (`2` classic, `3` Option A).
 *
 * # Returns
 * `Some(block_num)` when an outer `BLOCK N:` header opens, else `None`.
 *
 * # Panics & Invariants
 * Pure bounds-checked byte parser; never panics on short or malformed lines.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0403 | Tryte5 244/0xF4 Rollback]`: Tracks active block for Inner Room alignment.
 */                                                                                                                  // | || [B.1] DOC_POB   ||
#[must_use]                                                                                                          // | || [B.1] MU_POB    ||
pub fn parse_outer_block_num(line: &str, room_l_idx: usize) -> Option<usize> {                                       // | || [B.1] FN_POB    ||
    let b = line.as_bytes();                                                                                         // | || [B.1] POB_B     ||
    if b.first().copied() != Some(b'|') || room_l_idx >= b.len() || b[room_l_idx] == b'|' {                          // | || [B.1] POB_C1    ||
        return None;                                                                                                 // | || [B.1] POB_N1    ||
    }                                                                                                                // | || [B.1] POB_C1E   ||
    let after = line[1..].trim_start_matches(['|', ' ']).strip_prefix("BLOCK ")?;                                    // | || [B.1] POB_AF    ||
    let digits: String = after.chars().take_while(char::is_ascii_digit).collect();                                   // | || [B.1] POB_DG    ||
    let num: usize = digits.parse().ok()?;                                                                           // | || [B.1] POB_NM    ||
    after[digits.len()..].starts_with(':').then_some(num)                                                          // ==| || [B.1] POB_RET   ||
}                                                                                                                    // | || [B.1] FN_POBE   ||
/**
 * Parses `ROOM X.Y:` major and minor coordinates from an Inner Room title slice.
 *
 * # Arguments
 * - `inner`: Borrowed interior slice inside an Inner Room wall.
 *
 * # Returns
 * `Some((major, minor))` when `ROOM X.Y:` parses cleanly, else `None`.
 *
 * # Panics & Invariants
 * Pure slice parser; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0403 | Tryte5 244/0xF4 Rollback]`: Catches wrong-block or out-of-order rooms.
 */                                                                                                                  // | || [B.1] DOC_PIR   ||
#[must_use]                                                                                                          // | || [B.1] MU_PIR    ||
pub fn parse_inner_room_coords(inner: &str) -> Option<(usize, usize)> {                                              // | || [B.1] FN_PIR    ||
    let after = inner.trim_start().strip_prefix("ROOM ")?;                                                           // | || [B.1] PIR_AF    ||
    let head = after.split(':').next()?.trim();                                                                      // | || [B.1] PIR_HD    ||
    let (maj_s, min_s) = head.split_once('.')?;                                                                      // | || [B.1] PIR_SP    ||
    let maj: usize = maj_s.trim().parse().ok()?;                                                                     // | || [B.1] PIR_MJ    ||
    let min_tok: String = min_s.trim().chars().take_while(char::is_ascii_digit).collect();                           // | || [B.1] PIR_MT    ||
    let min: usize = min_tok.parse().ok()?;                                                                          // | || [B.1] PIR_MN    ||
    Some((maj, min))                                                                                               // ==| || [B.1] PIR_RET   ||
}                                                                                                                    // | || [B.1] FN_PIRE   ||
/**
 * Extracts shared schema identity (Block 2 `ROOM 2.1` or legacy Block 1) and closing `t4_state`.
 *
 * # Arguments
 * - `raw`: Raw `.tablet` byte buffer.
 *
 * # Returns
 * `Some(DataPairIdentity)` when `id` or `name` is present, else `None` on invalid UTF-8 or empty.
 *
 * # Panics & Invariants
 * Bounds-checked slicing over classic 100-col and Option A 140/143-col courts; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0402 | Tryte5 251/0xFB TrapParityCrc]`: Consumed by `track::pairing` TOML parity.
 */                                                                                                                  // | || [B.1] DOC_EXT   ||
#[must_use]                                                                                                          // | || [B.1] MU_EXT    ||
pub fn extract_tablet_data_identity(raw: &[u8]) -> Option<DataPairIdentity> {                                        // | || [B.1] FN_EXT    ||
    let text = std::str::from_utf8(raw).ok()?;                                                                       // | || [B.1] EXT_TX    ||
    let mut b1_ident = DataPairIdentity::default();                                                                  // | || [B.1] EXT_B1    ||
    let mut b2_ident = DataPairIdentity::default();                                                                  // | || [B.1] EXT_B2    ||
    let mut t4_state = String::new();                                                                                // | || [B.1] EXT_T4    ||
    let mut active_block = 0usize;                                                                                   // | || [B.1] EXT_AB    ||
    for line in text.lines() {                                                                                       // | || [B.1] EXT_LP    ||
        let room_l_idx = if line.starts_with("||") { 3 } else { 2 };                                                 // | || [B.1] EXT_RL    ||
        if let Some(b) = parse_outer_block_num(line, room_l_idx) {                                                   // | || [B.1] EXT_BK0   ||
            active_block = b;                                                                                        // | || [B.1] EXT_BK1   ||
            continue;                                                                                                // | || [B.1] EXT_BKC   ||
        }                                                                                                            // | || [B.1] EXT_BKE   ||
        let court = if line.starts_with("|| | ")                                                                     // | || [B.1] EXT_CT0   ||
            && is_supported_vault_width(line.len(), SOVEREIGN_VAULT_COLS)                                            // | || [B.1] EXT_CT1   ||
        {                                                                                                            // | || [B.1] EXT_CT2   ||
            let p = vault_pillar_idx_for_width(line.len());                                                          // | || [B.1] EXT_CP    ||
            let r = vault_room_right_idx_for_width(line.len());                                                      // | || [B.1] EXT_CR    ||
            if line.get(p..p + 2) != Some("||") { continue; }                                                        // | || [B.1] EXT_CCHK  ||
            let Some(c) = line.get(4..r) else { continue };                                                          // | || [B.1] EXT_CSL   ||
            c                                                                                                        // | || [B.1] EXT_C1    ||
        } else if line.starts_with("| | ") && line.len() >= 76 {                                                     // | || [B.1] EXT_CT3   ||
            let Some(c) = line.get(4..74) else { continue };                                                         // | || [B.1] EXT_CSL2  ||
            c                                                                                                        // | || [B.1] EXT_C2    ||
        } else { continue };                                                                                         // | || [B.1] EXT_CE    ||
        for seg in court.split('|') {                                                                                // | || [B.1] EXT_SG0   ||
            let Some((lhs, mut rhs)) = seg.split_once(':') else { continue };                                        // | || [B.1] EXT_SG1   ||
            let mut k = lhs.trim();                                                                                  // | || [B.1] EXT_K0    ||
            if k.len() == 3                                                                                          // | || [B.1] EXT_K1    ||
                && matches!(k.as_bytes()[0], b'M' | b'O' | b'B' | b'S' | b'C')                                       // | || [B.1] EXT_K2    ||
                && k.as_bytes()[1] == b'.' && k.as_bytes()[2].is_ascii_digit()                                       // | || [B.1] EXT_K3    ||
                && let Some((inner_lhs, inner_rhs)) = rhs.split_once(':')                                            // | || [B.1] EXT_K4    ||
            {                                                                                                        // | || [B.1] EXT_K5    ||
                rhs = inner_rhs;                                                                                     // | || [B.1] EXT_K6    ||
                k = inner_lhs.trim();                                                                                // | || [B.1] EXT_K7    ||
            }                                                                                                        // | || [B.1] EXT_KE    ||
            let val = rhs.split(['(', '[']).next().unwrap_or(rhs)                                                    // | || [B.1] EXT_V0    ||
                .split_whitespace().next().unwrap_or("").trim_matches('"');                                          // | || [B.1] EXT_V1    ||
            let target = match active_block {                                                                        // | || [B.1] EXT_TG0   ||
                1 => Some(&mut b1_ident),                                                                            // | || [B.1] EXT_TG1   ||
                2 => Some(&mut b2_ident),                                                                            // | || [B.1] EXT_TG2   ||
                _ => None,                                                                                           // | || [B.1] EXT_TG3   ||
            };                                                                                                       // | || [B.1] EXT_TGE   ||
            if let Some(id_dst) = target {                                                                           // | || [B.1] EXT_IF0   ||
                match k {                                                                                            // | || [B.1] EXT_M0    ||
                    "id" => id_dst.id = val.to_string(),                                                             // | || [B.1] EXT_M1    ||
                    "name" => id_dst.name = val.to_string(),                                                         // | || [B.1] EXT_M2    ||
                    "toml_pair" => id_dst.pair_ref = val.to_string(),                                                // | || [B.1] EXT_M3    ||
                    _ => {}                                                                                          // | || [B.1] EXT_M4    ||
                }                                                                                                    // | || [B.1] EXT_ME    ||
            } else if active_block == 5 && k == "t4_state" {                                                         // | || [B.1] EXT_IF5   ||
                t4_state = val.to_string();                                                                          // | || [B.1] EXT_T4V   ||
            }                                                                                                        // | || [B.1] EXT_IFE   ||
        }                                                                                                            // | || [B.1] EXT_SGE   ||
    }                                                                                                                // | || [B.1] EXT_ELP   ||
    let ident = if !b2_ident.id.is_empty() || !b2_ident.name.is_empty() {                                            // | || [B.1] EXT_R0    ||
        DataPairIdentity {                                                                                           // | || [B.1] EXT_R1    ||
            id: if b2_ident.id.is_empty() { b1_ident.id } else { b2_ident.id },                                      // | || [B.1] EXT_R2    ||
            name: if b2_ident.name.is_empty() { b1_ident.name } else { b2_ident.name },                              // | || [B.1] EXT_R3    ||
            pair_ref: if b2_ident.pair_ref.is_empty() {                                                              // | || [B.1] EXT_R4A   ||
                b1_ident.pair_ref                                                                                    // | || [B.1] EXT_R4B   ||
            } else { b2_ident.pair_ref },                                                                            // | || [B.1] EXT_R4    ||
            t4_state,                                                                                                // | || [B.1] EXT_R5    ||
        }                                                                                                            // | || [B.1] EXT_R6    ||
    } else {                                                                                                         // | || [B.1] EXT_R7    ||
        b1_ident.t4_state = t4_state;                                                                                // | || [B.1] EXT_R8    ||
        b1_ident                                                                                                     // | || [B.1] EXT_R9    ||
    };                                                                                                               // | || [B.1] EXT_RE    ||
    if ident.id.is_empty() && ident.name.is_empty() { None } else { Some(ident) }                                  // ==| || [B.1] EXT_RET   ||
}                                                                                                                    // | || [B.1] FN_EXTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Single-Pass Byte-Indexed Geometric Wall Collider | Z=0 COLLIDER ]---------------------------+ || [B.2] COLLIDER  ||
// || | DOC: WHAT - Scans `.tablet` lines for exact wall width, outer walls, central pillar & Inner Room closure.       | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Populates `TabletScanOutcome` purely without coupling to `CheckReport` or Rung-6 reporting.         | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Single O(N) pass over `lines` using `classify_tablet_geometry` and rule alignment flags.            | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `scan_tablet_content` Pure Geometric Scanner ([MIN/REQ]) ]----------------------------------------- | || [B.2.1] SCAN    ||
// || | - - [ Group B.2.1.a: `scan_tablet_content` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Scans `.tablet` lines in O(N) to collect wall, pillar, Inner Room, and W^X observations.
 *
 * # Arguments
 * - `lines`: Slice of UTF-8 lines split from a `.tablet` vault.
 * - `rules`: Active [`RuleSet`] providing column targets and room-alignment flags.
 *
 * # Returns
 * Populated [`TabletScanOutcome`] with detected geometry class and 1-based fault vectors.
 *
 * # Panics & Invariants
 * Pure read-only byte scan; gracefully handles empty slices without panicking.
 *
 * # Diagnostic & DAR Codes
 * - `wall_issues` feeds `[E-OMNI-0401 | Tryte5 249/0xF9 TrapBounds]`.
 * - `room_issues` & `has_shebang` feed `[E-OMNI-0403 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.2] DOC_SC    ||
#[must_use]                                                                                                          // | || [B.2] MU_SC     ||
pub fn scan_tablet_content(lines: &[&str], rules: &RuleSet) -> TabletScanOutcome {                                   // | || [B.2] FN_SC     ||
    if lines.is_empty() { return TabletScanOutcome::default(); }                                                     // | || [B.2] SC_EMP    ||
    let (geometry_class, vault_cols, pillar_col, room_left_col, room_right_col) =                                    // | || [B.2] SC_G0     ||
        classify_tablet_geometry(                                                                                    // | || [B.2] SC_G1     ||
            lines[0].len(), rules.vault_cols, rules.tablet_vault_cols,                                               // | || [B.2] SC_G2     ||
            rules.tablet_pillar_col, rules.tablet_room_left_col, rules.tablet_room_right_col,                        // | || [B.2] SC_G3     ||
        );                                                                                                           // | || [B.2] SC_GE     ||
    let is_std_140 = !matches!(geometry_class, TabletGeometryClass::Classic100);                                     // | || [B.2] SC_140    ||
    let pillar_idx = pillar_col.saturating_sub(1);                                                                   // | || [B.2] SC_PI     ||
    let room_l_idx = room_left_col.saturating_sub(1);                                                                // | || [B.2] SC_RL     ||
    let room_r_idx = room_right_col.saturating_sub(1);                                                               // | || [B.2] SC_RR     ||
    let right_wall_idx = vault_cols.saturating_sub(1);                                                               // | || [B.2] SC_RW     ||
    let mut out = TabletScanOutcome {                                                                                // | || [B.2] SC_O0     ||
        geometry_class, vault_cols, pillar_col, room_left_col, room_right_col,                                       // | || [B.2] SC_O1     ||
        line_count: lines.len(), has_shebang: lines[0].starts_with("#!"),                                            // | || [B.2] SC_O2     ||
        ..Default::default()                                                                                         // | || [B.2] SC_O3     ||
    };                                                                                                               // | || [B.2] SC_OE     ||
    let mut active_block = 0usize;                                                                                   // | || [B.2] SC_AB     ||
    let mut last_room_minor: Option<usize> = None;                                                                   // | || [B.2] SC_LM     ||
    let mut room_open_line: Option<usize> = None;                                                                    // | || [B.2] SC_RO     ||
    let mut last_room_row_was_border = false;                                                                        // | || [B.2] SC_LB     ||
    for (idx, line) in lines.iter().enumerate() {                                                                    // | || [B.2] SC_LP     ||
        let line_no = idx + 1;                                                                                       // | || [B.2] SC_LN     ||
        out.room_count += line.matches("ROOM ").count();                                                             // | || [B.2] SC_RC     ||
        if line.len() != vault_cols {                                                                                // | || [B.2] SC_W0     ||
            let n = line.len();                                                                                      // | || [B.2] SC_W1     ||
            out.wall_issues.push((                                                                                   // | || [B.2] SC_W2     ||
                line_no, format!("Tablet visual collider fractured: len {n} != {vault_cols} cols"),                  // | || [B.2] SC_W3     ||
            ));                                                                                                      // | || [B.2] SC_W4     ||
            continue;                                                                                                // | || [B.2] SC_W5     ||
        }                                                                                                            // | || [B.2] SC_WE     ||
        let b = line.as_bytes();                                                                                     // | || [B.2] SC_B      ||
        if !matches!(b[0], b'+' | b'|') {                                                                            // | || [B.2] SC_L0     ||
            let ch = b[0] as char;                                                                                   // | || [B.2] SC_L1     ||
            out.wall_issues.push((line_no, format!("Left outer wall broken at col 1 ('{ch}')")));                    // | || [B.2] SC_L2     ||
        }                                                                                                            // | || [B.2] SC_LE     ||
        if is_std_140 && b[0] == b'|' && b.get(1).copied() != Some(b'|') {                                           // | || [B.2] SC_L20    ||
            out.wall_issues.push((                                                                                   // | || [B.2] SC_L21    ||
                line_no, "Left Sovereign Vellum double wall broken at col 2".into(),                                 // | || [B.2] SC_L22    ||
            ));                                                                                                      // | || [B.2] SC_L23    ||
        }                                                                                                            // | || [B.2] SC_L2E    ||
        if right_wall_idx < b.len() && !matches!(b[right_wall_idx], b'+' | b'|') {                                   // | || [B.2] SC_R0     ||
            let ch = b[right_wall_idx] as char;                                                                      // | || [B.2] SC_R1     ||
            out.wall_issues.push((                                                                                   // | || [B.2] SC_R2     ||
                line_no, format!("Right outer collider broken at col {vault_cols} ('{ch}')"),                        // | || [B.2] SC_R3     ||
            ));                                                                                                      // | || [B.2] SC_R4     ||
        }                                                                                                            // | || [B.2] SC_RE     ||
        if is_std_140 && right_wall_idx >= 2                                                                         // | || [B.2] SC_R20    ||
            && b[right_wall_idx] == b'|' && b[right_wall_idx - 1] != b'|'                                            // | || [B.2] SC_R21    ||
        {                                                                                                            // | || [B.2] SC_R22    ||
            let c2 = vault_cols - 1;                                                                                 // | || [B.2] SC_R23    ||
            out.wall_issues.push((                                                                                   // | || [B.2] SC_R24    ||
                line_no, format!("Right Sovereign Vellum double wall broken at col {c2}"),                           // | || [B.2] SC_R25    ||
            ));                                                                                                      // | || [B.2] SC_R26    ||
        }                                                                                                            // | || [B.2] SC_R2E    ||
        let is_cap = idx == 0 || idx + 1 == lines.len();                                                             // | || [B.2] SC_CP     ||
        if !is_cap && pillar_idx < b.len() && !matches!(b[pillar_idx], b'+' | b'|') {                                // | || [B.2] SC_P0     ||
            let ch = b[pillar_idx] as char;                                                                          // | || [B.2] SC_P1     ||
            out.wall_issues.push((                                                                                   // | || [B.2] SC_P2     ||
                line_no, format!("Central solid pillar fractured at col {pillar_col} ('{ch}')"),                     // | || [B.2] SC_P3     ||
            ));                                                                                                      // | || [B.2] SC_P4     ||
        }                                                                                                            // | || [B.2] SC_PE     ||
        if is_std_140 && !is_cap && b[0] == b'|' && pillar_idx + 1 < b.len()                                         // | || [B.2] SC_P20    ||
            && (b[pillar_idx] != b'|' || b[pillar_idx + 1] != b'|')                                                  // | || [B.2] SC_P21    ||
        {                                                                                                            // | || [B.2] SC_P22    ||
            let p2 = pillar_col + 1;                                                                                 // | || [B.2] SC_P23    ||
            let msg = format!("Sovereign Vellum central pillar broken at cols {pillar_col}..{p2}");                  // | || [B.2] SC_P25A   ||
            out.wall_issues.push((line_no, msg));                                                                    // | || [B.2] SC_P25    ||
        }                                                                                                            // | || [B.2] SC_P2E    ||
        if b[0] == b'|' && room_l_idx < b.len() && room_r_idx < b.len()                                              // | || [B.2] SC_IR0    ||
            && matches!(b[room_l_idx], b'|' | b'+') && !matches!(b[room_r_idx], b'|' | b'+')                         // | || [B.2] SC_IR1    ||
        {                                                                                                            // | || [B.2] SC_IR2    ||
            let ch = b[room_r_idx] as char;                                                                          // | || [B.2] SC_IR3    ||
            let msg = format!("Inner Room right wall misaligned at col {room_right_col} ('{ch}')");                  // | || [B.2] SC_IR5A   ||
            out.wall_issues.push((line_no, msg));                                                                    // | || [B.2] SC_IR5    ||
        }                                                                                                            // | || [B.2] SC_IRE    ||
        if !rules.enforce_room_block_alignment { continue; }                                                         // | || [B.2] SC_RA0    ||
        if let Some(blk_num) = parse_outer_block_num(line, room_l_idx) {                                             // | || [B.2] SC_BK0    ||
            if let Some(open_ln) = room_open_line && !last_room_row_was_border {                                     // | || [B.2] SC_BK1    ||
                let msg = format!(                                                                                   // | || [B.2] SC_BK3A   ||
                    "Unclosed room box opened at line {open_ln} before BLOCK {blk_num}",                             // | || [B.2] SC_BK3B   ||
                );                                                                                                   // | || [B.2] SC_BK3C   ||
                out.room_issues.push((open_ln, msg));                                                                // | || [B.2] SC_BK3    ||
            }                                                                                                        // | || [B.2] SC_BK5    ||
            room_open_line = None;                                                                                   // | || [B.2] SC_BK6    ||
            last_room_row_was_border = false;                                                                        // | || [B.2] SC_BK7    ||
            active_block = blk_num;                                                                                  // | || [B.2] SC_BK8    ||
            last_room_minor = None;                                                                                  // | || [B.2] SC_BK9    ||
        } else if idx + 1 == lines.len()                                                                             // | || [B.2] SC_FL0A   ||
            && let Some(open_ln) = room_open_line                                                                    // | || [B.2] SC_FL0B   ||
            && !last_room_row_was_border                                                                             // | || [B.2] SC_FL0C   ||
        {                                                                                                            // | || [B.2] SC_FL0    ||
            let msg = format!(                                                                                       // | || [B.2] SC_FL2A   ||
                "Unclosed Inner Room box opened at line {open_ln} before vault floor",                               // | || [B.2] SC_FL2B   ||
            );                                                                                                       // | || [B.2] SC_FL2C   ||
            out.room_issues.push((open_ln, msg));                                                                    // | || [B.2] SC_FL2    ||
        } else if b[0] == b'|' && room_l_idx + 1 < b.len() {                                                         // | || [B.2] SC_RM0    ||
            if b[room_l_idx] == b'+' && b[room_l_idx + 1] == b'-' {                                                  // | || [B.2] SC_RM1    ||
                if room_open_line.is_none() { room_open_line = Some(line_no); }                                      // | || [B.2] SC_RM2    ||
                let inner_b = b.get(room_l_idx + 1..room_r_idx).unwrap_or(&[]);                                      // | || [B.2] SC_RM3    ||
                last_room_row_was_border =                                                                           // | || [B.2] SC_RM4    ||
                    !inner_b.is_empty() && inner_b.iter().all(|&c| c == b'-' || c == b'+');                          // | || [B.2] SC_RM5    ||
            } else if b[room_l_idx] == b'|' {                                                                        // | || [B.2] SC_RM6    ||
                if room_open_line.is_some() { last_room_row_was_border = false; }                                    // | || [B.2] SC_RM7    ||
                let inner_end = room_r_idx.min(line.len());                                                          // | || [B.2] SC_RM8    ||
                if room_l_idx + 1 < inner_end                                                                        // | || [B.2] SC_RM9    ||
                    && let Some((maj, min)) =                                                                        // | || [B.2] SC_RM10A  ||
                        parse_inner_room_coords(&line[room_l_idx + 1..inner_end])                                    // | || [B.2] SC_RM10B  ||
                {                                                                                                    // | || [B.2] SC_RM11   ||
                    if active_block == 0 || maj != active_block {                                                    // | || [B.2] SC_RM12   ||
                        let msg = format!("Room 'ROOM {maj}.{min}' placed in BLOCK {active_block}");                 // | || [B.2] SC_RM14A  ||
                        out.room_issues.push((line_no, msg));                                                        // | || [B.2] SC_RM14   ||
                    } else if last_room_minor.is_some_and(|prev| min <= prev) {                                      // | || [B.2] SC_RM16   ||
                        let msg = format!(                                                                           // | || [B.2] SC_RM18A  ||
                            "Room 'ROOM {maj}.{min}' out of order in BLOCK {active_block}",                          // | || [B.2] SC_RM18B  ||
                        );                                                                                           // | || [B.2] SC_RM18C  ||
                        out.room_issues.push((line_no, msg));                                                        // | || [B.2] SC_RM18   ||
                    }                                                                                                // | || [B.2] SC_RM20   ||
                    last_room_minor = Some(min);                                                                     // | || [B.2] SC_RM21   ||
                }                                                                                                    // | || [B.2] SC_RM22   ||
            }                                                                                                        // | || [B.2] SC_RM23   ||
        }                                                                                                            // | || [B.2] SC_RME    ||
    }                                                                                                                // | || [B.2] SC_ELP    ||
    out                                                                                                            // ==| || [B.2] SC_RET    ||
}                                                                                                                    // | || [B.2] FN_SCE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Scanner Status Evaluator | Z=0 GATE ]-----------------------------------------+ || [B.3] GATE      ||
// || | DOC: WHAT - Evaluates Rev 5 and readiness into `TabletLeafStatus` (`Proceed/Rollback/Halt`).                    | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 triad gate and 16B Proof Sheet synthesis on one pure `const fn`.                    | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Checks `TABLET_TYPES_SEALED == 1`, `rev == 5`, and `ready` with zero allocation.                    | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `eval_tablet_scan_status` Pure Evaluator ([MIN/REQ]) ]--------------------------------------------- | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_tablet_scan_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Evaluates [`TabletLeafStatus`] for `tablet::scan` from ABI revision and readiness flag.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 * - `ready`: `true` when `tablet_scan_self_audit()` passed all checks.
 *
 * # Returns
 * - [`TabletLeafStatus::Halt`] (`-2`) if `TABLET_TYPES_SEALED != 1` or `rev != 5`.
 * - [`TabletLeafStatus::Rollback`] (`-1`) if `ready` is `false`.
 * - [`TabletLeafStatus::Proceed`] (`+1`) otherwise.
 *
 * # Panics & Invariants
 * Pure `const fn` with zero allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`: Returned on ABI revision or lower-leaf drift.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_tablet_scan_status(rev: u32, ready: bool) -> TabletLeafStatus {                                    // | || [B.3] FN_EV     ||
    if TABLET_TYPES_SEALED != 1 || rev != TABLET_SCAN_INTERFACE_REV {                                                // | || [B.3] EV_C1     ||
        TabletLeafStatus::Halt                                                                                       // | || [B.3] EV_H      ||
    } else if !ready {                                                                                               // | || [B.3] EV_C2     ||
        TabletLeafStatus::Rollback                                                                                   // | || [B.3] EV_R      ||
    } else {                                                                                                         // | || [B.3] EV_C3     ||
        TabletLeafStatus::Proceed                                                                                  // ==| || [B.3] EV_P      ||
    }                                                                                                                // | || [B.3] EV_END    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - + || [B.4] CONTRACT  ||
// ||   : For Everyday Builders: Measures every `.tablet` wall, pillar, and room cleanly without altering the file.     : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Separates `extract_tablet_data_identity` & `scan_tablet_content` cleanly.        : || [B.4] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Pure `rust_body.lib` Wing-7C leaf (`subsystems=3`, zero tests).         : || [B.4] ENGINE    ||
// ||   : @body_contract class=rust_body.lib | subsystems=3 | zero_deps=true | zero_unsafe=true | no_leak=true          : || [B.4] CONTR_1   ||
// ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=3 | groups=3                                : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | `tablet::scan` QA       | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Calipers | [A.2] Self-Audit | [A.3] Triad | [A.4] Tests | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX (class=rust_audit.lib | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ATRIUM ]-------------------+ || [MIN/REQ] A.0   ||
// || | - [A.1] [VERIFY]   Calipers    : Compile-time pins for `TABLET_TYPES_SEALED`, Rev 5, `0x02` & POD ABI sizes.    | || [A.0] STEP_1    ||
// || | - [A.2] [VALIDATE] Self-Audit  : `tablet_scan_self_audit` verifying clean vault, fractured wall & room parser.  | || [A.0] STEP_2    ||
// || | - [A.3] [TRIAD]    Triad Gate  : `tablet_scan_triad_gate` & O(1) `DAR_MAP` for `tablet::scan`.                  | || [A.0] STEP_3    ||
// || | - [A.4] [UNIT]     Unit Suite  : Four-Section inline tests proving identity extraction, pillar breaks & `0x02`. | || [A.0] STEP_4    ||
// || | - [A.5] [PROOF]    Proof Sheet : 1x executable `tablet_scan_proof_sheet` synthesizing 16B Proof Sheet (`0x02`). | || [A.0] STEP_5    ||
// || | - [A.6] [WHY]      Contract    : Tri-Audience WHY + `@audit_contract` sealing Block 4.                          | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 VERIFY ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks `TABLET_TYPES_SEALED`, Rev 5, baton `0x02`, module ID & 1B/12B/16B POD sizes.                 | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops compilation immediately if lower types seal or POD ABI layout drifts.                         | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Six zero-cost `const _: () = assert!(...)` assertions verified before runtime.                      | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Pins & C-ABI Layout Assertions ([MIN/REQ]) ]------------------------------------------------ | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Compile-Time `tablet::scan` Calipers ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(TABLET_TYPES_SEALED == 1 && TABLET_SCAN_INTERFACE_REV == 5);                                 // ==| || [A.1] REV_PIN   ||
const _: () = assert!(TABLET_SCAN_BATON_BIT == 0x02);                                                              // ==| || [A.1] BIT_PIN   ||
const _: () = assert!(!TABLET_SCAN_MODULE_ID.is_empty());                                                          // ==| || [A.1] ID_PIN    ||
const _: () = assert!(core::mem::size_of::<TabletLeafStatus>() == 1);                                              // ==| || [A.1] ENM_PIN   ||
const _: () = assert!(core::mem::size_of::<TabletScanFlightCard>() == 12);                                         // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<TabletScanProofSheet>() == 16);                                         // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (In-Memory Scanner Self-Audit) | Z=0 VALIDATE ]----------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies `scan_tablet_content` passes clean sample & rejects wall/pillar fractures.                 | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures collider math stays sound before `tablet::verify` emits coded DAR tickets.                  | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure read-only in-memory probe returning `Ok(())` or static `[E-OMNI-0404]` error string.           | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive `tablet_scan_self_audit` Probe ([MIN/REQ]) ]--------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `tablet_scan_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Executes O(1) pure in-memory preflight checks over `tablet::scan` collider and parsers.
 *
 * # Arguments
 * None (evaluates synthetic classic 100-col probes in memory with zero disk I/O).
 *
 * # Returns
 * `Ok(())` when clean sample passes and fractured width/room probes record expected faults.
 *
 * # Errors
 * Returns a static `[E-OMNI-0404]` diagnostic string if any scanner invariant drifts.
 *
 * # Panics & Invariants
 * Pure in-memory validation; never panics or touches disk.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`: Emitted on any scanner self-audit failure.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn tablet_scan_self_audit() -> Result<(), &'static str> {                                                        // | || [A.2] FN_SA     ||
    let rules = RuleSet::builtin_rev5();                                                                             // | || [A.2] SA_RL     ||
    let ok_doc = super::types::build_valid_sample_tablet();                                                          // | || [A.2] SA_OKS    ||
    let ok_lns: Vec<&str> = ok_doc.lines().collect();                                                                // | || [A.2] SA_OKL    ||
    if !scan_tablet_content(&ok_lns, &rules).is_clean() {                                                            // | || [A.2] SA_C1     ||
        return Err("[E-OMNI-0404] tablet::scan self-audit failed: valid 100-col vault rejected");                    // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_C1E    ||
    let bad_doc = ok_doc.replacen("BOUNDS", "BND", 1);                                                               // | || [A.2] SA_BDS    ||
    let bad_lns: Vec<&str> = bad_doc.lines().collect();                                                              // | || [A.2] SA_BDL    ||
    if scan_tablet_content(&bad_lns, &rules).wall_issues.is_empty() {                                                // | || [A.2] SA_C2     ||
        return Err("[E-OMNI-0404] tablet::scan self-audit failed: wall width fracture escaped");                     // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_C2E    ||
    if parse_inner_room_coords("ROOM 2.1: schema") != Some((2, 1)) {                                                 // | || [A.2] SA_C3     ||
        return Err("[E-OMNI-0404] tablet::scan self-audit failed: room coordinate parser drifted");                  // | || [A.2] SA_E3     ||
    }                                                                                                                // | || [A.2] SA_C3E    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate & Tryte5 DAR Ledger | Z=0 TRIAD ]----------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `tablet_scan_triad_gate(rev)` and pins `DAR_MAP` for `tablet::scan`.                           | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) on revision drift or self-audit fault before releasing `0x02`.                | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `tablet_scan_self_audit()` then `eval_tablet_scan_status(rev, true)`.                         | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `tablet_scan_triad_gate` & O(1) DAR Fault Map ([STD]) ]-------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `tablet_scan_triad_gate` & O(1) `DAR_MAP` ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// || | DAR_MAP  : A.1=O.3_pins_12B@R20 | A.2=scan_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5              | || [A.3] DAR_MAP   ||
/**
 * Runs the Wing-7C `tablet::scan` Signal Triad gate for revision `rev`.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 *
 * # Returns
 * [`TabletLeafStatus::Proceed`] when self-audit passes at Rev 5, else [`TabletLeafStatus::Halt`].
 *
 * # Panics & Invariants
 * Fails closed on any self-audit failure or revision mismatch; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`: Returned whenever self-audit or revision fails.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn tablet_scan_triad_gate(rev: u32) -> TabletLeafStatus {                                                        // | || [A.3] FN_TG     ||
    if tablet_scan_self_audit().is_err() { return TabletLeafStatus::Halt; }                                          // | || [A.3] TG_SA     ||
    eval_tablet_scan_status(rev, true)                                                                             // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [UNIT] Section 4 - Four-Section Inline Unit Tests | Z=0 UNIT_TESTS ]-----------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Verifies wall collider, pillar break, unclosed room box, identity parser & `0x02` commit.           | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Wing-7C `tablet::scan` stays deterministic under `cargo test --lib`.                       | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]` with zero test leakage outside Block 4.                      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section `tablet::scan` Unit Suite ([STD]) ]--------------------------------------------------- | || [A.4.1] SUITE   ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    /**
     * Section 1 (`Always Pass`) inline test verifying clean 100-col vault scan & block parsing.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `scan_tablet_content` reports zero faults and `parse_outer_block_num` parses `1`.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` on scanner regression.
     *
     * # Diagnostic & DAR Codes
     * Confirms clean `+1:PROCEED` collider scan baseline.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_tablet_scan_sec1_always_pass_clean_vault() {                                                             // | || [A.4] T1_FN     ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T1_RL     ||
        let doc = super::super::types::build_valid_sample_tablet();                                                  // | || [A.4] T1_DC     ||
        let lns: Vec<&str> = doc.lines().collect();                                                                  // | || [A.4] T1_LN     ||
        let out = scan_tablet_content(&lns, &rules);                                                                 // | || [A.4] T1_O      ||
        assert!(out.is_clean());                                                                                     // | || [A.4] T1_A1     ||
        assert_eq!(out.vault_cols, 100);                                                                             // | || [A.4] T1_A2     ||
        assert_eq!(parse_outer_block_num("| BLOCK 1: METADATA", 2), Some(1));                                        // | || [A.4] T1_A3     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test verifying pillar fracture & room-wall break detection.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when broken pillar and shifted inner room wall populate `wall_issues`.
     *
     * # Panics & Invariants
     * Panics via `assert!` if collider misses fractures.
     *
     * # Diagnostic & DAR Codes
     * Exercises `E-OMNI-0401` collider fault collection paths.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_tablet_scan_sec2_never_fail_pillar_and_room_break() {                                                    // | || [A.4] T2_FN     ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T2_RL     ||
        let sample = super::super::types::build_valid_sample_tablet();                                               // | || [A.4] T2_SM     ||
        let np = sample.replacen(" | BOUNDS", "   BOUNDS", 1);                                                       // | || [A.4] T2_NP     ||
        let l1: Vec<&str> = np.lines().collect();                                                                    // | || [A.4] T2_L1     ||
        assert!(!scan_tablet_content(&l1, &rules).wall_issues.is_empty());                                           // | || [A.4] T2_A1     ||
        let rw = sample.replacen(" | | SCHEMA", "   | SCHEMA", 1);                                                   // | || [A.4] T2_RW     ||
        let l2: Vec<&str> = rw.lines().collect();                                                                    // | || [A.4] T2_L2     ||
        assert!(!scan_tablet_content(&l2, &rules).wall_issues.is_empty());                                           // | || [A.4] T2_A2     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test verifying empty input safety, identity None & triad.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when empty slices stay safe, invalid UTF-8 returns `None`, and triad passes.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` on invariant drift.
     *
     * # Diagnostic & DAR Codes
     * Locks non-panicking boundary guards across `scan_tablet_content` and identity extractor.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_tablet_scan_sec3_invariants_empty_and_triad() {                                                          // | || [A.4] T3_FN     ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T3_RL     ||
        assert_eq!(scan_tablet_content(&[], &rules).line_count, 0);                                                  // | || [A.4] T3_A1     ||
        assert!(extract_tablet_data_identity(&[0xFF, 0xFE]).is_none());                                              // | || [A.4] T3_A2     ||
        assert_eq!(tablet_scan_triad_gate(5), TabletLeafStatus::Proceed);                                            // | || [A.4] T3_A3     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying 16B Proof Sheet, Flight Card & `0x02` commit.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `tablet_scan_proof_sheet` packs `0x02` and `commit_tablet_scan_baton` succeeds.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on proof or commit law regression.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x02` release without `[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_tablet_scan_sec4_emergence_proof_sheet_and_commit() {                                                    // | || [A.4] T4_FN     ||
        let ps = tablet_scan_proof_sheet();                                                                          // | || [A.4] T4_PS     ||
        let card = tablet_scan_flight_card();                                                                        // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_tablet_scan_ready());                                                                             // | || [A.4] T4_RD     ||
        assert_eq!(commit_tablet_scan_baton(&card), Ok(TABLET_SCAN_BATON_BIT));                                      // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `TabletScanProofSheet` evaluating Sec 1..Sec 4 once (`1x`) -> `0x02`.               | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `tablet/mod.rs` verify `tablet::scan` in O(1) cleanly.                                         | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `tablet_scan_flight_card` and `is_tablet_scan_ready`.                        | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `tablet_scan_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `tablet::scan` criteria once (`1x`) and synthesizes a 16-byte
 * [`TabletScanProofSheet`].
 *
 * # Arguments
 * None (evaluates compiled static pins and [`tablet_scan_self_audit`] in a single pass).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`TabletScanProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x02` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 404` (`[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`) on failure.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn tablet_scan_proof_sheet() -> TabletScanProofSheet {                                                           // | || [A.5] FN_PS     ||
    let s1: i8 = if TABLET_TYPES_SEALED == 1 && TABLET_SCAN_INTERFACE_REV == 5 { 1 } else { -2 };                    // | || [A.5] PS_S1     ||
    let s2: i8 = if tablet_scan_self_audit().is_ok() { 1 } else { -2 };                                              // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 {                                                                                        // | || [A.5] PS_S3A    ||
        eval_tablet_scan_status(TABLET_SCAN_INTERFACE_REV, true) as i8                                               // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3E    ||
    let s4: i8 = if s1 == 1 && s2 == 1 && TABLET_SCAN_SEALED == 1 { s3 } else { -2 };                                // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let validity: i8 = if s1 == 1 && s2 == 1 { 1 } else { -2 };                                                      // | || [A.5] PS_VAL    ||
    let soundness: i8 = if t4 >= 1 { 1 } else if t4 == 0 { 0 } else { -1 };                                          // | || [A.5] PS_SND    ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if s1 >= 0 { mask |= 0x0001; }                                                                                   // | || [A.5] PS_M1     ||
    if s2 >= 0 { mask |= 0x0002; }                                                                                   // | || [A.5] PS_M2     ||
    if s3 >= 0 { mask |= 0x0004; }                                                                                   // | || [A.5] PS_M3     ||
    if s4 >= 0 { mask |= 0x0008; }                                                                                   // | || [A.5] PS_M4     ||
    let esc: u16 = if t4 < 0 { 404 } else { 0 };                                                                     // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_E0     ||
        (TABLET_SCAN_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                            // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    TabletScanProofSheet {                                                                                           // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RET    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms `.tablet` wall and pillar scanning catches breaks before policy runs.         : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks 12B/16B POD sizes, collider tests & `0x02` Proof Sheet synthesis cleanly.  : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Pure 1x Proof Sheet interlock releasing `0x02` strictly when Sound.     : || [A.6] ENGINE    ||
// ||   : @audit_contract class=rust_audit.lib | sections=4 | proof_sheet=16B | baton=0x02 | no_leak=true               : || [A.6] CONTR_1   ||
// ||   : @audit_contract+ audience=tri | schema_tier=standard | subsections=5 | groups=5                               : || [A.6] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] Play | [C.2] Project | [C.3] Record | [C.4] Commit | [C.5] Witness & 3rd Key     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | AUDIT --> CLOSING) | Z=0 T4 OUTPUT PORT ]----------------------+ || [MIN/REQ] C.0   ||
// || | - [C.1] [PLAY]    : `TABLET_SCAN_SEALED = 1` & 1x `is_tablet_scan_ready()` readiness probe.                     | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] : Double-Rail CPI-SI projector (`project_tablet_scan_rail`) & Tryte5 trunk mapper.            | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  : 1x `tablet_scan_flight_card()` packing Block 4 A.5 Proof Sheet into 12B stack POD.          | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  : Pure `const fn` `can_commit_tablet_scan` & `commit_tablet_scan_baton` (`0x02`).             | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] : Tri-Audience WHY, 4 witness states, `@closing_contract` & `@scripture_third_key`.           | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] Leaf Readiness Seal & Health Handshake | Z=0 PLAY ]---------------------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Publishes `TABLET_SCAN_SEALED = 1` and 1x Proof-bound `is_tablet_scan_ready()`.                     | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Lets `tablet::verify` and `tablet/mod.rs` confirm leaf `0x02` readiness in O(1).                    | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `tablet_scan_proof_sheet().earned_baton != 0`.                                            | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `TABLET_SCAN_SEALED` & `is_tablet_scan_ready` ([MIN/REQ]) ]---------------------------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: Leaf `0x02` Seal & Readiness Probe ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Compile-time seal pin attesting Wing-7C `tablet::scan` Option A `5/5 +1:STANDARD` alignment.
 *
 * # Value & Invariants
 * Fixed to `1u8`; checked statically by `tablet::verify` and `tablet/mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`: Unset seal halts downstream compilation.
 */                                                                                                                  // | || [C.1] DOC_SL    ||
pub const TABLET_SCAN_SEALED: u8 = 1;                                                                              // ==| || [SEAL] SCAN=1   ||
/**
 * Returns `true` when `tablet::scan` synthesizes a non-zero earned baton in its 16B Proof Sheet.
 *
 * # Arguments
 * None (evaluates [`tablet_scan_proof_sheet`] once).
 *
 * # Returns
 * `true` on clean `+1:PROCEED` baton release, else `false`.
 *
 * # Panics & Invariants
 * Pure read-only readiness probe; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`: Returns `false` if any self-audit check fails.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_tablet_scan_ready() -> bool {                                                                              // | || [C.1] FN_RDY    ||
    tablet_scan_proof_sheet().earned_baton != 0                                                                    // ==| || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail CPI-SI & Tryte5 Trunk Projectors | Z=0 PROJECT ]---------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `TabletScanFlightCard` into Double-Rail CPI-SI string & `Tryte5Trunk` sentinel.            | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps safe-stop quad-state diagnostics uniform across Wing-7C leaves.                               | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` match over `(macro_cpi, micro_si)`.                                                 | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: `project_tablet_scan_rail` & `project_tablet_scan_trunk` ([STD]) ]--------------------------------- | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: Double-Rail String & Tryte5 Trunk Mapping ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects a [`TabletScanFlightCard`] onto its Double-Rail CPI-SI status string.
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`TabletScanFlightCard`] to project.
 *
 * # Returns
 * Static posture string (`"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"CLEAR:ROLLBACK"`, or `"HALT:HALT"`).
 *
 * # Panics & Invariants
 * Pure `const fn` with zero allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps `[E-OMNI-0404]` halts strictly onto `"HALT:HALT"`.
 */                                                                                                                  // | || [C.2] DOC_PR    ||
#[must_use]                                                                                                          // | || [C.2] MU_PR     ||
pub const fn project_tablet_scan_rail(card: &TabletScanFlightCard) -> &'static str {                                 // | || [C.2] FN_PR     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] PR_M0     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] PR_P1     ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] PR_0      ||
        (1, -1) => "CLEAR:ROLLBACK",                                                                                 // | || [C.2] PR_N1     ||
        _ => "HALT:HALT",                                                                                            // | || [C.2] PR_HL     ||
    }                                                                                                              // ==| || [C.2] PR_END    ||
}                                                                                                                    // | || [C.2] FN_PRE    ||
/**
 * Maps a [`TabletScanFlightCard`] onto its Tryte5 sentinel trunk (`Proceed/Await/Rollback/Halt`).
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`TabletScanFlightCard`] to classify.
 *
 * # Returns
 * Corresponding [`crate::error::Tryte5Trunk`] sentinel (`246`, `245`, `244`, or `243`).
 *
 * # Panics & Invariants
 * Pure `const fn` with zero allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * Routes non-proceed states to `Rollback` (`244`) or `Halt` (`243`).
 */                                                                                                                  // | || [C.2] DOC_PT    ||
#[must_use]                                                                                                          // | || [C.2] MU_PT     ||
pub const fn project_tablet_scan_trunk(card: &TabletScanFlightCard) -> crate::error::Tryte5Trunk {                   // | || [C.2] FN_PT     ||
    if card.macro_cpi <= -2 || card.micro_si <= -2 {                                                                 // | || [C.2] PT_C1     ||
        crate::error::Tryte5Trunk::Halt                                                                              // | || [C.2] PT_H      ||
    } else if card.micro_si == -1 {                                                                                  // | || [C.2] PT_C2     ||
        crate::error::Tryte5Trunk::Rollback                                                                          // | || [C.2] PT_R      ||
    } else if card.micro_si == 0 {                                                                                   // | || [C.2] PT_C3     ||
        crate::error::Tryte5Trunk::Await                                                                             // | || [C.2] PT_A      ||
    } else {                                                                                                         // | || [C.2] PT_C4     ||
        crate::error::Tryte5Trunk::Proceed                                                                         // ==| || [C.2] PT_P      ||
    }                                                                                                                // | || [C.2] PT_END    ||
}                                                                                                                    // | || [C.2] FN_PTE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Stack-Only 12-Byte Flight Card Synthesizer | Z=0 RECORD ]-------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Synthesizes 12B `TabletScanFlightCard` consuming Block 4 A.5 Proof Sheet once (`1x`).               | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Prevents redundant self-audit cascades by binding Block 5 directly to A.5 Proof Sheet truth.        | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reads `ps.validity` and `ps.t4_verdict` into stack-only C-ABI fields.                               | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: `tablet_scan_flight_card` Proof-Bound Constructor ([MIN/REQ]) ]------------------------------------ | || [C.3.1] CARD    ||
// || | - - [ Group C.3.1.a: `tablet_scan_flight_card` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/**
 * Synthesizes a 12-byte [`TabletScanFlightCard`] bound directly to Block 4 A.5 Proof Sheet truth.
 *
 * # Arguments
 * None (consumes [`tablet_scan_proof_sheet`] in a single pass).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`TabletScanFlightCard`] reflecting live leaf readiness.
 *
 * # Panics & Invariants
 * Stack-only zero-heap constructor; never panics.
 *
 * # Diagnostic & DAR Codes
 * Sets `macro_cpi = -2` whenever Proof Sheet validity fails (`E-OMNI-0404`).
 */                                                                                                                  // | || [C.3] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.3] MU_FC     ||
pub fn tablet_scan_flight_card() -> TabletScanFlightCard {                                                           // | || [C.3] FN_FC     ||
    let ps = tablet_scan_proof_sheet();                                                                              // | || [C.3] FC_PS     ||
    let macro_cpi: i8 = if ps.validity > 0 { 1 } else { -2 };                                                        // | || [C.3] FC_MC     ||
    TabletScanFlightCard {                                                                                           // | || [C.3] FC_R0     ||
        baton_bit: TABLET_SCAN_BATON_BIT, interface_rev: TABLET_SCAN_INTERFACE_REV,                                  // | || [C.3] FC_R1     ||
        macro_cpi, micro_si: ps.t4_verdict, lower_types_sealed: TABLET_TYPES_SEALED, reserved: 0,                    // | || [C.3] FC_R2     ||
    }                                                                                                              // ==| || [C.3] FC_RE     ||
}                                                                                                                    // | || [C.3] FN_FCE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate (`0x02`) | Z=0 COMMIT ]------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Verifies Commit Law via `can_commit_tablet_scan` & releases baton `0x02` cleanly.                   | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses forged or degraded Flight Cards fail-closed before `tablet/mod.rs` accepts `0x02`.          | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` guard checking `baton_bit`, `interface_rev`, `lower_types_sealed` & rails.          | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: `can_commit_tablet_scan` & `commit_tablet_scan_baton` ([MIN/REQ]) ]-------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: Atomic `0x02` Leaf Commit Gate ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
/**
 * Returns `true` iff `card` satisfies Commit Law for Wing-7C `tablet::scan` (`0x02`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`TabletScanFlightCard`].
 *
 * # Returns
 * `true` when `baton_bit == 0x02`, `interface_rev == 5`, `lower_types_sealed == 1`,
 * `macro_cpi == 1`, and `micro_si >= 0`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Prevents `[E-OMNI-0404]` degraded cards from committing `0x02`.
 */                                                                                                                  // | || [C.4] DOC_CC    ||
#[must_use]                                                                                                          // | || [C.4] MU_CC     ||
pub const fn can_commit_tablet_scan(card: &TabletScanFlightCard) -> bool {                                           // | || [C.4] FN_CC     ||
    card.baton_bit == TABLET_SCAN_BATON_BIT                                                                          // | || [C.4] CC_1      ||
        && card.interface_rev == TABLET_SCAN_INTERFACE_REV                                                           // | || [C.4] CC_2      ||
        && card.lower_types_sealed == 1                                                                              // | || [C.4] CC_3      ||
        && card.macro_cpi == 1                                                                                       // | || [C.4] CC_4      ||
        && card.micro_si >= 0                                                                                      // ==| || [C.4] CC_5      ||
}                                                                                                                    // | || [C.4] FN_CCE    ||
/**
 * Atomically verifies [`can_commit_tablet_scan`] before releasing leaf baton `0x02`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`TabletScanFlightCard`] seeking baton commit.
 *
 * # Returns
 * `Ok(TABLET_SCAN_BATON_BIT)` (`0x02`) on clean Commit Law pass.
 *
 * # Errors
 * Returns `Err("E-OMNI-0404")` whenever Commit Law refuses release.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`: Returned on Commit Law refusal.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_tablet_scan_baton(card: &TabletScanFlightCard) -> Result<u32, &'static str> {                    // | || [C.4] FN_CMT    ||
    if can_commit_tablet_scan(card) { Ok(TABLET_SCAN_BATON_BIT) } else { Err("E-OMNI-0404") }                      // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes the `.tablet` collider scanner cleanly so policy verification trusts it.        : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `TABLET_SCAN_SEALED`, 12B Flight Card & atomic `0x02` commit gate.     : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Wing-7C leaf port sealing `tablet::scan` with 3rd witness.    : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=rust_closing_port | t4_state=+1:PROCEED                  : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4 | double_rail=true | proof_bound=true | commit_mode=pass_on | no_leak=true  : || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ witness_states=4 | audience=tri | schema_tier=standard | third_key=true                    : || [C.5] CONTR_3   ||
// ||   : @closing_contract+ subsections=4 | groups=4                                                                   : || [C.5] CONTR_4   ||
// ||   : - witness_proceed  (+1:PROCEED)  : `tablet::scan` verified Sound; committing baton `0x02` cleanly.            : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Collider rests calmly at equilibrium awaiting next stone-vault wave.       : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk `Closing <-- Audit` localizes collider drift via DAR.         : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : ABI drift or `[E-OMNI-0404]` fault locks `0x02` promotion closed.          : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key 1 Corinthians 14:39 (open:WEB) [C118.51[-0++-]]                                          : || [C.5] 3RD_KEY   ||
// ||   :   "Therefore, brothers, desire earnestly to prophesy, and don't forbid speaking with other languages."        : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
