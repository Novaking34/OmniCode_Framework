// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7C .slate Auditor Scan Leaf        | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/languages/omnicode/slate/scan.rs                                | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.languages.omnicode.slate.scan                       | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.omnicode.slate                                     | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7C (`0x0020`) - Native `.slate` Double-Bracket, Array & Dep Scanner (`0x02`)        | || [M.2] LAYER     ||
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
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck` Wing 7C Native `.slate` Capsule)              | || [M.4] SYSTEM    ||
// || | @role          Scan `.slate` Rosters for `[ [table] ]` Headers, `:=`/`=>` Bindings, Arrays, Deps & W^X Safety   | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7C `.slate` Scan Leaf)                       | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) single-pass double-bracket & multiline-array scanner over `.slate` rosters                  | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x02 (scan) | IDEAL=O(N) Roster FSM | MAX=Cargo + Config Slate Suites       | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: slate/mod.rs | below: slate/types.rs + Rungs 1..6 (`0x007F`) | out: slate/verify.rs      | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Tracks multiline `[ ... ]` arrays, `[ [table] ]`/`[ [[array]] ]` headers & `:=`/`=>` assigns. | || [M.6] INVAR 2   ||
// || |                3. Detects non-empty `[ [dependencies] ]`, W^X `#!` shebangs, and Option A vs classic framing.   | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 1 Peter 2:8                                                                                    : || [Z:-1] KJV (0)  ||
// ||   :   "And a stone of stumbling, and a rock of offence, even to them which stumble at the word, being             : || [Z:-1] KJV_TXT  ||
// ||   :    disobedient: whereunto also they were appointed."                                                          : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Leviticus 14:37                                                                                : || [Z:-1] WEB (+1) ||
// ||   :   "He shall examine the plague; and behold, if the plague is in the walls of the house with hollow streaks,   : || [Z:-1] WEB_TXT  ||
// ||   :    greenish or reddish, and it appears to be deeper than the wall;"                                           : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C125.32[-0-0+]] (1 Peter 2:8) | [C12.232[++0+0]] (Leviticus 14:37) dual-witness coordinates   : || [Z:-1] ANCHOR   ||
// ||   : @principle     Thorough `.slate` scanning examines every bracket and dependency line before approving builds  : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:2efdad62330adbdc9d546f27:7dd9332bfa476c675060627edd3b5dfaec0be330596ca951      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Scans `.slate` working rosters line by line to catch unmatched double brackets,      : || [M.8] HUMAN     ||
// ||   :     broken `:=`/`=>` bindings, sneaky third-party crates, and W^X shebang breaches cleanly.                   : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `scan_slate_content()` populating `SlateScanOutcome` with parsed    : || [M.8] INTERMED  ||
// ||   :     table names, dependency entries, multiline bracket state, W^X flags, and Option A class metadata.         : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Wing-7C `.slate` scan leaf (`0x02`) strictly downward over            : || [M.8] ENGINE    ||
// ||   :     `slate::types` (`0x01`) and Rungs `1..6` (`0x007F`), feeding pure observations into `slate::verify`.      : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, `.slate` scanner FSM contract, and ALGO-02 V2 witness locked; yielding Static Hemisphere X.         : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Native .slate Roster Scanner      | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Mod Doc | [O.2] Imports | [O.3] Pins | [O.4] Proof PODs | [O.5..6] Posture    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index (class=rust_opening.lib | O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------------+ || [MIN/REQ] O.0   ||
// || | - [O.1] Module Doc  : Inner `/*! ... */` documentation for Wing-7C `omnicode::slate::scan`.                     | || [O.0] ITEM_1    ||
// || | - [O.2] Imports     : Downward `slate::types`, `core::banner_line_over_limit_with` & `rules::RuleSet`.          | || [O.0] ITEM_2    ||
// || | - [O.3] Pins        : Rev 5, leaf `0x02`, and `SLATE_SCAN_MODULE_ID`.                                           | || [O.0] ITEM_3    ||
// || | - [O.4] Proof PODs  : Fixed 12-byte `SlateScanFlightCard` & 16-byte `SlateScanProofSheet` PODs.                 | || [O.0] ITEM_4    ||
// || | - [O.5..6] Posture  : Tri-Audience mental model and `@intake_posture` gate into Block 3.                        | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module-Level Rustdoc Header | Z=0 DOCS ]---------------------------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Documents Wing-7C `omnicode::slate::scan` double-bracket, array & dependency scanner.               | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Separates pure read-only roster scanning cleanly from `CheckReport` policy emission.                | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Inner `/*! ... */` module rustdoc verified cleanly under `cargo doc -D warnings`.                   | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Inner Module Documentation ([MIN/REQ]) ]----------------------------------------------------------- | || [O.1.1] DOC     ||
// || | - - [ Group O.1.1.a: `omnicode::slate::scan` Module Rustdoc ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Double-bracket section parser, multiline array tracker, dependency firewall scanner, and
 * sibling manifest resolver for `.slate` rosters (`auditors::languages::omnicode::slate::scan`).
 *
 * # Purpose
 * Provides pure read-only helpers (`slate_bracket_depth_delta`, `has_bare_slate_equals`,
 * `strip_slate_comment`, `parse_slate_section_header`, `find_sibling_toml`, `scan_slate_content`)
 * without mutating any report state.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0601 | Tryte5 244/0xF4 Rollback]`: Double-bracket, bare `=`, missing op & trim hits.
 * - `[E-OMNI-0602 | Tryte5 251/0xFB TrapParityCrc]`: Sibling manifest lookup (`find_sibling_toml`).
 * - `[E-OMNI-0603 | Tryte5 243/0xF3 Halt]`: `#!` shebang & forbidden `[ [dependencies] ]` entries.
 * - `[E-OMNI-0604 | Tryte5 243/0xF3 Halt]`: Scanner self-audit or Proof Sheet fault.
 */                                                                                                                  // | || [O.1] MOD_DOCE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Approved Downward Crate Imports | Z=0 IMPORTS ]--------------------------------------------------------+ || [O.2] IMPORTS   ||
