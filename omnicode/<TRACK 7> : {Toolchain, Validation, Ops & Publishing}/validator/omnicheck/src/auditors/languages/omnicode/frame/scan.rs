// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7C .frame Auditor Scan Leaf        | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/languages/omnicode/frame/scan.rs                                | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.languages.omnicode.frame.scan                       | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.omnicode.frame                                     | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7C (`0x0010`) - Native `.frame` Beam, Hull, Section & W^X Scanner (`0x02`)          | || [M.2] LAYER     ||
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
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck` Wing 7C Native `.frame` Capsule)              | || [M.4] SYSTEM    ||
// || | @role          Scan `.frame` Blueprints for Horizontal Beams, Section Rails, Track Locks, W^X & Option A Hulls  | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7C `.frame` Scan Leaf)                       | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) single-pass beam and section scanner across `track.frame` and Option A `.frame` prefabs     | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x02 (scan) | IDEAL=O(N) Timber Beam Pass | MAX=Track 0..7 .frame Files     | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: frame/mod.rs | below: frame/types.rs + Rungs 1..6 (`0x007F`) | out: frame/verify.rs      | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Checks `+===...===+` beams, `+==[ section ]==+` titles, left `|` timber posts & W^X markers.  | || [M.6] INVAR 2   ||
// || |                3. Distinguishes Option A `143`-col `.frame` blueprints cleanly from classic `80`-col frames.    | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Jeremiah 50:15                                                                                 : || [Z:-1] KJV (0)  ||
// ||   :   "Shout against her round about: she hath given her hand: her foundations are fallen, her walls are thrown   : || [Z:-1] KJV_TXT  ||
// ||   :    down: for it is the vengeance of the LORD: take vengeance upon her; as she hath done, do unto her."        : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Ezra 5:3                                                                                       : || [Z:-1] WEB (+1) ||
// ||   :   "At the same time came to them Tattenai, the governor beyond the River, and Shetharbozenai, and their       : || [Z:-1] WEB_TXT  ||
// ||   :    companions, and said thus to them, Who gave you a decree to build this house, and to finish this wall?"    : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C83.12[--00-]] (Jeremiah 50:15) | [C49.230[++00+]] (Ezra 5:3) dual-witness coordinates        : || [Z:-1] ANCHOR   ||
// ||   : @principle     Beam-by-beam `.frame` scanning checks every timber corner and section header without slippage  : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:98d9b34d9648a4521da6ed76:0b12f67658c798d38de0a272ed94284d97e2a61664a447cf      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Scans `.frame` blueprint files line by line so mismatched horizontal beams, empty    : || [M.8] HUMAN     ||
// ||   :     section tags, or accidental executable shebangs are spotted cleanly in one pass.                          : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `scan_frame_content()` populating `FrameScanOutcome` with beam      : || [M.8] INTERMED  ||
// ||   :     widths, section titles (`audit`/`closing`), W^X signals, and Option A vs classic `.frame` posture.        : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Wing-7C `.frame` scan leaf (`0x02`) strictly downward over            : || [M.8] ENGINE    ||
// ||   :     `frame::types` (`0x01`) and Rungs `1..6` (`0x007F`), feeding pure observations into `frame::verify`.      : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, `.frame` scanner contract, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.  : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Native .frame Beam Scanner        | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Mod Doc | [O.2] Imports | [O.3] Pins | [O.4] Proof PODs | [O.5..6] Posture    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index (class=rust_opening.lib | O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------------+ || [MIN/REQ] O.0   ||
// || | - [O.1] Module Doc  : Inner `/*! ... */` documentation for Wing-7C `omnicode::frame::scan`.                     | || [O.0] ITEM_1    ||
// || | - [O.2] Imports     : Downward `frame::types`, `core::LEGACY_VAULT_COLS` & `rules::RuleSet`.                    | || [O.0] ITEM_2    ||
// || | - [O.3] Pins        : Rev 5, leaf `0x02`, and `FRAME_SCAN_MODULE_ID`.                                           | || [O.0] ITEM_3    ||
// || | - [O.4] Proof PODs  : Fixed 12-byte `FrameScanFlightCard` & 16-byte `FrameScanProofSheet` PODs.                 | || [O.0] ITEM_4    ||
// || | - [O.5..6] Posture  : Tri-Audience mental model and `@intake_posture` gate into Block 3.                        | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module-Level Rustdoc Header | Z=0 DOCS ]---------------------------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Documents Wing-7C `omnicode::frame::scan` timber beam, section rail & W^X scanner.                  | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Separates pure read-only beam/section scanning cleanly from `CheckReport` policy emission.          | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Inner `/*! ... */` module rustdoc verified cleanly under `cargo doc -D warnings`.                   | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Inner Module Documentation ([MIN/REQ]) ]----------------------------------------------------------- | || [O.1.1] DOC     ||
// || | - - [ Group O.1.1.a: `omnicode::frame::scan` Module Rustdoc ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Single-pass timber beam, `+==[ section ]==+` divider, left-post, and `python_allowed`
 * scanner for `.frame` files (`auditors::languages::omnicode::frame::scan`).
 *
 * # Purpose
 * Provides pure read-only helpers (`detect_frame_beam_cols_raw`, `scan_frame_content`) across
 * classic 80-col, legacy 140-col, and Option A 143-col `.frame` blueprints without mutating any
 * report state.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0501 | Tryte5 249/0xF9 TrapBounds]`: Beam width, section syntax & left-post faults.
 * - `[E-OMNI-0503 | Tryte5 243/0xF3 Halt]`: `#!` shebang & non-false `python_allowed` lock.
 * - `[E-OMNI-0504 | Tryte5 243/0xF3 Halt]`: Scanner self-audit or Proof Sheet fault.
 */                                                                                                                  // | || [O.1] MOD_DOCE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Approved Downward Crate Imports | Z=0 IMPORTS ]--------------------------------------------------------+ || [O.2] IMPORTS   ||
// || | DOC: WHAT - Imports `frame::types`, `core::LEGACY_VAULT_COLS` & `rules::RuleSet`.                               | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Maintains strict downward DAG (`types` `0x01` -> `scan` `0x02`) with zero upward coupling.          | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports only (`zero_deps`, zero glob imports).                                       | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Approved Downward Scanner Imports ([MIN/REQ]) ]---------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Downward `frame::types`, `core` & `rules` Imports ] - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use super::types::{                                                                                                  // | || [O.2] USE_TY0   ||
    FRAME_TYPES_SEALED, FrameBeamStyle, FrameLeafStatus, FrameScanOutcome,                                           // | || [O.2] USE_TY1   ||
    expected_frame_beam_cols, expected_frame_pillar_beam_cols, is_valid_frame_outer_beam,                            // | || [O.2] USE_TY2   ||
};                                                                                                                   // | || [O.2] USE_TYE   ||
use crate::core::LEGACY_VAULT_COLS;                                                                                  // | || [O.2] USE_CR    ||
use crate::rules::RuleSet;                                                                                           // | || [O.2] USE_RL    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Leaf Baton & Module Identity Pins | Z=0 CONSTANTS ]--------------------------------+ || [O.3] PINS      ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x02`, and `FRAME_SCAN_MODULE_ID`.                                         | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors downward `FRAME_TYPES_SEALED` and `0x02` baton bit in Block 4 `A.1`.                        | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Static `pub const` pins checked at compile time prior to runtime scans.                             | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Baton & Module Identity Pins ([MIN/REQ]) ]----------------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Immutable `frame::scan` Constants ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Interface revision pin locked by Wing-7C `frame::scan` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed to `5u32`; verified at compile time in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0504 | Tryte5 243/0xF3 Halt]`: Revision drift halts scanner commit.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const FRAME_SCAN_INTERFACE_REV: u32 = 5;                                                                       // ==| || [PIN] REV=5     ||
/**
 * Intra-capsule leaf baton bit owned by `frame::scan` (`0x02`).
 *
 * # Value & Invariants
 * Disjoint bit `0x02` OR-ed with `types` (`0x01`) and `verify` (`0x04`) into `0x07`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0504 | Tryte5 243/0xF3 Halt]`: Unset bit blocks `frame/mod.rs` rollup.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const FRAME_SCAN_BATON_BIT: u32 = 0x02;                                                                        // ==| || [PIN] BIT=0x02  ||
/**
 * Canonical dot-separated module identifier for `frame::scan` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Fixed ASCII string:
 * `"omnicode.track7.validator.omnicheck.auditors.languages.omnicode.frame.scan"`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0504 | Tryte5 243/0xF3 Halt]`: Verified non-empty in Block 4 `A.1`.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const FRAME_SCAN_MODULE_ID: &str =                                                                               // | || [O.3] MID_0     ||
    "omnicode.track7.validator.omnicheck.auditors.languages.omnicode.frame.scan";                                  // ==| || [PIN] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: C-ABI Flight Card & Proof Sheet PODs | Z=0 ONTOLOGY ]--------------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Declares exact 12-byte `FrameScanFlightCard` & 16-byte `FrameScanProofSheet` PODs.                  | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Carries zero-heap O(1) scanner readiness upward to `frame/mod.rs`.                                  | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` zero-padding layouts locked statically in Block 4 `A.1`.                               | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: `FrameScanFlightCard` & `FrameScanProofSheet` ([STD]) ]-------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: 12B Flight Card & 16B Proof Sheet PODs ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `frame::scan`.
 *
 * # Fields
 * - `baton_bit`: Disjoint leaf baton (`FRAME_SCAN_BATON_BIT == 0x02`).
 * - `interface_rev`: Locked Rev-5 ABI pin (`5`).
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `lower_types_sealed` / `reserved`: Downward `FRAME_TYPES_SEALED` (`1`) & zero tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0504 | Tryte5 243/0xF3 Halt]`: Refuses `0x02` commit on ABI or audit drift.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct FrameScanFlightCard {                                                                                     // | || [O.4] FC_DEF    ||
    /**
     * Disjoint leaf baton bit (`FRAME_SCAN_BATON_BIT == 0x02`).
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
     * Downward `FRAME_TYPES_SEALED` witness (`1` when sealed).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub lower_types_sealed: u8,                                                                                      // | || [POD] LOWER     ||
    /**
     * Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized in `frame::scan`.
 *
 * # Fields
 * - `earned_baton`: Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
 * - `criteria_mask`: 4-bit section pass mask (`0x000F` full pass).
 * - `escalation_code`: Zero when clean, else `504` (`DIAG_OMNI_FRAME_SELF_AUDIT_HALT`).
 * - `sec1_verify..sec4_emerge`: Section 1..4 verdicts (`+1/0/-1/-2`).
 * - `validity` / `soundness` / `t4_verdict` / `reserved`: Formal proof summary and zero pad.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `16` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0504 | Tryte5 243/0xF3 Halt]`: Non-zero `escalation_code = 504`.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct FrameScanProofSheet {                                                                                     // | || [O.4] PS_DEF    ||
    /**
     * Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Section 1..Section 4 (`0x000F` full pass).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else `504` (`DIAG_OMNI_FRAME_SELF_AUDIT_HALT`).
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
// ||   : For Everyday Builders: Walks `.frame` blueprints verifying every timber beam, section divider, and left post. : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Implements `detect_frame_beam_cols_raw` & `scan_frame_content` purely in O(N).   : || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Wing-7C leaf (`0x02`) downward over `frame::types` (`0x01`).  : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | .frame Beam & Section Scanner             | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Width Probe | [B.2] Beam Scanner | [B.3] Status Gate | [B.4] Contract         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION ]---------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Width Probe     : `detect_frame_beam_cols_raw` detecting 80/140/143 pre-hygiene width.       | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Beam Scanner    : `scan_frame_content` scanning beams, section headers, posts & python lock. | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Status Gate     : `eval_frame_scan_status` mapping ABI rev & audit onto `FrameLeafStatus`.   | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Aud WHY     : Zero-`#[test]` Body boundary + `@body_contract` handoff to Block 4.        | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Pre-Hygiene Raw Frame Beam-Width Detector | Z=0 WIDTH_PROBE ]---------------------------------+ || [B.1] PROBE     ||
// || | DOC: WHAT - Probes raw `.frame` leading bytes to select `vault_cols`, `140`, or `frame_beam_cols` before hygiene| || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Allows 143-col Option A `.frame` files to pass common line-width hygiene without false overflows.   | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Prefix checks against `expected_frame_beam_cols` and `expected_frame_pillar_beam_cols`.             | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `detect_frame_beam_cols_raw` Pre-Hygiene Width Probe ([MIN/REQ]) ]--------------------------------- | || [B.1.1] PROBE   ||
// || | - - [ Group B.1.1.a: `detect_frame_beam_cols_raw` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Detects target `.frame` beam width from leading raw bytes prior to common hygiene checks.
 *
 * # Arguments
 * - `raw`: Raw `.frame` byte slice.
 * - `rules`: Active [`RuleSet`] providing `vault_cols` and `frame_beam_cols`.
 *
 * # Returns
 * Active beam width (`rules.vault_cols`, `LEGACY_VAULT_COLS`, or `rules.frame_beam_cols.max(8)`).
 *
 * # Panics & Invariants
 * Pure read-only prefix comparison; never panics on empty buffers.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0501 | Tryte5 249/0xF9 TrapBounds]`: Sets line-width limit for wide Option A frames.
 */                                                                                                                  // | || [B.1] DOC_DET   ||