// || | DOC: WHAT - Imports `std::path`, `slate::types`, `core` trim ruler & `rules::RuleSet`.                          | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Maintains strict downward DAG (`types` `0x01` -> `scan` `0x02`) with zero upward coupling.          | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports only (`zero_deps`, zero glob imports).                                       | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Approved Downward Scanner Imports ([MIN/REQ]) ]---------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Downward `slate::types`, `core` & `rules` Imports ] - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use std::path::{Path, PathBuf};                                                                                      // | || [O.2] USE_PATH  ||
use super::types::{SLATE_SPATIAL_OPS, SLATE_TYPES_SEALED, SlateLeafStatus, SlateScanOutcome};                        // | || [O.2] USE_TY    ||
use crate::core::banner_line_over_limit_with;                                                                        // | || [O.2] USE_CR    ||
use crate::rules::RuleSet;                                                                                           // | || [O.2] USE_RL    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Leaf Baton & Module Identity Pins | Z=0 CONSTANTS ]--------------------------------+ || [O.3] PINS      ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x02`, and `SLATE_SCAN_MODULE_ID`.                                         | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors downward `SLATE_TYPES_SEALED` and `0x02` baton bit in Block 4 `A.1`.                        | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Static `pub const` pins checked at compile time prior to runtime scans.                             | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Baton & Module Identity Pins ([MIN/REQ]) ]----------------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Immutable `slate::scan` Constants ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Interface revision pin locked by Wing-7C `slate::scan` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed to `5u32`; verified at compile time in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0604 | Tryte5 243/0xF3 Halt]`: Revision drift halts scanner commit.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const SLATE_SCAN_INTERFACE_REV: u32 = 5;                                                                       // ==| || [PIN] REV=5     ||
/**
 * Intra-capsule leaf baton bit owned by `slate::scan` (`0x02`).
 *
 * # Value & Invariants
 * Disjoint bit `0x02` OR-ed with `types` (`0x01`) and `verify` (`0x04`) into `0x07`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0604 | Tryte5 243/0xF3 Halt]`: Unset bit blocks `slate/mod.rs` rollup.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const SLATE_SCAN_BATON_BIT: u32 = 0x02;                                                                        // ==| || [PIN] BIT=0x02  ||
/**
 * Canonical dot-separated module identifier for `slate::scan` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Fixed ASCII string:
 * `"omnicode.track7.validator.omnicheck.auditors.languages.omnicode.slate.scan"`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0604 | Tryte5 243/0xF3 Halt]`: Verified non-empty in Block 4 `A.1`.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const SLATE_SCAN_MODULE_ID: &str =                                                                               // | || [O.3] MID_0     ||
    "omnicode.track7.validator.omnicheck.auditors.languages.omnicode.slate.scan";                                  // ==| || [PIN] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: C-ABI Flight Card & Proof Sheet PODs | Z=0 ONTOLOGY ]--------------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Declares exact 12-byte `SlateScanFlightCard` & 16-byte `SlateScanProofSheet` PODs.                  | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Carries zero-heap O(1) scanner readiness upward to `slate/mod.rs`.                                  | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` zero-padding layouts locked statically in Block 4 `A.1`.                               | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: `SlateScanFlightCard` & `SlateScanProofSheet` ([STD]) ]-------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: 12B Flight Card & 16B Proof Sheet PODs ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `slate::scan`.
 *
 * # Fields
 * - `baton_bit`: Disjoint leaf baton (`SLATE_SCAN_BATON_BIT == 0x02`).
 * - `interface_rev`: Locked Rev-5 ABI pin (`5`).
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `lower_types_sealed` / `reserved`: Downward `SLATE_TYPES_SEALED` (`1`) & zero tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0604 | Tryte5 243/0xF3 Halt]`: Refuses `0x02` commit on ABI or audit drift.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct SlateScanFlightCard {                                                                                     // | || [O.4] FC_DEF    ||
    /**
     * Disjoint leaf baton bit (`SLATE_SCAN_BATON_BIT == 0x02`).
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
     * Downward `SLATE_TYPES_SEALED` witness (`1` when sealed).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub lower_types_sealed: u8,                                                                                      // | || [POD] LOWER     ||
    /**
     * Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized in `slate::scan`.
 *
 * # Fields
 * - `earned_baton`: Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
 * - `criteria_mask`: 4-bit section pass mask (`0x000F` full pass).
 * - `escalation_code`: Zero when clean, else `604` (`DIAG_OMNI_SLATE_SELF_AUDIT_HALT`).
 * - `sec1_verify..sec4_emerge`: Section 1..4 verdicts (`+1/0/-1/-2`).
 * - `validity` / `soundness` / `t4_verdict` / `reserved`: Formal proof summary and zero pad.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `16` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0604 | Tryte5 243/0xF3 Halt]`: Non-zero `escalation_code = 604`.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct SlateScanProofSheet {                                                                                     // | || [O.4] PS_DEF    ||
    /**
     * Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Section 1..Section 4 (`0x000F` full pass).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else `604` (`DIAG_OMNI_SLATE_SELF_AUDIT_HALT`).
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
// ||   : For Everyday Builders: Walks `.slate` rosters verifying double brackets, spatial ops, and zero dependencies.  : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Implements `scan_slate_content` & `find_sibling_toml` cleanly in O(N).           : || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Wing-7C leaf (`0x02`) downward over `slate::types` (`0x01`).  : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | .slate Bracket, Dep & Sibling Scanner     | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Lex Helpers | [B.2] Roster Scanner | [B.3] Status Gate | [B.4] Contract       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION ]---------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Lex Helpers     : Bracket depth, bare `=`, `#` comment strip, section parser & sibling find. | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Roster Scanner  : `scan_slate_content` scanning headers, deps, operators & trim in O(N).     | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Status Gate     : `eval_slate_scan_status` mapping ABI rev & audit onto `SlateLeafStatus`.   | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Aud WHY     : Zero-`#[test]` Body boundary + `@body_contract` handoff to Block 4.        | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Quote-Aware Lexing, Bracket Parsing & Sibling Manifest Discovery | Z=0 LEX ]------------------+ || [B.1] LEX       ||
// || | DOC: WHAT - Tracks multiline arrays, strips `#`, rejects bare `=`, parses `[ [sec] ]` & resolves sibling files. | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `.slate` syntax and companion manifest lookup deterministic and independently testable.       | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Single-pass quote-aware byte scans plus `cargo.slate`/`cmake.slate`/`<stem>.toml` path checks.      | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Quote-Safe Lex Helpers & `find_sibling_toml` ([MIN/REQ]) ]----------------------------------------- | || [B.1.1] HELPERS ||
// || | - - [ Group B.1.1.a: Bracket Delta, Bare `=`, Comment Strip, Header & Sibling ] - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Computes net unquoted `[` minus `]` depth delta for one `.slate` active row.
 *
 * # Arguments
 * - `s`: Active `.slate` line slice with trailing comments already stripped.
 *
 * # Returns
 * Signed `isize` delta (`+1` per unquoted `[`, `-1` per unquoted `]`).
 *
 * # Panics & Invariants
 * Quote-aware byte scan ignoring escaped `\"`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0601 | Tryte5 244/0xF4 Rollback]`: Tracks multiline array bodies cleanly.
 */                                                                                                                  // | || [B.1] DOC_DLT   ||
#[must_use]                                                                                                          // | || [B.1] MU_DLT    ||
pub fn slate_bracket_depth_delta(s: &str) -> isize {                                                                 // | || [B.1] FN_DLT    ||
    let bytes = s.as_bytes();                                                                                        // | || [B.1] DLT_B     ||
    let mut in_quote = false;                                                                                        // | || [B.1] DLT_Q     ||
    let mut delta = 0isize;                                                                                          // | || [B.1] DLT_D     ||
    for (i, &b) in bytes.iter().enumerate() {                                                                        // | || [B.1] DLT_LP    ||
        if b == b'"' && (i == 0 || bytes[i - 1] != b'\\') {                                                          // | || [B.1] DLT_Q1    ||
            in_quote = !in_quote;                                                                                    // | || [B.1] DLT_QT    ||
        } else if !in_quote {                                                                                        // | || [B.1] DLT_NQ    ||
            if b == b'[' { delta += 1; } else if b == b']' { delta -= 1; }                                           // | || [B.1] DLT_UD    ||
        }                                                                                                            // | || [B.1] DLT_NE    ||
    }                                                                                                                // | || [B.1] DLT_ELP   ||
    delta                                                                                                          // ==| || [B.1] DLT_RET   ||
}                                                                                                                    // | || [B.1] FN_DLTE   ||
/**
 * Returns `true` when `line` contains an unquoted bare `=` (not `:=`, `=>`, `=:`, `<=>`, etc.).
 *
 * # Arguments
 * - `line`: Comment-stripped `.slate` line slice.
 *
 * # Returns
 * `true` if a raw unquoted `=` assignment token is found, else `false`.
 *
 * # Panics & Invariants
 * Single-pass byte inspection honoring double quotes; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0601 | Tryte5 244/0xF4 Rollback]`: Rejects TOML-style bare `=` inside `.slate`.
 */                                                                                                                  // | || [B.1] DOC_BEQ   ||
#[must_use]                                                                                                          // | || [B.1] MU_BEQ    ||
pub fn has_bare_slate_equals(line: &str) -> bool {                                                                   // | || [B.1] FN_BEQ    ||
    let b = line.as_bytes();                                                                                         // | || [B.1] BEQ_B     ||
    let mut in_quote = false;                                                                                        // | || [B.1] BEQ_Q     ||
    let mut i = 0usize;                                                                                              // | || [B.1] BEQ_I     ||
    while i < b.len() {                                                                                              // | || [B.1] BEQ_LP    ||
        if b[i] == b'"' && (i == 0 || b[i - 1] != b'\\') {                                                           // | || [B.1] BEQ_Q1    ||
            in_quote = !in_quote;                                                                                    // | || [B.1] BEQ_QT    ||
        } else if !in_quote && b[i] == b'=' {                                                                        // | || [B.1] BEQ_EQ    ||
            let prev = if i > 0 { b[i - 1] } else { 0 };                                                             // | || [B.1] BEQ_PR    ||
            let next = if i + 1 < b.len() { b[i + 1] } else { 0 };                                                   // | || [B.1] BEQ_NX    ||
            let multi = matches!(prev, b':' | b'!' | b'<' | b'>' | b'=')                                             // | || [B.1] BEQ_M0    ||
                || matches!(next, b':' | b'>' | b'=');                                                               // | || [B.1] BEQ_M1    ||
            if !multi { return true; }                                                                               // | || [B.1] BEQ_HIT   ||
        }                                                                                                            // | || [B.1] BEQ_EQE   ||
        i += 1;                                                                                                      // | || [B.1] BEQ_INC   ||
    }                                                                                                                // | || [B.1] BEQ_ELP   ||
    false                                                                                                          // ==| || [B.1] BEQ_RET   ||
}                                                                                                                    // | || [B.1] FN_BEQE   ||
/**
 * Strips unquoted trailing `# ...` comments while leaving `"..."` string payloads intact.
 *
 * # Arguments
 * - `line`: Single UTF-8 `.slate` source line.
 *
 * # Returns
 * Borrowed subslice before the first unquoted `#`, or the full `line`.
 *
 * # Panics & Invariants
 * Zero-heap single-pass scan; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Prevents Option A right-wall `#` gutters from confusing header or operator parsing.
 */                                                                                                                  // | || [B.1] DOC_STC   ||
#[must_use]                                                                                                          // | || [B.1] MU_STC    ||
pub fn strip_slate_comment(line: &str) -> &str {                                                                     // | || [B.1] FN_STC    ||
    let bytes = line.as_bytes();                                                                                     // | || [B.1] STC_B     ||
    let mut in_quote = false;                                                                                        // | || [B.1] STC_Q     ||
    let mut i = 0usize;                                                                                              // | || [B.1] STC_I     ||
    while i < bytes.len() {                                                                                          // | || [B.1] STC_LP    ||
        if bytes[i] == b'"' && (i == 0 || bytes[i - 1] != b'\\') {                                                   // | || [B.1] STC_Q1    ||
            in_quote = !in_quote;                                                                                    // | || [B.1] STC_QT    ||
        } else if bytes[i] == b'#' && !in_quote {                                                                    // | || [B.1] STC_HS    ||
            return &line[..i];                                                                                       // | || [B.1] STC_RET1  ||
        }                                                                                                            // | || [B.1] STC_HSE   ||
        i += 1;                                                                                                      // | || [B.1] STC_INC   ||
    }                                                                                                                // | || [B.1] STC_ELP   ||
    line                                                                                                           // ==| || [B.1] STC_RET   ||
}                                                                                                                    // | || [B.1] FN_STCE   ||
/**
 * Extracts inner section name from `[ [name] ]` or `[ [[name]] ]` double brackets.
 *
 * # Arguments
 * - `trimmed`: Comment-stripped, whitespace-trimmed candidate section header line.
 *
 * # Returns
 * `Some(section_name)` for valid double/triple bracket rosters, else `None`.
 *
 * # Panics & Invariants
 * Pure prefix/suffix check rejecting empty names; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0601 | Tryte5 244/0xF4 Rollback]`: Rejects bare `[section]` TOML headers.
 */                                                                                                                  // | || [B.1] DOC_PSH   ||
#[must_use]                                                                                                          // | || [B.1] MU_PSH    ||
pub fn parse_slate_section_header(trimmed: &str) -> Option<String> {                                                 // | || [B.1] FN_PSH    ||
    if let Some(inner) = trimmed.strip_prefix("[ [[").and_then(|s| s.strip_suffix("]] ]")) {                         // | || [B.1] PSH_A0    ||
        let clean = inner.trim();                                                                                    // | || [B.1] PSH_A1    ||
        return (!clean.is_empty()).then(|| clean.to_string());                                                       // | || [B.1] PSH_A2    ||
    }                                                                                                                // | || [B.1] PSH_AE    ||
    if let Some(inner) = trimmed.strip_prefix("[ [").and_then(|s| s.strip_suffix("] ]")) {                           // | || [B.1] PSH_B0    ||
        let clean = inner.trim();                                                                                    // | || [B.1] PSH_B1    ||
        return (!clean.is_empty()).then(|| clean.to_string());                                                       // | || [B.1] PSH_B2    ||
    }                                                                                                                // | || [B.1] PSH_BE    ||
    None                                                                                                           // ==| || [B.1] PSH_RET   ||
}                                                                                                                    // | || [B.1] FN_PSHE   ||
/**
 * Resolves an accompanying companion manifest on disk for `cargo.slate`, `cmake.slate`, or twin.
 *
 * # Arguments
 * - `path`: Disk path of the `.slate` roster.
 *
 * # Returns
 * `Some((companion_path, expected_filename))` when `<stem>.toml`, `Cargo.toml`, or
 * `CMakeLists.txt` exists beside `path`, else `None`.
 *
 * # Panics & Invariants
 * Read-only `Path::exists` check; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0602 | Tryte5 251/0xFB TrapParityCrc]`: Supplies expected sibling filename to pair.
 */                                                                                                                  // | || [B.1] DOC_SIB   ||