#[must_use]                                                                                                          // | || [B.1] MU_DET    ||
pub fn detect_frame_beam_cols_raw(raw: &[u8], rules: &RuleSet) -> usize {                                            // | || [B.1] FN_DET    ||
    let vault_cap = expected_frame_beam_cols(rules.vault_cols);                                                      // | || [B.1] DET_VC    ||
    let vault_p = expected_frame_pillar_beam_cols(rules.vault_cols);                                                 // | || [B.1] DET_VP    ||
    let leg_cap = expected_frame_beam_cols(LEGACY_VAULT_COLS);                                                       // | || [B.1] DET_LC    ||
    let leg_p = expected_frame_pillar_beam_cols(LEGACY_VAULT_COLS);                                                  // | || [B.1] DET_LP    ||
    let base_beam = rules.frame_beam_cols.max(8);                                                                    // | || [B.1] DET_BB    ||
    if raw.starts_with(vault_cap.as_bytes()) || raw.starts_with(vault_p.as_bytes()) {                                // | || [B.1] DET_C1    ||
        rules.vault_cols                                                                                             // | || [B.1] DET_R1    ||
    } else if raw.starts_with(leg_cap.as_bytes()) || raw.starts_with(leg_p.as_bytes()) {                             // | || [B.1] DET_C2    ||
        LEGACY_VAULT_COLS                                                                                            // | || [B.1] DET_R2    ||
    } else {                                                                                                         // | || [B.1] DET_EL    ||
        base_beam                                                                                                  // ==| || [B.1] DET_R3    ||
    }                                                                                                                // | || [B.1] DET_END   ||
}                                                                                                                    // | || [B.1] FN_DETE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Single-Pass Timber Beam, Section & Lock Scanner | Z=0 SCANNER ]-----------------------------+ || [B.2] SCANNER   ||
// || | DOC: WHAT - Scans `.frame` lines for horizontal beams, `+==[ section ]==+` titles, left `|` posts & python lock.| || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Populates `FrameScanOutcome` purely without coupling to `CheckReport` or Rung-6 reporting.          | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Single O(N) pass classifying width class and recording 1-based beam, post, and python faults.       | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `scan_frame_content` Pure Beam & Section Scanner ([MIN/REQ]) ]------------------------------------- | || [B.2.1] SCAN    ||
// || | - - [ Group B.2.1.a: `scan_frame_content` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * Scans `.frame` lines in O(N) to collect beam, section, timber-post, and `python_allowed` hits.
 *
 * # Arguments
 * - `lines`: Slice of UTF-8 lines split from a `.frame` file.
 * - `rules`: Active [`RuleSet`] supplying `vault_cols` and `frame_beam_cols`.
 *
 * # Returns
 * Populated [`FrameScanOutcome`] with detected beam style, section counts, and fault vectors.
 *
 * # Panics & Invariants
 * Pure read-only line pass; gracefully handles empty slices without panicking.
 *
 * # Diagnostic & DAR Codes
 * - `beam_issues` / `post_issues` feed `[E-OMNI-0501 | Tryte5 249/0xF9 TrapBounds]`.
 * - `python_issues` / `has_shebang` feed `[E-OMNI-0503 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [B.2] DOC_SC    ||
#[must_use]                                                                                                          // | || [B.2] MU_SC     ||
pub fn scan_frame_content(lines: &[&str], rules: &RuleSet) -> FrameScanOutcome {                                     // | || [B.2] FN_SC     ||
    if lines.is_empty() { return FrameScanOutcome::default(); }                                                      // | || [B.2] SC_EMP    ||
    let base_beam = rules.frame_beam_cols.max(8);                                                                    // | || [B.2] SC_BB     ||
    let (beam_style, beam_cols) = if is_valid_frame_outer_beam(lines[0], rules.vault_cols) {                         // | || [B.2] SC_C1     ||
        (FrameBeamStyle::Sovereign143, rules.vault_cols)                                                             // | || [B.2] SC_S1     ||
    } else if is_valid_frame_outer_beam(lines[0], LEGACY_VAULT_COLS) {                                               // | || [B.2] SC_C2     ||
        (FrameBeamStyle::Legacy140, LEGACY_VAULT_COLS)                                                               // | || [B.2] SC_S2     ||
    } else {                                                                                                         // | || [B.2] SC_EL     ||
        (FrameBeamStyle::Classic80, base_beam)                                                                       // | || [B.2] SC_S3     ||
    };                                                                                                               // | || [B.2] SC_SE     ||
    let mut out = FrameScanOutcome {                                                                                 // | || [B.2] SC_O0     ||
        beam_style, beam_cols, line_count: lines.len(),                                                              // | || [B.2] SC_O1     ||
        has_shebang: lines[0].starts_with("#!"), ..Default::default()                                                // | || [B.2] SC_O2     ||
    };                                                                                                               // | || [B.2] SC_OE     ||
    let mut in_track_sec = false;                                                                                    // | || [B.2] SC_IT     ||
    for (idx, line) in lines.iter().enumerate() {                                                                    // | || [B.2] SC_LP     ||
        let line_no = idx + 1;                                                                                       // | || [B.2] SC_LN     ||
        let trimmed = line.trim();                                                                                   // | || [B.2] SC_TR     ||
        if trimmed.starts_with("+==") || trimmed.starts_with("+--") {                                                // | || [B.2] SC_BM0    ||
            if line.len() != beam_cols || !line.ends_with('+') {                                                     // | || [B.2] SC_BM1    ||
                let len = line.len();                                                                                // | || [B.2] SC_BM2    ||
                out.beam_issues.push((                                                                               // | || [B.2] SC_BM3    ||
                    line_no,                                                                                         // | || [B.2] SC_BM4    ||
                    format!("Frame beam misaligned: len {len} != {beam_cols} cols or missing '+'"),                  // | || [B.2] SC_BM5    ||
                ));                                                                                                  // | || [B.2] SC_BM6    ||
            }                                                                                                        // | || [B.2] SC_BM7    ||
            if let Some(rest) = trimmed.strip_prefix("+==[") {                                                       // | || [B.2] SC_HD0    ||
                match rest.find(']') {                                                                               // | || [B.2] SC_HD1    ||
                    Some(end) if !rest[..end].trim().is_empty() => {                                                 // | || [B.2] SC_HD2    ||
                        let sec = rest[..end].trim();                                                                // | || [B.2] SC_HD3    ||
                        out.section_count += 1;                                                                      // | || [B.2] SC_HD4    ||
                        in_track_sec = sec == "track";                                                               // | || [B.2] SC_HD5    ||
                        if sec == "audit" || sec.starts_with("audit.") { out.has_audit_sec = true; }                 // | || [B.2] SC_HD6    ||
                        if sec == "closing" || sec.starts_with("closing.") {                                         // | || [B.2] SC_HD7    ||
                            out.has_closing_sec = true;                                                              // | || [B.2] SC_HD8    ||
                        }                                                                                            // | || [B.2] SC_HD9    ||
                    }                                                                                                // | || [B.2] SC_HD10   ||
                    _ => out.beam_issues.push((                                                                      // | || [B.2] SC_HD11   ||
                        line_no,                                                                                     // | || [B.2] SC_HD12   ||
                        "Malformed `.frame` section beam (`+==[ name ]===+` expected)".into(),                       // | || [B.2] SC_HD13   ||
                    )),                                                                                              // | || [B.2] SC_HD14   ||
                }                                                                                                    // | || [B.2] SC_HDE    ||
            } else { in_track_sec = false; }                                                                         // | || [B.2] SC_NTR    ||
            continue;                                                                                                // | || [B.2] SC_CNT    ||
        }                                                                                                            // | || [B.2] SC_BME    ||
        if !line.starts_with('|') {                                                                                  // | || [B.2] SC_P0     ||
            out.post_issues.push((                                                                                   // | || [B.2] SC_P1     ||
                line_no, "Frame interior row missing left timber post '|' at col 1".into(),                          // | || [B.2] SC_P2     ||
            ));                                                                                                      // | || [B.2] SC_P3     ||
        }                                                                                                            // | || [B.2] SC_PE     ||
        if in_track_sec                                                                                              // | || [B.2] SC_PY0    ||
            && let Some(body) = line.strip_prefix('|')                                                               // | || [B.2] SC_PY1    ||
            && let Some(pos) = body.find("python_allowed")                                                           // | || [B.2] SC_PY2    ||
        {                                                                                                            // | || [B.2] SC_PY3    ||
            let tail = &body[pos..];                                                                                 // | || [B.2] SC_PY4    ||
            if tail.contains(":= false") || tail.contains(":=false") {                                               // | || [B.2] SC_PY5    ||
                out.saw_python_false = true;                                                                         // | || [B.2] SC_PY6    ||
            } else {                                                                                                 // | || [B.2] SC_PY7    ||
                out.python_issues.push((                                                                             // | || [B.2] SC_PY8    ||
                    line_no, "track.frame must keep `python_allowed := false`".into(),                               // | || [B.2] SC_PY9    ||
                ));                                                                                                  // | || [B.2] SC_PY10   ||
            }                                                                                                        // | || [B.2] SC_PY11   ||
        }                                                                                                            // | || [B.2] SC_PYE    ||
    }                                                                                                                // | || [B.2] SC_ELP    ||
    out                                                                                                            // ==| || [B.2] SC_RET    ||
}                                                                                                                    // | || [B.2] FN_SCE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Scanner Status Evaluator | Z=0 GATE ]-----------------------------------------+ || [B.3] GATE      ||
// || | DOC: WHAT - Evaluates Rev 5 and readiness into `FrameLeafStatus` (`Proceed/Rollback/Halt`).                     | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 triad gate and 16B Proof Sheet synthesis on one pure `const fn`.                    | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Checks `FRAME_TYPES_SEALED == 1`, `rev == 5`, and `ready` with zero allocation.                     | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `eval_frame_scan_status` Pure Evaluator ([MIN/REQ]) ]---------------------------------------------- | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_frame_scan_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Evaluates [`FrameLeafStatus`] for `frame::scan` from ABI revision and readiness flag.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 * - `ready`: `true` when `frame_scan_self_audit()` passed all checks.
 *
 * # Returns
 * - [`FrameLeafStatus::Halt`] (`-2`) if `FRAME_TYPES_SEALED != 1` or `rev != 5`.
 * - [`FrameLeafStatus::Rollback`] (`-1`) if `ready` is `false`.
 * - [`FrameLeafStatus::Proceed`] (`+1`) otherwise.
 *
 * # Panics & Invariants
 * Pure `const fn` with zero allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0504 | Tryte5 243/0xF3 Halt]`: Returned on ABI revision or lower-leaf drift.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_frame_scan_status(rev: u32, ready: bool) -> FrameLeafStatus {                                      // | || [B.3] FN_EV     ||
    if FRAME_TYPES_SEALED != 1 || rev != FRAME_SCAN_INTERFACE_REV {                                                  // | || [B.3] EV_C1     ||
        FrameLeafStatus::Halt                                                                                        // | || [B.3] EV_H      ||
    } else if !ready {                                                                                               // | || [B.3] EV_C2     ||
        FrameLeafStatus::Rollback                                                                                    // | || [B.3] EV_R      ||
    } else {                                                                                                         // | || [B.3] EV_C3     ||
        FrameLeafStatus::Proceed                                                                                   // ==| || [B.3] EV_P      ||
    }                                                                                                                // | || [B.3] EV_END    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - + || [B.4] CONTRACT  ||
// ||   : For Everyday Builders: Measures every `.frame` beam, section header, and left post without changing files.    : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Separates `detect_frame_beam_cols_raw` & `scan_frame_content` cleanly.           : || [B.4] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Pure `rust_body.lib` Wing-7C leaf (`subsystems=3`, zero tests).         : || [B.4] ENGINE    ||
// ||   : @body_contract class=rust_body.lib | subsystems=3 | zero_deps=true | zero_unsafe=true | no_leak=true          : || [B.4] CONTR_1   ||
// ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=3 | groups=3                                : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | `frame::scan` QA        | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Calipers | [A.2] Self-Audit | [A.3] Triad | [A.4] Tests | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX (class=rust_audit.lib | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ATRIUM ]-------------------+ || [MIN/REQ] A.0   ||
// || | - [A.1] [VERIFY]   Calipers    : Compile-time pins for `FRAME_TYPES_SEALED`, Rev 5, `0x02` & POD ABI sizes.     | || [A.0] STEP_1    ||
// || | - [A.2] [VALIDATE] Self-Audit  : `frame_scan_self_audit` checking clean sample, beam width & `python_allowed`.  | || [A.0] STEP_2    ||
// || | - [A.3] [TRIAD]    Triad Gate  : `frame_scan_triad_gate` & O(1) `DAR_MAP` for `frame::scan`.                    | || [A.0] STEP_3    ||
// || | - [A.4] [UNIT]     Unit Suite  : Four-Section inline tests proving width probe, post checks & `0x02` commit.    | || [A.0] STEP_4    ||
// || | - [A.5] [PROOF]    Proof Sheet : 1x executable `frame_scan_proof_sheet` synthesizing 16B Proof Sheet (`0x02`).  | || [A.0] STEP_5    ||
// || | - [A.6] [WHY]      Contract    : Tri-Audience WHY + `@audit_contract` sealing Block 4.                          | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 VERIFY ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks `FRAME_TYPES_SEALED`, Rev 5, baton `0x02`, module ID & 1B/12B/16B POD sizes.                  | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops compilation immediately if lower types seal or POD ABI layout drifts.                         | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Six zero-cost `const _: () = assert!(...)` assertions verified before runtime.                      | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Pins & C-ABI Layout Assertions ([MIN/REQ]) ]------------------------------------------------ | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Compile-Time `frame::scan` Calipers ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(FRAME_TYPES_SEALED == 1 && FRAME_SCAN_INTERFACE_REV == 5);                                   // ==| || [A.1] REV_PIN   ||
const _: () = assert!(FRAME_SCAN_BATON_BIT == 0x02);                                                               // ==| || [A.1] BIT_PIN   ||
const _: () = assert!(!FRAME_SCAN_MODULE_ID.is_empty());                                                           // ==| || [A.1] ID_PIN    ||
const _: () = assert!(core::mem::size_of::<FrameLeafStatus>() == 1);                                               // ==| || [A.1] ENM_PIN   ||
const _: () = assert!(core::mem::size_of::<FrameScanFlightCard>() == 12);                                          // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<FrameScanProofSheet>() == 16);                                          // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (In-Memory Scanner Self-Audit) | Z=0 VALIDATE ]----------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies `scan_frame_content` passes clean sample & catches broken posts and `python_allowed`.      | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures beam/section scanner math stays sound before `frame::verify` emits DAR tickets.             | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure read-only in-memory probe returning `Ok(())` or static `[E-OMNI-0504]` error string.           | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive `frame_scan_self_audit` Probe ([MIN/REQ]) ]---------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `frame_scan_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Executes O(1) pure in-memory preflight checks over `frame::scan` beam and lock scanners.
 *
 * # Arguments
 * None (evaluates synthetic 80-col `track.frame` probes in memory with zero disk I/O).
 *
 * # Returns
 * `Ok(())` when clean sample passes and `python_allowed := true` / missing post populate faults.
 *
 * # Errors
 * Returns a static `[E-OMNI-0504]` diagnostic string if any scanner invariant drifts.
 *
 * # Panics & Invariants
 * Pure in-memory validation; never panics or touches disk.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0504 | Tryte5 243/0xF3 Halt]`: Emitted on any scanner self-audit failure.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn frame_scan_self_audit() -> Result<(), &'static str> {                                                         // | || [A.2] FN_SA     ||
    let rules = RuleSet::builtin_rev5();                                                                             // | || [A.2] SA_RL     ||
    let ok = super::types::sample_valid_frame();                                                                     // | || [A.2] SA_OKS    ||
    let ok_lns: Vec<&str> = ok.lines().collect();                                                                    // | || [A.2] SA_OKL    ||
    let out = scan_frame_content(&ok_lns, &rules);                                                                   // | || [A.2] SA_OUT    ||
    if !out.is_clean() || !out.has_audit_sec || !out.has_closing_sec || !out.saw_python_false {                      // | || [A.2] SA_C1     ||
        return Err("[E-OMNI-0504] frame::scan self-audit failed: clean track.frame rejected");                       // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_C1E    ||
    let bad_py = ok.replacen("python_allowed := false", "python_allowed := true", 1);                                // | || [A.2] SA_BP     ||
    let bad_lns: Vec<&str> = bad_py.lines().collect();                                                               // | || [A.2] SA_BL     ||
    if scan_frame_content(&bad_lns, &rules).python_issues.is_empty() {                                               // | || [A.2] SA_C2     ||
        return Err("[E-OMNI-0504] frame::scan self-audit failed: python_allowed := true escaped");                   // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_C2E    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate & Tryte5 DAR Ledger | Z=0 TRIAD ]----------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `frame_scan_triad_gate(rev)` and pins `DAR_MAP` for `frame::scan`.                             | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) on revision drift or self-audit fault before releasing `0x02`.                | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `frame_scan_self_audit()` then `eval_frame_scan_status(rev, true)`.                           | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `frame_scan_triad_gate` & O(1) DAR Fault Map ([STD]) ]--------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `frame_scan_triad_gate` & O(1) `DAR_MAP` ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
// || | DAR_MAP  : A.1=O.3_pins_12B@R20 | A.2=scan_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5              | || [A.3] DAR_MAP   ||
/**
 * Runs the Wing-7C `frame::scan` Signal Triad gate for revision `rev`.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 *
 * # Returns
 * [`FrameLeafStatus::Proceed`] when self-audit passes at Rev 5, else [`FrameLeafStatus::Halt`].
 *
 * # Panics & Invariants
 * Fails closed on any self-audit failure or revision mismatch; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0504 | Tryte5 243/0xF3 Halt]`: Returned whenever self-audit or revision fails.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn frame_scan_triad_gate(rev: u32) -> FrameLeafStatus {                                                          // | || [A.3] FN_TG     ||
    if frame_scan_self_audit().is_err() { return FrameLeafStatus::Halt; }                                            // | || [A.3] TG_SA     ||
    eval_frame_scan_status(rev, true)                                                                              // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [UNIT] Section 4 - Four-Section Inline Unit Tests | Z=0 UNIT_TESTS ]-----------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Verifies pre-hygiene width detection, post/beam breaks, empty safety & `0x02` commit.               | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Wing-7C `frame::scan` stays deterministic under `cargo test --lib`.                        | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]` with zero test leakage outside Block 4.                      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section `frame::scan` Unit Suite ([STD]) ]---------------------------------------------------- | || [A.4.1] SUITE   ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    /**
     * Section 1 (`Always Pass`) inline test verifying Option A 143-col & 80-col width probes.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when 143-col split-pillar and 80-col frames classify cleanly.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` on width-probe drift.
     *
     * # Diagnostic & DAR Codes
     * Confirms clean `+1:PROCEED` beam width detection.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_frame_scan_sec1_always_pass_width_probe() {                                                              // | || [A.4] T1_FN     ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T1_RL     ||
        let p143 = expected_frame_pillar_beam_cols(143);                                                             // | || [A.4] T1_P      ||
        assert_eq!(detect_frame_beam_cols_raw(p143.as_bytes(), &rules), 143);                                        // | || [A.4] T1_A1     ||
        let smp = super::super::types::sample_valid_frame();                                                         // | || [A.4] T1_SM     ||
        assert_eq!(detect_frame_beam_cols_raw(smp.as_bytes(), &rules), 80);                                          // | || [A.4] T1_A2     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test verifying missing left post & malformed section beam.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when missing `|` populates `post_issues` and bad `+==[` populates `beam_issues`.
     *
     * # Panics & Invariants
     * Panics via `assert!` if scanner faults leak.
     *
     * # Diagnostic & DAR Codes
     * Exercises `E-OMNI-0501` beam/post observation paths.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_frame_scan_sec2_never_fail_post_and_section_beam() {                                                     // | || [A.4] T2_FN     ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T2_RL     ||
        let np = super::super::types::sample_valid_frame().replacen("|   id", "    id", 1);                          // | || [A.4] T2_NP     ||
        let l1: Vec<&str> = np.lines().collect();                                                                    // | || [A.4] T2_L1     ||
        assert!(!scan_frame_content(&l1, &rules).post_issues.is_empty());                                            // | || [A.4] T2_A1     ||
        let mb = super::super::types::sample_valid_frame().replacen("+==[ track ]", "+==[  ]", 1);                   // | || [A.4] T2_MB     ||
        let l2: Vec<&str> = mb.lines().collect();                                                                    // | || [A.4] T2_L2     ||
        assert!(!scan_frame_content(&l2, &rules).beam_issues.is_empty());                                            // | || [A.4] T2_A2     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test verifying empty slice safety & triad gate.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when empty slice returns `line_count == 0` and triad gate returns `Proceed`.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` on invariant drift.
     *
     * # Diagnostic & DAR Codes
     * Locks non-panicking boundary guards across `scan_frame_content`.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_frame_scan_sec3_invariants_empty_and_triad() {                                                           // | || [A.4] T3_FN     ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T3_RL     ||
        assert_eq!(scan_frame_content(&[], &rules).line_count, 0);                                                   // | || [A.4] T3_A1     ||
        assert_eq!(frame_scan_triad_gate(5), FrameLeafStatus::Proceed);                                              // | || [A.4] T3_A2     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying 16B Proof Sheet, Flight Card & `0x02` commit.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `frame_scan_proof_sheet` packs `0x02` and `commit_frame_scan_baton` succeeds.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on proof or commit law regression.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x02` release without `[E-OMNI-0504 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_frame_scan_sec4_emergence_proof_sheet_and_commit() {                                                     // | || [A.4] T4_FN     ||
        let ps = frame_scan_proof_sheet();                                                                           // | || [A.4] T4_PS     ||
        let card = frame_scan_flight_card();                                                                         // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_frame_scan_ready());                                                                              // | || [A.4] T4_RD     ||
        assert_eq!(commit_frame_scan_baton(&card), Ok(FRAME_SCAN_BATON_BIT));                                        // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `FrameScanProofSheet` evaluating Sec 1..Sec 4 once (`1x`) -> `0x02`.                | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `frame/mod.rs` verify `frame::scan` in O(1) cleanly.                                           | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `frame_scan_flight_card` and `is_frame_scan_ready`.                          | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `frame_scan_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `frame::scan` criteria once (`1x`) and synthesizes a 16-byte
 * [`FrameScanProofSheet`].
 *
 * # Arguments
 * None (evaluates compiled static pins and [`frame_scan_self_audit`] in a single pass).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`FrameScanProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x02` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 504` (`[E-OMNI-0504 | Tryte5 243/0xF3 Halt]`) on failure.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn frame_scan_proof_sheet() -> FrameScanProofSheet {                                                             // | || [A.5] FN_PS     ||
    let s1: i8 = if FRAME_TYPES_SEALED == 1 && FRAME_SCAN_INTERFACE_REV == 5 { 1 } else { -2 };                      // | || [A.5] PS_S1     ||
    let s2: i8 = if frame_scan_self_audit().is_ok() { 1 } else { -2 };                                               // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 {                                                                                        // | || [A.5] PS_S3A    ||
        eval_frame_scan_status(FRAME_SCAN_INTERFACE_REV, true) as i8                                                 // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3E    ||
    let s4: i8 = if s1 == 1 && s2 == 1 && FRAME_SCAN_SEALED == 1 { s3 } else { -2 };                                 // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let validity: i8 = if s1 == 1 && s2 == 1 { 1 } else { -2 };                                                      // | || [A.5] PS_VAL    ||
    let soundness: i8 = if t4 >= 1 { 1 } else if t4 == 0 { 0 } else { -1 };                                          // | || [A.5] PS_SND    ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if s1 >= 0 { mask |= 0x0001; }                                                                                   // | || [A.5] PS_M1     ||
    if s2 >= 0 { mask |= 0x0002; }                                                                                   // | || [A.5] PS_M2     ||
    if s3 >= 0 { mask |= 0x0004; }                                                                                   // | || [A.5] PS_M3     ||
    if s4 >= 0 { mask |= 0x0008; }                                                                                   // | || [A.5] PS_M4     ||
    let esc: u16 = if t4 < 0 { 504 } else { 0 };                                                                     // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_E0     ||
        (FRAME_SCAN_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                             // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    FrameScanProofSheet {                                                                                            // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RET    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms `.frame` beam and section scanning catches breaks before policy runs.         : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks 12B/16B POD sizes, beam/post tests & `0x02` Proof Sheet synthesis cleanly. : || [A.6] INTERMED  ||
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
// || | - [C.1] [PLAY]    : `FRAME_SCAN_SEALED = 1` & 1x `is_frame_scan_ready()` readiness probe.                       | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] : Double-Rail CPI-SI projector (`project_frame_scan_rail`) & Tryte5 trunk mapper.             | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  : 1x `frame_scan_flight_card()` packing Block 4 A.5 Proof Sheet into 12B stack POD.           | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  : Pure `const fn` `can_commit_frame_scan` & `commit_frame_scan_baton` (`0x02`).               | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] : Tri-Audience WHY, 4 witness states, `@closing_contract` & `@scripture_third_key`.           | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] Leaf Readiness Seal & Health Handshake | Z=0 PLAY ]---------------------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Publishes `FRAME_SCAN_SEALED = 1` and 1x Proof-bound `is_frame_scan_ready()`.                       | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Lets `frame::verify` and `frame/mod.rs` confirm leaf `0x02` readiness in O(1).                      | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `frame_scan_proof_sheet().earned_baton != 0`.                                             | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `FRAME_SCAN_SEALED` & `is_frame_scan_ready` ([MIN/REQ]) ]------------------------------------------ | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: Leaf `0x02` Seal & Readiness Probe ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Compile-time seal pin attesting Wing-7C `frame::scan` Option A `5/5 +1:STANDARD` alignment.
 *
 * # Value & Invariants
 * Fixed to `1u8`; checked statically by `frame::verify` and `frame/mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0504 | Tryte5 243/0xF3 Halt]`: Unset seal halts downstream compilation.
 */                                                                                                                  // | || [C.1] DOC_SL    ||
pub const FRAME_SCAN_SEALED: u8 = 1;                                                                               // ==| || [SEAL] SCAN=1   ||
/**
 * Returns `true` when `frame::scan` synthesizes a non-zero earned baton in its 16B Proof Sheet.
 *
 * # Arguments
 * None (evaluates [`frame_scan_proof_sheet`] once).
 *
 * # Returns
 * `true` on clean `+1:PROCEED` baton release, else `false`.
 *
 * # Panics & Invariants
 * Pure read-only readiness probe; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0504 | Tryte5 243/0xF3 Halt]`: Returns `false` if any self-audit check fails.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_frame_scan_ready() -> bool {                                                                               // | || [C.1] FN_RDY    ||
    frame_scan_proof_sheet().earned_baton != 0                                                                     // ==| || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail CPI-SI & Tryte5 Trunk Projectors | Z=0 PROJECT ]---------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `FrameScanFlightCard` into Double-Rail CPI-SI string & `Tryte5Trunk` sentinel.             | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps safe-stop quad-state diagnostics uniform across Wing-7C leaves.                               | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` match over `(macro_cpi, micro_si)`.                                                 | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: `project_frame_scan_rail` & `project_frame_scan_trunk` ([STD]) ]----------------------------------- | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: Double-Rail String & Tryte5 Trunk Mapping ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects a [`FrameScanFlightCard`] onto its Double-Rail CPI-SI status string.
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`FrameScanFlightCard`] to project.
 *
 * # Returns
 * Static posture string (`"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"CLEAR:ROLLBACK"`, or `"HALT:HALT"`).
 *
 * # Panics & Invariants
 * Pure `const fn` with zero allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps `[E-OMNI-0504]` halts strictly onto `"HALT:HALT"`.
 */                                                                                                                  // | || [C.2] DOC_PR    ||
#[must_use]                                                                                                          // | || [C.2] MU_PR     ||
pub const fn project_frame_scan_rail(card: &FrameScanFlightCard) -> &'static str {                                   // | || [C.2] FN_PR     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] PR_M0     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] PR_P1     ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] PR_0      ||
        (1, -1) => "CLEAR:ROLLBACK",                                                                                 // | || [C.2] PR_N1     ||
        _ => "HALT:HALT",                                                                                            // | || [C.2] PR_HL     ||
    }                                                                                                              // ==| || [C.2] PR_END    ||
}                                                                                                                    // | || [C.2] FN_PRE    ||
/**
 * Maps a [`FrameScanFlightCard`] onto its Tryte5 sentinel trunk (`Proceed/Await/Rollback/Halt`).
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`FrameScanFlightCard`] to classify.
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
pub const fn project_frame_scan_trunk(card: &FrameScanFlightCard) -> crate::error::Tryte5Trunk {                     // | || [C.2] FN_PT     ||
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
// || | DOC: WHAT - Synthesizes 12B `FrameScanFlightCard` consuming Block 4 A.5 Proof Sheet once (`1x`).                | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Prevents redundant self-audit cascades by binding Block 5 directly to A.5 Proof Sheet truth.        | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reads `ps.validity` and `ps.t4_verdict` into stack-only C-ABI fields.                               | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: `frame_scan_flight_card` Proof-Bound Constructor ([MIN/REQ]) ]------------------------------------- | || [C.3.1] CARD    ||
// || | - - [ Group C.3.1.a: `frame_scan_flight_card` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Synthesizes a 12-byte [`FrameScanFlightCard`] bound directly to Block 4 A.5 Proof Sheet truth.
 *
 * # Arguments
 * None (consumes [`frame_scan_proof_sheet`] in a single pass).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`FrameScanFlightCard`] reflecting live leaf readiness.
 *
 * # Panics & Invariants
 * Stack-only zero-heap constructor; never panics.
 *
 * # Diagnostic & DAR Codes
 * Sets `macro_cpi = -2` whenever Proof Sheet validity fails (`E-OMNI-0504`).
 */                                                                                                                  // | || [C.3] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.3] MU_FC     ||