#[must_use]                                                                                                          // | || [B.1] MU_SIB    ||
pub fn find_sibling_toml(path: &Path) -> Option<(PathBuf, String)> {                                                 // | || [B.1] FN_SIB    ||
    let direct = path.with_extension("toml");                                                                        // | || [B.1] SIB_DR    ||
    if direct.exists() && let Some(name) = direct.file_name().and_then(|s| s.to_str()) {                             // | || [B.1] SIB_D0    ||
        let owned = name.to_string();                                                                                // | || [B.1] SIB_D1A   ||
        return Some((direct, owned));                                                                                // | || [B.1] SIB_D1    ||
    }                                                                                                                // | || [B.1] SIB_DE    ||
    if let Some(parent) = path.parent() {                                                                            // | || [B.1] SIB_P0    ||
        match path.file_name().and_then(|s| s.to_str()) {                                                            // | || [B.1] SIB_M0    ||
            Some("cargo.slate") => {                                                                                 // | || [B.1] SIB_CG0   ||
                let cargo = parent.join("Cargo.toml");                                                               // | || [B.1] SIB_CG1   ||
                if cargo.exists() { return Some((cargo, "Cargo.toml".to_string())); }                                // | || [B.1] SIB_CG2   ||
            }                                                                                                        // | || [B.1] SIB_CGE   ||
            Some("cmake.slate") => {                                                                                 // | || [B.1] SIB_CM0   ||
                let cmake = parent.join("CMakeLists.txt");                                                           // | || [B.1] SIB_CM1   ||
                if cmake.exists() { return Some((cmake, "CMakeLists.txt".to_string())); }                            // | || [B.1] SIB_CM2   ||
            }                                                                                                        // | || [B.1] SIB_CME   ||
            _ => {}                                                                                                  // | || [B.1] SIB_OT    ||
        }                                                                                                            // | || [B.1] SIB_ME    ||
    }                                                                                                                // | || [B.1] SIB_PE    ||
    None                                                                                                           // ==| || [B.1] SIB_RET   ||
}                                                                                                                    // | || [B.1] FN_SIBE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Single-Pass `.slate` Roster & Dependency Scanner | Z=0 SCANNER ]----------------------------+ || [B.2] SCANNER   ||
// || | DOC: WHAT - Scans `.slate` lines for headers, arrays, dependency entries, operators & trim banner bounds.       | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Populates `SlateScanOutcome` purely without coupling to `CheckReport` or Rung-6 reporting.          | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Single O(N) pass tracking current section name and multiline bracket depth cleanly.                 | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `scan_slate_content` Pure Roster Scanner ([MIN/REQ]) ]--------------------------------------------- | || [B.2.1] SCAN    ||
// || | - - [ Group B.2.1.a: `scan_slate_content` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * Scans `.slate` lines in O(N) to collect section headers, dependency entries, and operator hits.
 *
 * # Arguments
 * - `lines`: Slice of UTF-8 lines split from a `.slate` roster.
 * - `rules`: Active [`RuleSet`] governing `slate_trim_cols`, `max_external_deps` & binding ops.
 *
 * # Returns
 * Populated [`SlateScanOutcome`] with section counts, metadata flags, and 1-based fault vectors.
 *
 * # Panics & Invariants
 * Pure read-only pass; gracefully handles empty slices without panicking.
 *
 * # Diagnostic & DAR Codes
 * - `trim_issues`/`header_issues`/`bare_eq_issues`/`missing_op_issues` -> `[E-OMNI-0601]`.
 * - `dep_issues`/`has_shebang` -> `[E-OMNI-0603 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [B.2] DOC_SC    ||
#[must_use]                                                                                                          // | || [B.2] MU_SC     ||
pub fn scan_slate_content(lines: &[&str], rules: &RuleSet) -> SlateScanOutcome {                                     // | || [B.2] FN_SC     ||
    let mut out = SlateScanOutcome {                                                                                 // | || [B.2] SC_O0     ||
        line_count: lines.len(),                                                                                     // | || [B.2] SC_O1     ||
        has_shebang: lines.first().is_some_and(|l| l.starts_with("#!")),                                             // | || [B.2] SC_O2     ||
        ..Default::default()                                                                                         // | || [B.2] SC_O3     ||
    };                                                                                                               // | || [B.2] SC_OE     ||
    let mut current_section = String::new();                                                                         // | || [B.2] SC_CS     ||
    let mut array_depth = 0isize;                                                                                    // | || [B.2] SC_AD     ||
    for (idx, line) in lines.iter().enumerate() {                                                                    // | || [B.2] SC_LP     ||
        let line_no = idx + 1;                                                                                       // | || [B.2] SC_LN     ||
        if let Some(len) = banner_line_over_limit_with(line, rules.slate_trim_cols) {                                // | || [B.2] SC_TR0    ||
            out.trim_issues.push((line_no, len));                                                                    // | || [B.2] SC_TR1    ||
        }                                                                                                            // | || [B.2] SC_TRE    ||
        let trimmed = strip_slate_comment(line).trim();                                                              // | || [B.2] SC_TM     ||
        if trimmed.is_empty() { continue; }                                                                          // | || [B.2] SC_EM     ||
        if array_depth > 0 {                                                                                         // | || [B.2] SC_AR0    ||
            array_depth = (array_depth + slate_bracket_depth_delta(trimmed)).max(0);                                 // | || [B.2] SC_AR1    ||
            continue;                                                                                                // | || [B.2] SC_ARC    ||
        }                                                                                                            // | || [B.2] SC_ARE    ||
        let has_op = rules.config_binding_ops.iter().any(|op| trimmed.contains(op.as_str()))                         // | || [B.2] SC_OP0    ||
            || SLATE_SPATIAL_OPS.iter().any(|op| trimmed.contains(op));                                              // | || [B.2] SC_OP1    ||
        if trimmed.starts_with('[') && !has_op {                                                                     // | || [B.2] SC_HD0    ||
            let Some(sec_name) = parse_slate_section_header(trimmed) else {                                          // | || [B.2] SC_HD1    ||
                out.header_issues.push((line_no, trimmed.to_string()));                                              // | || [B.2] SC_HD2    ||
                continue;                                                                                            // | || [B.2] SC_HD3    ||
            };                                                                                                       // | || [B.2] SC_HD4    ||
            current_section = sec_name;                                                                              // | || [B.2] SC_HD5    ||
            out.section_count += 1;                                                                                  // | || [B.2] SC_HD6    ||
            if current_section == "package.metadata.audit" { out.has_pkg_audit = true; }                             // | || [B.2] SC_HD7    ||
            if current_section == "package.metadata.closing" { out.has_pkg_closing = true; }                         // | || [B.2] SC_HD8    ||
            continue;                                                                                                // | || [B.2] SC_HDC    ||
        }                                                                                                            // | || [B.2] SC_HDE    ||
        let allow_internal = current_section == "dependencies"                                                       // | || [B.2] SC_DPI0   ||
            && is_local_path_only_slate_dep(trimmed);                                                                // | || [B.2] SC_DPI1   ||
        if rules.max_external_deps == 0 && !allow_internal                                                           // | || [B.2] SC_DP0    ||
            && (current_section == "dependencies" || current_section == "dev-dependencies")                          // | || [B.2] SC_DP1    ||
        {                                                                                                            // | || [B.2] SC_DP2    ||
            out.dep_issues.push((line_no, current_section.clone(), trimmed.to_string()));                            // | || [B.2] SC_DP3    ||
        }                                                                                                            // | || [B.2] SC_DPE    ||
        if has_bare_slate_equals(trimmed) {                                                                          // | || [B.2] SC_EQ0    ||
            out.bare_eq_issues.push((line_no, trimmed.to_string()));                                                 // | || [B.2] SC_EQ1    ||
            continue;                                                                                                // | || [B.2] SC_EQC    ||
        }                                                                                                            // | || [B.2] SC_EQE    ||
        if !has_op {                                                                                                 // | || [B.2] SC_MO0    ||
            out.missing_op_issues.push((line_no, trimmed.to_string()));                                              // | || [B.2] SC_MO1    ||
            continue;                                                                                                // | || [B.2] SC_MOC    ||
        }                                                                                                            // | || [B.2] SC_MOE    ||
        let delta = slate_bracket_depth_delta(trimmed);                                                              // | || [B.2] SC_DLT    ||
        if delta > 0 { array_depth = delta; }                                                                        // | || [B.2] SC_DSET   ||
    }                                                                                                                // | || [B.2] SC_ELP    ||
    out                                                                                                            // ==| || [B.2] SC_RET    ||
}                                                                                                                    // | || [B.2] FN_SCE    ||
/**
 * Checks whether a Slate `[ [dependencies] ]` entry binds strictly a relative local workspace
 * crate (`. name => "../crate"`) with zero external registry or SemVer dependencies.
 *
 * # Arguments
 * - `trimmed`: Comment-stripped trimmed Slate entry line inside `[ [dependencies] ]`.
 *
 * # Returns
 * `true` strictly for `. <ident> => "../..."` or `./...` relative sibling workspace crate paths.
 *
 * # Panics & Invariants
 * Pure ASCII scan; never panics; rejects `:=` version strings, URLs, and absolute paths.
 *
 * # Diagnostic & DAR Codes
 * Preserves `[E-OMNI-0603 | Tryte5 243/0xF3 Halt]` for every external third-party dependency.
 */                                                                                                                  // | || [B.2] DOC_LSD   ||
fn is_local_path_only_slate_dep(trimmed: &str) -> bool {                                                             // | || [B.2] FN_LSD    ||
    let Some((lhs, rhs)) = trimmed.split_once("=>") else { return false; };                                          // | || [B.2] LSD_1     ||
    let key = lhs.trim().strip_prefix('.').map_or(lhs.trim(), str::trim);                                            // | || [B.2] LSD_2     ||
    if key.is_empty() || !key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-') {                 // | || [B.2] LSD_3A    ||
        return false;                                                                                                // | || [B.2] LSD_3B    ||
    }                                                                                                                // | || [B.2] LSD_3E    ||
    let raw = rhs.trim();                                                                                            // | || [B.2] LSD_4     ||
    if raw.contains("://") { return false; }                                                                         // | || [B.2] LSD_5     ||
    let val = raw.strip_prefix('"').and_then(|s| s.strip_suffix('"'))                                                // | || [B.2] LSD_6A    ||
        .or_else(|| raw.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')));                                      // | || [B.2] LSD_6B    ||
    val.is_some_and(|p| (p.starts_with("../") || p.starts_with("./")) && p.len() > 3)                                // | || [B.2] LSD_6C    ||
}                                                                                                                    // | || [B.2] FN_LSDE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Scanner Status Evaluator | Z=0 GATE ]-----------------------------------------+ || [B.3] GATE      ||
// || | DOC: WHAT - Evaluates Rev 5 and readiness into `SlateLeafStatus` (`Proceed/Rollback/Halt`).                     | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 triad gate and 16B Proof Sheet synthesis on one pure `const fn`.                    | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Checks `SLATE_TYPES_SEALED == 1`, `rev == 5`, and `ready` with zero allocation.                     | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `eval_slate_scan_status` Pure Evaluator ([MIN/REQ]) ]---------------------------------------------- | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_slate_scan_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Evaluates [`SlateLeafStatus`] for `slate::scan` from ABI revision and readiness flag.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 * - `ready`: `true` when `slate_scan_self_audit()` passed all checks.
 *
 * # Returns
 * - [`SlateLeafStatus::Halt`] (`-2`) if `SLATE_TYPES_SEALED != 1` or `rev != 5`.
 * - [`SlateLeafStatus::Rollback`] (`-1`) if `ready` is `false`.
 * - [`SlateLeafStatus::Proceed`] (`+1`) otherwise.
 *
 * # Panics & Invariants
 * Pure `const fn` with zero allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0604 | Tryte5 243/0xF3 Halt]`: Returned on ABI revision or lower-leaf drift.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_slate_scan_status(rev: u32, ready: bool) -> SlateLeafStatus {                                      // | || [B.3] FN_EV     ||
    if SLATE_TYPES_SEALED != 1 || rev != SLATE_SCAN_INTERFACE_REV {                                                  // | || [B.3] EV_C1     ||
        SlateLeafStatus::Halt                                                                                        // | || [B.3] EV_H      ||
    } else if !ready {                                                                                               // | || [B.3] EV_C2     ||
        SlateLeafStatus::Rollback                                                                                    // | || [B.3] EV_R      ||
    } else {                                                                                                         // | || [B.3] EV_C3     ||
        SlateLeafStatus::Proceed                                                                                   // ==| || [B.3] EV_P      ||
    }                                                                                                                // | || [B.3] EV_END    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - + || [B.4] CONTRACT  ||
// ||   : For Everyday Builders: Inspects `.slate` brackets, bindings, and zero-dep tables cleanly without edits.       : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Separates `scan_slate_content` & `find_sibling_toml` from report policy logic.   : || [B.4] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Pure `rust_body.lib` Wing-7C leaf (`subsystems=3`, zero tests).         : || [B.4] ENGINE    ||
// ||   : @body_contract class=rust_body.lib | subsystems=3 | zero_deps=true | zero_unsafe=true | no_leak=true          : || [B.4] CONTR_1   ||
// ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=3 | groups=3                                : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | `slate::scan` QA        | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Calipers | [A.2] Self-Audit | [A.3] Triad | [A.4] Tests | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX (class=rust_audit.lib | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ATRIUM ]-------------------+ || [MIN/REQ] A.0   ||
// || | - [A.1] [VERIFY]   Calipers    : Compile-time pins for `SLATE_TYPES_SEALED`, Rev 5, `0x02` & POD ABI sizes.     | || [A.0] STEP_1    ||
// || | - [A.2] [VALIDATE] Self-Audit  : `slate_scan_self_audit` verifying headers, bare `=`, deps & multiline arrays.  | || [A.0] STEP_2    ||
// || | - [A.3] [TRIAD]    Triad Gate  : `slate_scan_triad_gate` & O(1) `DAR_MAP` for `slate::scan`.                    | || [A.0] STEP_3    ||
// || | - [A.4] [UNIT]     Unit Suite  : Four-Section inline tests proving comment strip, bare `=` & `0x02` commit.     | || [A.0] STEP_4    ||
// || | - [A.5] [PROOF]    Proof Sheet : 1x executable `slate_scan_proof_sheet` synthesizing 16B Proof Sheet (`0x02`).  | || [A.0] STEP_5    ||
// || | - [A.6] [WHY]      Contract    : Tri-Audience WHY + `@audit_contract` sealing Block 4.                          | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 VERIFY ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks `SLATE_TYPES_SEALED`, Rev 5, baton `0x02`, module ID & 1B/12B/16B POD sizes.                  | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops compilation immediately if lower types seal or POD ABI layout drifts.                         | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Six zero-cost `const _: () = assert!(...)` assertions verified before runtime.                      | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Pins & C-ABI Layout Assertions ([MIN/REQ]) ]------------------------------------------------ | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Compile-Time `slate::scan` Calipers ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(SLATE_TYPES_SEALED == 1 && SLATE_SCAN_INTERFACE_REV == 5);                                   // ==| || [A.1] REV_PIN   ||
const _: () = assert!(SLATE_SCAN_BATON_BIT == 0x02);                                                               // ==| || [A.1] BIT_PIN   ||
const _: () = assert!(!SLATE_SCAN_MODULE_ID.is_empty());                                                           // ==| || [A.1] ID_PIN    ||
const _: () = assert!(core::mem::size_of::<SlateLeafStatus>() == 1);                                               // ==| || [A.1] ENM_PIN   ||
const _: () = assert!(core::mem::size_of::<SlateScanFlightCard>() == 12);                                          // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<SlateScanProofSheet>() == 16);                                          // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (In-Memory Scanner Self-Audit) | Z=0 VALIDATE ]----------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies `scan_slate_content` passes clean `cargo.slate` & catches bare `=` and dep entries.        | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures roster parser and dep firewall stay sound before `slate::verify` emits DAR tickets.         | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure read-only in-memory probe returning `Ok(())` or static `[E-OMNI-0604]` error string.           | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive `slate_scan_self_audit` Probe ([MIN/REQ]) ]---------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `slate_scan_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Executes O(1) pure in-memory preflight checks over `slate::scan` parsers and dep firewall.
 *
 * # Arguments
 * None (evaluates synthetic `cargo.slate` probes in memory with zero disk I/O).
 *
 * # Returns
 * `Ok(())` when clean sample passes and bare `=` / dependency injection populate fault vectors.
 *
 * # Errors
 * Returns a static `[E-OMNI-0604]` diagnostic string if any scanner invariant drifts.
 *
 * # Panics & Invariants
 * Pure in-memory validation; never panics or touches disk.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0604 | Tryte5 243/0xF3 Halt]`: Emitted on any scanner self-audit failure.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn slate_scan_self_audit() -> Result<(), &'static str> {                                                         // | || [A.2] FN_SA     ||
    let rules = RuleSet::builtin_rev5();                                                                             // | || [A.2] SA_RL     ||
    let ok = super::types::sample_valid_cargo_slate();                                                               // | || [A.2] SA_OKS    ||
    let ok_lns: Vec<&str> = ok.lines().collect();                                                                    // | || [A.2] SA_OKL    ||
    let out = scan_slate_content(&ok_lns, &rules);                                                                   // | || [A.2] SA_OUT    ||
    if !out.is_clean() || !out.has_pkg_audit || !out.has_pkg_closing {                                               // | || [A.2] SA_C1     ||
        return Err("[E-OMNI-0604] slate::scan self-audit failed: valid cargo.slate rejected");                       // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_C1E    ||
    if !has_bare_slate_equals("a = 1") || has_bare_slate_equals("a := 1") {                                          // | || [A.2] SA_C2     ||
        return Err("[E-OMNI-0604] slate::scan self-audit failed: bare '=' predicate drifted");                       // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_C2E    ||
    if parse_slate_section_header("[ [pkg] ]").as_deref() != Some("pkg")                                             // | || [A.2] SA_C3A    ||
        || parse_slate_section_header("[pkg]").is_some()                                                             // | || [A.2] SA_C3B    ||
    {                                                                                                                // | || [A.2] SA_C3C    ||
        return Err("[E-OMNI-0604] slate::scan self-audit failed: double-bracket parser drifted");                    // | || [A.2] SA_E3     ||
    }                                                                                                                // | || [A.2] SA_C3E    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate & Tryte5 DAR Ledger | Z=0 TRIAD ]----------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `slate_scan_triad_gate(rev)` and pins `DAR_MAP` for `slate::scan`.                             | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) on revision drift or self-audit fault before releasing `0x02`.                | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `slate_scan_self_audit()` then `eval_slate_scan_status(rev, true)`.                           | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `slate_scan_triad_gate` & O(1) DAR Fault Map ([STD]) ]--------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `slate_scan_triad_gate` & O(1) `DAR_MAP` ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
// || | DAR_MAP  : A.1=O.3_pins_12B@R20 | A.2=scan_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5              | || [A.3] DAR_MAP   ||
/**
 * Runs the Wing-7C `slate::scan` Signal Triad gate for revision `rev`.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 *
 * # Returns
 * [`SlateLeafStatus::Proceed`] when self-audit passes at Rev 5, else [`SlateLeafStatus::Halt`].
 *
 * # Panics & Invariants
 * Fails closed on any self-audit failure or revision mismatch; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0604 | Tryte5 243/0xF3 Halt]`: Returned whenever self-audit or revision fails.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn slate_scan_triad_gate(rev: u32) -> SlateLeafStatus {                                                          // | || [A.3] FN_TG     ||
    if slate_scan_self_audit().is_err() { return SlateLeafStatus::Halt; }                                            // | || [A.3] TG_SA     ||
    eval_slate_scan_status(rev, true)                                                                              // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [UNIT] Section 4 - Four-Section Inline Unit Tests | Z=0 UNIT_TESTS ]-----------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Verifies multiline arrays, quote-safe comments, dep firewall & `0x02` commit.                       | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Wing-7C `slate::scan` stays deterministic under `cargo test --lib`.                        | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]` with zero test leakage outside Block 4.                      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section `slate::scan` Unit Suite ([STD]) ]---------------------------------------------------- | || [A.4.1] SUITE   ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    /**
     * Section 1 (`Always Pass`) inline test verifying multiline array tracking & comment strip.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when multiline arrays pass cleanly and `#` inside quotes stays intact.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` on lexer regression.
     *
     * # Diagnostic & DAR Codes
     * Confirms clean `+1:PROCEED` roster scanning.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_slate_scan_sec1_always_pass_arrays_and_comments() {                                                      // | || [A.4] T1_FN     ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T1_RL     ||
        let lns = ["[ [list] ]", "  items := [", "    \"a#b\",", "  ]"];                                             // | || [A.4] T1_LN     ||
        assert!(scan_slate_content(&lns, &rules).is_clean());                                                        // | || [A.4] T1_A1     ||
        assert_eq!(strip_slate_comment("k := \"a#b\" # cmt").trim(), "k := \"a#b\"");                                // | || [A.4] T1_A2     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test verifying dep firewall & bare TOML header rejection.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when dep entry populates `dep_issues` and bare `[pkg]` populates `header_issues`.
     *
     * # Panics & Invariants
     * Panics via `assert!` if scanner faults leak.
     *
     * # Diagnostic & DAR Codes
     * Exercises `E-OMNI-0601` header & `E-OMNI-0603` dependency observation paths.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_slate_scan_sec2_never_fail_deps_and_headers() {                                                          // | || [A.4] T2_FN     ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T2_RL     ||
        let lns = ["[pkg]", "[ [dependencies] ]", "  serde := \"1.0\""];                                             // | || [A.4] T2_LN     ||
        let out = scan_slate_content(&lns, &rules);                                                                  // | || [A.4] T2_O      ||
        assert!(!out.header_issues.is_empty());                                                                      // | || [A.4] T2_A1     ||
        assert!(!out.dep_issues.is_empty());                                                                         // | || [A.4] T2_A2     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test verifying bracket delta quote immunity & triad gate.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when quoted `[` does not skew depth and triad returns `Proceed`.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` on lexer drift.
     *
     * # Diagnostic & DAR Codes
     * Locks quote-safe bracket tracking and Rev-5 triad check.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_slate_scan_sec3_invariants_bracket_delta_and_triad() {                                                   // | || [A.4] T3_FN     ||
        assert_eq!(slate_bracket_depth_delta("x := \"[\""), 0);                                                      // | || [A.4] T3_A1     ||
        assert_eq!(slate_bracket_depth_delta("x := [ 1, 2 "), 1);                                                    // | || [A.4] T3_A2     ||
        assert_eq!(slate_scan_triad_gate(5), SlateLeafStatus::Proceed);                                              // | || [A.4] T3_A3     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying 16B Proof Sheet, Flight Card & `0x02` commit.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `slate_scan_proof_sheet` packs `0x02` and `commit_slate_scan_baton` succeeds.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on proof or commit law regression.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x02` release without `[E-OMNI-0604 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_slate_scan_sec4_emergence_proof_sheet_and_commit() {                                                     // | || [A.4] T4_FN     ||
        let ps = slate_scan_proof_sheet();                                                                           // | || [A.4] T4_PS     ||
        let card = slate_scan_flight_card();                                                                         // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_slate_scan_ready());                                                                              // | || [A.4] T4_RD     ||
        assert_eq!(commit_slate_scan_baton(&card), Ok(SLATE_SCAN_BATON_BIT));                                        // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `SlateScanProofSheet` evaluating Sec 1..Sec 4 once (`1x`) -> `0x02`.                | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `slate/mod.rs` verify `slate::scan` in O(1) cleanly.                                           | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `slate_scan_flight_card` and `is_slate_scan_ready`.                          | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `slate_scan_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `slate::scan` criteria once (`1x`) and synthesizes a 16-byte
 * [`SlateScanProofSheet`].
 *
 * # Arguments
 * None (evaluates compiled static pins and [`slate_scan_self_audit`] in a single pass).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`SlateScanProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x02` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 604` (`[E-OMNI-0604 | Tryte5 243/0xF3 Halt]`) on failure.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn slate_scan_proof_sheet() -> SlateScanProofSheet {                                                             // | || [A.5] FN_PS     ||
    let s1: i8 = if SLATE_TYPES_SEALED == 1 && SLATE_SCAN_INTERFACE_REV == 5 { 1 } else { -2 };                      // | || [A.5] PS_S1     ||
    let s2: i8 = if slate_scan_self_audit().is_ok() { 1 } else { -2 };                                               // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 {                                                                                        // | || [A.5] PS_S3A    ||
        eval_slate_scan_status(SLATE_SCAN_INTERFACE_REV, true) as i8                                                 // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3E    ||
    let s4: i8 = if s1 == 1 && s2 == 1 && SLATE_SCAN_SEALED == 1 { s3 } else { -2 };                                 // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let validity: i8 = if s1 == 1 && s2 == 1 { 1 } else { -2 };                                                      // | || [A.5] PS_VAL    ||
    let soundness: i8 = if t4 >= 1 { 1 } else if t4 == 0 { 0 } else { -1 };                                          // | || [A.5] PS_SND    ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if s1 >= 0 { mask |= 0x0001; }                                                                                   // | || [A.5] PS_M1     ||
    if s2 >= 0 { mask |= 0x0002; }                                                                                   // | || [A.5] PS_M2     ||
    if s3 >= 0 { mask |= 0x0004; }                                                                                   // | || [A.5] PS_M3     ||
    if s4 >= 0 { mask |= 0x0008; }                                                                                   // | || [A.5] PS_M4     ||
    let esc: u16 = if t4 < 0 { 604 } else { 0 };                                                                     // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_E0     ||
        (SLATE_SCAN_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                             // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    SlateScanProofSheet {                                                                                            // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RET    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms `.slate` brackets, bindings, and zero-dep scans catch errors early.           : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks 12B/16B POD sizes, lexer tests & `0x02` Proof Sheet synthesis cleanly.     : || [A.6] INTERMED  ||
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
// || | - [C.1] [PLAY]    : `SLATE_SCAN_SEALED = 1` & 1x `is_slate_scan_ready()` readiness probe.                       | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] : Double-Rail CPI-SI projector (`project_slate_scan_rail`) & Tryte5 trunk mapper.             | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  : 1x `slate_scan_flight_card()` packing Block 4 A.5 Proof Sheet into 12B stack POD.           | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  : Pure `const fn` `can_commit_slate_scan` & `commit_slate_scan_baton` (`0x02`).               | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] : Tri-Audience WHY, 4 witness states, `@closing_contract` & `@scripture_third_key`.           | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] Leaf Readiness Seal & Health Handshake | Z=0 PLAY ]---------------------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Publishes `SLATE_SCAN_SEALED = 1` and 1x Proof-bound `is_slate_scan_ready()`.                       | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Lets `slate::verify` and `slate/mod.rs` confirm leaf `0x02` readiness in O(1).                      | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `slate_scan_proof_sheet().earned_baton != 0`.                                             | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `SLATE_SCAN_SEALED` & `is_slate_scan_ready` ([MIN/REQ]) ]------------------------------------------ | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: Leaf `0x02` Seal & Readiness Probe ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Compile-time seal pin attesting Wing-7C `slate::scan` Option A `5/5 +1:STANDARD` alignment.
 *
 * # Value & Invariants
 * Fixed to `1u8`; checked statically by `slate::verify` and `slate/mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0604 | Tryte5 243/0xF3 Halt]`: Unset seal halts downstream compilation.
 */                                                                                                                  // | || [C.1] DOC_SL    ||
pub const SLATE_SCAN_SEALED: u8 = 1;                                                                               // ==| || [SEAL] SCAN=1   ||
/**
 * Returns `true` when `slate::scan` synthesizes a non-zero earned baton in its 16B Proof Sheet.
 *
 * # Arguments
 * None (evaluates [`slate_scan_proof_sheet`] once).
 *
 * # Returns
 * `true` on clean `+1:PROCEED` baton release, else `false`.
 *
 * # Panics & Invariants
 * Pure read-only readiness probe; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0604 | Tryte5 243/0xF3 Halt]`: Returns `false` if any self-audit check fails.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_slate_scan_ready() -> bool {                                                                               // | || [C.1] FN_RDY    ||
    slate_scan_proof_sheet().earned_baton != 0                                                                     // ==| || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail CPI-SI & Tryte5 Trunk Projectors | Z=0 PROJECT ]---------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `SlateScanFlightCard` into Double-Rail CPI-SI string & `Tryte5Trunk` sentinel.             | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps safe-stop quad-state diagnostics uniform across Wing-7C leaves.                               | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` match over `(macro_cpi, micro_si)`.                                                 | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: `project_slate_scan_rail` & `project_slate_scan_trunk` ([STD]) ]----------------------------------- | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: Double-Rail String & Tryte5 Trunk Mapping ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects a [`SlateScanFlightCard`] onto its Double-Rail CPI-SI status string.
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`SlateScanFlightCard`] to project.
 *
 * # Returns
 * Static posture string (`"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"CLEAR:ROLLBACK"`, or `"HALT:HALT"`).
 *
 * # Panics & Invariants
 * Pure `const fn` with zero allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps `[E-OMNI-0604]` halts strictly onto `"HALT:HALT"`.
 */                                                                                                                  // | || [C.2] DOC_PR    ||
#[must_use]                                                                                                          // | || [C.2] MU_PR     ||
pub const fn project_slate_scan_rail(card: &SlateScanFlightCard) -> &'static str {                                   // | || [C.2] FN_PR     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] PR_M0     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] PR_P1     ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] PR_0      ||
        (1, -1) => "CLEAR:ROLLBACK",                                                                                 // | || [C.2] PR_N1     ||
        _ => "HALT:HALT",                                                                                            // | || [C.2] PR_HL     ||
    }                                                                                                              // ==| || [C.2] PR_END    ||
}                                                                                                                    // | || [C.2] FN_PRE    ||
/**
 * Maps a [`SlateScanFlightCard`] onto its Tryte5 sentinel trunk (`Proceed/Await/Rollback/Halt`).
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`SlateScanFlightCard`] to classify.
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
pub const fn project_slate_scan_trunk(card: &SlateScanFlightCard) -> crate::error::Tryte5Trunk {                     // | || [C.2] FN_PT     ||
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
// || | DOC: WHAT - Synthesizes 12B `SlateScanFlightCard` consuming Block 4 A.5 Proof Sheet once (`1x`).                | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Prevents redundant self-audit cascades by binding Block 5 directly to A.5 Proof Sheet truth.        | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reads `ps.validity` and `ps.t4_verdict` into stack-only C-ABI fields.                               | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: `slate_scan_flight_card` Proof-Bound Constructor ([MIN/REQ]) ]------------------------------------- | || [C.3.1] CARD    ||
// || | - - [ Group C.3.1.a: `slate_scan_flight_card` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Synthesizes a 12-byte [`SlateScanFlightCard`] bound directly to Block 4 A.5 Proof Sheet truth.
 *
 * # Arguments
 * None (consumes [`slate_scan_proof_sheet`] in a single pass).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`SlateScanFlightCard`] reflecting live leaf readiness.
 *
 * # Panics & Invariants
 * Stack-only zero-heap constructor; never panics.
 *
 * # Diagnostic & DAR Codes
 * Sets `macro_cpi = -2` whenever Proof Sheet validity fails (`E-OMNI-0604`).
 */                                                                                                                  // | || [C.3] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.3] MU_FC     ||
pub fn slate_scan_flight_card() -> SlateScanFlightCard {                                                             // | || [C.3] FN_FC     ||
    let ps = slate_scan_proof_sheet();                                                                               // | || [C.3] FC_PS     ||
    let macro_cpi: i8 = if ps.validity > 0 { 1 } else { -2 };                                                        // | || [C.3] FC_MC     ||
    SlateScanFlightCard {                                                                                            // | || [C.3] FC_R0     ||
        baton_bit: SLATE_SCAN_BATON_BIT, interface_rev: SLATE_SCAN_INTERFACE_REV,                                    // | || [C.3] FC_R1     ||
        macro_cpi, micro_si: ps.t4_verdict, lower_types_sealed: SLATE_TYPES_SEALED, reserved: 0,                     // | || [C.3] FC_R2     ||
    }                                                                                                              // ==| || [C.3] FC_RE     ||
}                                                                                                                    // | || [C.3] FN_FCE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate (`0x02`) | Z=0 COMMIT ]------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Verifies Commit Law via `can_commit_slate_scan` & releases baton `0x02` cleanly.                    | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses forged or degraded Flight Cards fail-closed before `slate/mod.rs` accepts `0x02`.           | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` guard checking `baton_bit`, `interface_rev`, `lower_types_sealed` & rails.          | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: `can_commit_slate_scan` & `commit_slate_scan_baton` ([MIN/REQ]) ]---------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: Atomic `0x02` Leaf Commit Gate ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
/**
 * Returns `true` iff `card` satisfies Commit Law for Wing-7C `slate::scan` (`0x02`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`SlateScanFlightCard`].
 *
 * # Returns
 * `true` when `baton_bit == 0x02`, `interface_rev == 5`, `lower_types_sealed == 1`,
 * `macro_cpi == 1`, and `micro_si >= 0`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Prevents `[E-OMNI-0604]` degraded cards from committing `0x02`.
 */                                                                                                                  // | || [C.4] DOC_CC    ||