pub fn frame_scan_flight_card() -> FrameScanFlightCard {                                                             // | || [C.3] FN_FC     ||
    let ps = frame_scan_proof_sheet();                                                                               // | || [C.3] FC_PS     ||
    let macro_cpi: i8 = if ps.validity > 0 { 1 } else { -2 };                                                        // | || [C.3] FC_MC     ||
    FrameScanFlightCard {                                                                                            // | || [C.3] FC_R0     ||
        baton_bit: FRAME_SCAN_BATON_BIT, interface_rev: FRAME_SCAN_INTERFACE_REV,                                    // | || [C.3] FC_R1     ||
        macro_cpi, micro_si: ps.t4_verdict, lower_types_sealed: FRAME_TYPES_SEALED, reserved: 0,                     // | || [C.3] FC_R2     ||
    }                                                                                                              // ==| || [C.3] FC_RE     ||
}                                                                                                                    // | || [C.3] FN_FCE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate (`0x02`) | Z=0 COMMIT ]------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Verifies Commit Law via `can_commit_frame_scan` & releases baton `0x02` cleanly.                    | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses forged or degraded Flight Cards fail-closed before `frame/mod.rs` accepts `0x02`.           | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` guard checking `baton_bit`, `interface_rev`, `lower_types_sealed` & rails.          | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: `can_commit_frame_scan` & `commit_frame_scan_baton` ([MIN/REQ]) ]---------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: Atomic `0x02` Leaf Commit Gate ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
/**
 * Returns `true` iff `card` satisfies Commit Law for Wing-7C `frame::scan` (`0x02`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`FrameScanFlightCard`].
 *
 * # Returns
 * `true` when `baton_bit == 0x02`, `interface_rev == 5`, `lower_types_sealed == 1`,
 * `macro_cpi == 1`, and `micro_si >= 0`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Prevents `[E-OMNI-0504]` degraded cards from committing `0x02`.
 */                                                                                                                  // | || [C.4] DOC_CC    ||
#[must_use]                                                                                                          // | || [C.4] MU_CC     ||
pub const fn can_commit_frame_scan(card: &FrameScanFlightCard) -> bool {                                             // | || [C.4] FN_CC     ||
    card.baton_bit == FRAME_SCAN_BATON_BIT                                                                           // | || [C.4] CC_1      ||
        && card.interface_rev == FRAME_SCAN_INTERFACE_REV                                                            // | || [C.4] CC_2      ||
        && card.lower_types_sealed == 1                                                                              // | || [C.4] CC_3      ||
        && card.macro_cpi == 1                                                                                       // | || [C.4] CC_4      ||
        && card.micro_si >= 0                                                                                      // ==| || [C.4] CC_5      ||
}                                                                                                                    // | || [C.4] FN_CCE    ||
/**
 * Atomically verifies [`can_commit_frame_scan`] before releasing leaf baton `0x02`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`FrameScanFlightCard`] seeking baton commit.
 *
 * # Returns
 * `Ok(FRAME_SCAN_BATON_BIT)` (`0x02`) on clean Commit Law pass.
 *
 * # Errors
 * Returns `Err("E-OMNI-0504")` whenever Commit Law refuses release.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0504 | Tryte5 243/0xF3 Halt]`: Returned on Commit Law refusal.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_frame_scan_baton(card: &FrameScanFlightCard) -> Result<u32, &'static str> {                      // | || [C.4] FN_CMT    ||
    if can_commit_frame_scan(card) { Ok(FRAME_SCAN_BATON_BIT) } else { Err("E-OMNI-0504") }                        // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes the `.frame` timber scanner cleanly so policy verification trusts it.           : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `FRAME_SCAN_SEALED`, 12B Flight Card & atomic `0x02` commit gate.      : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Wing-7C leaf port sealing `frame::scan` with 3rd witness.     : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=rust_closing_port | t4_state=+1:PROCEED                  : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4 | double_rail=true | proof_bound=true | commit_mode=pass_on | no_leak=true  : || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ witness_states=4 | audience=tri | schema_tier=standard | third_key=true                    : || [C.5] CONTR_3   ||
// ||   : @closing_contract+ subsections=4 | groups=4                                                                   : || [C.5] CONTR_4   ||
// ||   : - witness_proceed  (+1:PROCEED)  : `frame::scan` verified Sound; committing baton `0x02` cleanly.             : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Timber scanner rests calmly at equilibrium awaiting next Track wave.       : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk `Closing <-- Audit` localizes beam/post drift via DAR.        : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : ABI drift or `[E-OMNI-0504]` fault locks `0x02` promotion closed.          : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Ezekiel 5:16 (open:WEB) [C84.154[0++-0]]                                                 : || [C.5] 3RD_KEY   ||
// ||   :   "when I shall send on them the evil arrows of famine, that are for destruction, which I will send to        : || [C.5] 3RD_TXT   ||
// ||   :    destroy you: and I will increase the famine on you, and will break your staff of bread;"                   : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