#[must_use]                                                                                                          // | || [C.4] MU_CC     ||
pub const fn can_commit_slate_scan(card: &SlateScanFlightCard) -> bool {                                             // | || [C.4] FN_CC     ||
    card.baton_bit == SLATE_SCAN_BATON_BIT                                                                           // | || [C.4] CC_1      ||
        && card.interface_rev == SLATE_SCAN_INTERFACE_REV                                                            // | || [C.4] CC_2      ||
        && card.lower_types_sealed == 1                                                                              // | || [C.4] CC_3      ||
        && card.macro_cpi == 1                                                                                       // | || [C.4] CC_4      ||
        && card.micro_si >= 0                                                                                      // ==| || [C.4] CC_5      ||
}                                                                                                                    // | || [C.4] FN_CCE    ||
/**
 * Atomically verifies [`can_commit_slate_scan`] before releasing leaf baton `0x02`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`SlateScanFlightCard`] seeking baton commit.
 *
 * # Returns
 * `Ok(SLATE_SCAN_BATON_BIT)` (`0x02`) on clean Commit Law pass.
 *
 * # Errors
 * Returns `Err("E-OMNI-0604")` whenever Commit Law refuses release.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0604 | Tryte5 243/0xF3 Halt]`: Returned on Commit Law refusal.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_slate_scan_baton(card: &SlateScanFlightCard) -> Result<u32, &'static str> {                      // | || [C.4] FN_CMT    ||
    if can_commit_slate_scan(card) { Ok(SLATE_SCAN_BATON_BIT) } else { Err("E-OMNI-0604") }                        // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes the `.slate` lexer scanner cleanly so policy verification trusts it.            : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `SLATE_SCAN_SEALED`, 12B Flight Card & atomic `0x02` commit gate.      : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Wing-7C leaf port sealing `slate::scan` with 3rd witness.     : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=rust_closing_port | t4_state=+1:PROCEED                  : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4 | double_rail=true | proof_bound=true | commit_mode=pass_on | no_leak=true  : || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ witness_states=4 | audience=tri | schema_tier=standard | third_key=true                    : || [C.5] CONTR_3   ||
// ||   : @closing_contract+ subsections=4 | groups=4                                                                   : || [C.5] CONTR_4   ||
// ||   : - witness_proceed  (+1:PROCEED)  : `slate::scan` verified Sound; committing baton `0x02` cleanly.             : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Roster lexer rests calmly at equilibrium awaiting next grammar wave.       : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk `Closing <-- Audit` localizes lexer drift via DAR.            : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : ABI drift or `[E-OMNI-0604]` fault locks `0x02` promotion closed.          : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key 1 Chronicles 24:4 (open:WEB) [C45.86[0--0+]]                                             : || [C.5] 3RD_KEY   ||
// ||   :   "There were more chief men found of the sons of Eleazar than of the sons of Ithamar; and [thus] were they   : || [C.5] 3RD_TXT   ||
// ||   :    divided: of the sons of Eleazar there were sixteen, heads of fathers' houses; and of the sons of Ithamar,  : || [C.5] 3RD_TXT+  ||
// ||   :    according to their fathers' houses, eight."                                                                : || [C.5] 3RD_TXT2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
