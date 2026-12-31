// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Rung 6B Opening Verifier & DAR          | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/framework/opening/verify.rs                                     | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.framework.opening.verify                            | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.framework                                                    | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 6B - Block 2 Opening Policy Verifier, Leak Guard & Coded DAR Reporter               | || [M.2] LAYER     ||
// || | @archetype     rust_lib | rust_auditor | std_only | zero_deps | zero_unsafe | tier_1_working                    | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_module ] | Option A 143+1 LF = 144 B | Rust 2024                           | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-26                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-27                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Rust Seams ([MIN/REQ]) ]------------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck` Rung 6 Framework)                             | || [M.4] SYSTEM    ||
// || | @role          Verify Block 2 Opening Order, Leak Boundaries & Emit Coded DIAG_OPEN_* Tryte5 DAR Diagnostics    | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-6B Verifier Leaf)                            | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(L) Block 2 verification with deterministic coded CheckReport output                            | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0:MINIMAL | IDEAL=+1:STANDARD | MAX=Full Track 0..7 Audit                   | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: opening/mod.rs | below: opening/{types,scan}, metadata, error, core, rules | out: CLI    | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Emits coded `DIAG_OPEN_0201..0206` preserving all existing diagnostic substrings cleanly.     | || [M.6] INVAR 2   ||
// || |                3. Grades `0:MINIMAL` vs `+1:STANDARD` accurately across Shell, Json, Jsonc & Generic files.     | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 2 Chronicles 12:11                                                                             : || [Z:-1] KJV (0)  ||
// ||   :   "And when the king entered into the house of the LORD, the guard came and fetched them, and brought them    : || [Z:-1] KJV_TXT  ||
// ||   :    again into the guard chamber."                                                                             : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web 2 Kings 18:8                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "He struck the Philistines to Gaza and the borders of it, from the tower of the watchmen to the fortified   : || [Z:-1] WEB_TXT  ||
// ||   :    city."                                                                                                     : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C47.27[-0---]] (2 Chronicles 12:11) | [C41.69[-+0+-]] (2 Kings 18:8) dual-witness coords      : || [Z:-1] ANCHOR   ||
// ||   : @principle     Watchful border verification guards Block 2 equilibrium before yielding to Block 3 execution   : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:ed239ff383735b54ca7d8502:4cb47e302c236673daca72e254eb4b88107285a8932b830a      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Confirms each file opens with clean declarations and clear limits before main work   : || [M.8] HUMAN     ||
// ||   :     starts, flagging missing openings or premature logic leaks clearly.                                       : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `audit_opening_with_rules`, `audit_opening_file_with_rules`, and    : || [M.8] INTERMED  ||
// ||   :     `audit_opening_files` emitting structured `DIAG_OPEN_*` DAR repair tickets across all 17 file kinds.      : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Rung-6B (`0x04`) verifier leaf gating Static Hemisphere X integrity   : || [M.8] ENGINE    ||
// ||   :     with 12B FlightCard & 16B `OpeningVerifyProofSheet` PODs chained downward over `opening::{types,scan}`.   : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Block 2 verifier contract, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.  : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Opening Verifier Imports & PODs   | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Rustdoc | O.2 Imports | O.3 Pins | O.4 Verify PODs | O.5 Model | O.6 Gate       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Block 2 Verifier Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Rung-6B (`0x04`) Block 2 policy verifier & localized DAR ticket emitter.          | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc      : Closed `/*! ... */` docs mapping `DIAG_OPEN_0201..0206` & DAR rooms. | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Imports    : Strictly below (`error`, `common`, `core`, `rules`, `types`, `scan`).| || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable Pins      : Rev 5, baton `0x04` and Rung-6B verifier leaf identifier.            | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Verifier PODs       : `OpeningVerifyStatus`, 12B FlightCard & 16B `OpeningVerifyProofSheet`| || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module-Level Multi-Line Rustdoc Header | Z=0 THRESHOLD ]-----------------------------------------------+ || [O.1] DOC_STD   ||
// || | DOC: WHAT - Documents Rung-6B (`0x04`) Block 2 Opening verifier, class checks & localized `DarRepairTicket`s.   | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Upgrades bare string errors to structured `[B2:O.n]` DAR tickets across all 16 file kinds cleanly.  | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A multi-line `/*! ... */` window (`<= 96` interior cols, zero rail pollution).        | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_HDR ||
// || | - - [ Group O.1.1.a: Tri-Audience Opening Verifier Overview & Localized DAR Codes ] - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Rung-6B (`0x04`) Block 2 Opening policy verifier, class checker & localized DAR reporter.
 *
 * # Diagnostic & DAR Emission (`CheckReport::push_dar_issue`)
 * - `[E-OPEN-0201 | Tryte5 244/0xF4 Rollback]` (`[B2:O.0]`): Missing Block 2 banner or JSON key.
 * - `[E-OPEN-0202 | Tryte5 249/0xF9 TrapBounds]` (`[B2:O.0]`): Vestibule/open-border drift.
 * - `[E-OPEN-0203 | Tryte5 251/0xFB TrapParityCrc]` (`[B2:O.6]`): `@intake_posture` contradiction.
 * - `[E-OPEN-0204 | Tryte5 244/0xF4 Rollback]` (`[B2:O.6]`): Unknown/conflicting Opening class.
 * - `[E-OPEN-0205 | Tryte5 249/0xF9 TrapBounds]` (`[B2:O.1]`): Incomplete framed Opening hull.
 * - `[E-OPEN-0206 | Tryte5 243/0xF3 Halt]` (`[B2:O.0]`): Self-audit or commit law tripwire.
 *
 * # For Everyday Builders & Non-Programmers
 * Grades every file's Block 2 Opening honestly (`+1:STANDARD`, `0:MINIMAL`, `-1:OUTDATED`, or
 * `NULL:ERROR`) with exact room coordinates and plain-English repair hints.
 *
 * # For Systems Programmers & Crate Architects
 * Downward-DAG leaf strictly over `opening::{types,scan}`, `metadata`, `rules`, `core`, `common`,
 * and `error` releasing leaf baton `0x04` into `opening/mod.rs`.
 */                                                                                                                  // | || [O.1] DOC_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward-DAG Import Firewall | Z=0 FIREWALL ]----------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits std `Path` plus downward `common`, `core`, `error`, `rules`, `metadata` & `opening` leaves.  | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Locks acyclic Rung-6B verification (`types 0x01 -> scan 0x02 -> verify 0x04`) with zero crates.     | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports; zero glob imports and zero upward dependencies.                             | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Sealed Downward Imports ([MIN/REQ]) ]-------------------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Common, Core, Error, Rules, Metadata & Opening-Leaf Seams ] - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PTH   ||
use crate::auditors::framework::metadata::{JSON_OPEN_CEILING_COLS, MetadataFileKind};                                // | || [O.2] USE_MT    ||
use crate::common::paths::{                                                                                          // | || [O.2] USE_PT0   ||
    is_cargo_config_toml_path, is_cargo_manifest_toml_path, is_cmake_module_path,                                    // | || [O.2] USE_PT1   ||
};                                                                                                                   // | || [O.2] USE_PTE   ||
use crate::core::{AuditScope, CheckReport, OpeningTier, Severity, split_class_and_subclass};                         // | || [O.2] USE_CR    ||
use crate::error::{DarRepairTicket, DarRepairTier, OmniDiagCode};                                                    // | || [O.2] USE_ERR   ||
use crate::rules::RuleSet;                                                                                           // | || [O.2] USE_RUL   ||
use super::scan::{                                                                                                   // | || [O.2] USE_SC0   ||
    OPENING_SCAN_SEALED, extract_opening_profile_with_rules, opening_scan_static_proof,                              // | || [O.2] USE_SC1   ||
};                                                                                                                   // | || [O.2] USE_SCE   ||
use super::types::{                                                                                                  // | || [O.2] USE_TY0   ||
    DIAG_OPEN_BANNER_MISSING, DIAG_OPEN_CLASS_CONFLICT, DIAG_OPEN_GEOMETRY_DRIFT,                                    // | || [O.2] USE_TY1   ||
    DIAG_OPEN_INCOMPLETE_HULL, DIAG_OPEN_POSTURE_DRIFT, IntakeBehavioralProfile,                                     // | || [O.2] USE_TY2   ||
    OPENING_TYPES_SEALED, OpeningAssessment, opening_types_static_proof,                                             // | || [O.2] USE_TY3   ||
};                                                                                                                 // ==| || [O.2] USE_TYE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Verifier Revision & Baton Pins | Z=0 PINS ]--------------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x04` and Rung-6B verifier leaf module identifier.                         | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors intra-capsule `0x01 | 0x02 | 0x04 == 0x07` rollup inside `opening/mod.rs`.                  | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified statically by Block 4 `A.1` const calipers.                                                | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Verifier Module Identity, Revision & Baton Constants ([MIN/REQ]) ]--------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: `OPENING_VERIFY_MODULE_ID`, `OPENING_VERIFY_REV` & `OPENING_VERIFY_BATON_BIT` ] - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Canonical dot-separated leaf identifier matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Registered at `OPENING_PUBLIC_SUBMODULES[2]` (`opening::verify`).
 *
 * # Diagnostic & DAR Codes
 * Registry drift trips `[E-OPEN-0206 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_ID    ||
pub const OPENING_VERIFY_MODULE_ID: &str =                                                                           // | || [O.3] ID_0      ||
    "omnicode.track7.validator.omnicheck.auditors.framework.opening.verify";                                       // ==| || [PIN] MOD_ID    ||
/**
 * Interface revision pin for `opening::verify` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed at `5` matching Block 1 `@interface_rev Rev 5`; locked by Block 4 `A.1` calipers.
 *
 * # Diagnostic & DAR Codes
 * Revision drift trips `[E-OPEN-0206 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const OPENING_VERIFY_REV: u32 = 5;                                                                             // ==| || [PIN] REV=5     ||
/**
 * Intra-capsule leaf baton bit owned by `opening::verify` (`0x04`).
 *
 * # Value & Invariants
 * Disjoint bit `0x04` combined with `types` (`0x01`) and `scan` (`0x02`) into `0x07`.
 *
 * # Diagnostic & DAR Codes
 * Commit refusal maps to `[E-OPEN-0206 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const OPENING_VERIFY_BATON_BIT: u32 = 0x04;                                                                    // ==| || [PIN] BIT=0x04  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Verifier Quad-State Status & 12B/16B Proof PODs | Z=0 ONTOLOGY ]---------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `OpeningVerifyStatus`, 12B `OpeningVerifyFlightCard` & 16B `OpeningVerifyProofSheet`.       | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Gives `opening/mod.rs` and `framework/mod.rs` zero-heap Block 2 verification telemetry.             | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Fixed `#[repr(C)]` PODs pinned strictly to `12` and `16` bytes in Block 4 `A.1`.                    | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Verifier T4 Status, 12B Flight Card & 16B Proof Sheet ([STD]) ]------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: `OpeningVerifyStatus`, `OpeningVerifyFlightCard` & `OpeningVerifyProofSheet` ] - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 outcome for `opening::verify` Block 2 policy grading (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: `OpeningTier::Standard` verified with zero hard errors.
 * - `Await (0)`: clean `OpeningTier::Minimal` or `OpeningTier::AlignedOutdated`.
 * - `Rollback (-1)`: `OpeningTier::Misaligned` emitting localized `DIAG_OPEN_0201..0205`.
 * - `Halt (-2)`: lower-leaf interlock or verifier self-audit failure.
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` (`1` byte) matching Track 0 T4 quad-state discriminants.
 *
 * # Invariants
 * Exhaustive 4-state lattice with zero undefined discriminants.
 *
 * # Diagnostic & DAR Codes
 * - `Rollback` -> `[E-OPEN-0201..0205]` (`DIAG_OPEN_*`)
 * - `Halt` -> `[E-OPEN-0206 | Tryte5 243/0xF3 Halt]` (`DIAG_OPEN_SELF_AUDIT_HALT`)
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum OpeningVerifyStatus {                                                                                       // | || [O.4] ST_DEF    ||
    /**
     * Block 2 graded `+1:STANDARD` cleanly with zero hard errors (`+1:PROCEED`).
     */                                                                                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Clean `0:MINIMAL` or `-1:OUTDATED` Block 2 resting with zero errors (`0:AWAIT`).
     */                                                                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Hard Block 2 errors emitted via localized `DIAG_OPEN_0201..0205` DAR tickets.
     */                                                                                                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Lower-leaf interlock or verifier self-audit failure (`NULL:HALT`).
     */                                                                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding `opening::verify` Flight Card POD emitted in Block 5.
 *
 * # Fields
 * Captures `error_count`, `gap_count`, `macro_cpi`, `micro_si`, `posture_honest`, and zero pad.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]` exact `12` bytes, alignment `4`, zero hidden padding (pinned in Block 4 `A.1`).
 *
 * # Invariants
 * Synthesized once (`1x`) from [`OpeningVerifyProofSheet`] and gated by Commit Law in `C.4`.
 *
 * # Diagnostic & DAR Codes
 * Non-zero `error_count` or negative `micro_si` refuses baton release under
 * `[E-OPEN-0206 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct OpeningVerifyFlightCard {                                                                                 // | || [O.4] FC_DEF    ||
    /**
     * `1` if `OpeningTier::Misaligned`, else `0`.
     */                                                                                                              // | || [O.4] FC_D1     ||
    pub error_count: u32,                                                                                            // | || [POD] ERRORS    ||
    /**
     * Count of itemized upgrade debt gaps (`gaps.len()`).
     */                                                                                                              // | || [O.4] FC_D2     ||
    pub gap_count: u32,                                                                                              // | || [POD] GAPS      ||
    /**
     * Macro CPI- rail ground clarity (`+1` clear, `-2` trip).
     */                                                                                                              // | || [O.4] FC_D3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /**
     * Micro -SI rail verdict (`+1/0/-1/-2`).
     */                                                                                                              // | || [O.4] FC_D4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /**
     * `1` when zero `@intake_posture` contradictions occurred, else `0`.
     */                                                                                                              // | || [O.4] FC_D5     ||
    pub posture_honest: u8,                                                                                          // | || [POD] HONEST    ||
    /**
     * Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_D6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding `opening::verify` Proof Sheet POD synthesized in `A.5`.
 *
 * # Fields
 * Carries `earned_baton`, `criteria_mask`, `escalation_code`, 4 section verdicts, `validity`,
 * `soundness`, `t4_verdict`, and zero alignment tail `reserved`.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]` exact `16` bytes, alignment `4`, zero hidden padding (pinned in Block 4 `A.1`).
 *
 * # Invariants
 * Interlocks downward on `OPENING_TYPES_SEALED == 1` and `OPENING_SCAN_SEALED == 1`, locking
 * `earned_baton` non-zero (`0x04` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 *
 * # Diagnostic & DAR Codes
 * Sets `escalation_code = 206` (`[E-OPEN-0206 | Tryte5 243/0xF3 Halt]`) on halt or `203`
 * (`[E-OPEN-0203 | Tryte5 251/0xFB TrapParityCrc]`) on rollback.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct OpeningVerifyProofSheet {                                                                                 // | || [O.4] PS_DEF    ||
    /**
     * Earned baton word (`OPENING_VERIFY_BATON_BIT == 0x04` in high 16 bits, else `0`).
     */                                                                                                              // | || [O.4] PS_D1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold).
     */                                                                                                              // | || [O.4] PS_D2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * DAR escalation subcode (`0` none, `203` posture/policy rollback, `206` halt).
     */                                                                                                              // | || [O.4] PS_D3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /**
     * Section 1 static calipers verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_D4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /**
     * Section 2 self-audit verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_D5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /**
     * Section 3 triad gate verdict (`+1/0/-1/-2`).
     */                                                                                                              // | || [O.4] PS_D6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /**
     * Section 4 emergence verdict (`+1/0/-1/-2`).
     */                                                                                                              // | || [O.4] PS_D7     ||
    pub sec4_emerge: i8,                                                                                             // | || [POD] PS_S4     ||
    /**
     * Formal validity (`+1` VALID, `-1` INVALID, `-2` CONFUSED).
     */                                                                                                              // | || [O.4] PS_D8     ||
    pub validity: i8,                                                                                                // | || [POD] PS_VAL    ||
    /**
     * Live soundness (`+1` SOUND, `0` AWAIT, `-1` UNSOUND).
     */                                                                                                              // | || [O.4] PS_D9     ||
    pub soundness: i8,                                                                                               // | || [POD] PS_SND    ||
    /**
     * Monotone meet (`min`) across `sec1_verify..sec4_emerge`.
     */                                                                                                              // | || [O.4] PS_D10    ||
    pub t4_verdict: i8,                                                                                              // | || [POD] PS_T4     ||
    /**
     * Explicit zero alignment tail locking exact 16-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] PS_D11    ||
    pub reserved: u8,                                                                                                // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Turns Block 2 checks into clear grades and localized plain-English repair tickets.     : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Verifies Block 2 class/subclass contracts across all 16 kinds (`Shell`, `Json`,  : || [O.5] INTERMED  ||
// ||   :   `Jsonc`, `Generic`, Code, Build & Docs) and emits structured `[B2:O.n]` `DarRepairTicket`s via `push_dar`.  : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-6B (`0x04`) verifier leaf strictly downward over `types` (`0x01`)  : || [O.5] ENGINE    ||
// ||   :   and `scan` (`0x02`) with exact 12B/16B `#[repr(C)]` proof PODs feeding `opening/mod.rs`.                    : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Opening Policy & Localized DAR Emission   | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] Public APIs | [B.2] Class & Gap Policy | [B.3] DAR Finalizer | [B.4] WHY/Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Verifier Map (class=rust_body.lib | B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 MAP ]-----+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Public Entrypoints : `audit_opening_with_rules` & `audit_opening_scoped` (`Whole|Block`).    | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Class & Gap Policy : Per-kind class/subclass checks across all 16 kinds + upgrade gap sweep. | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   DAR Finalizer      : Localized `DarRepairTicket::for_framework_room` (`[B2:O.n]`) & eval.    | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Aud WHY & Gate : Strict zero-`#[test]` Body boundary + `@body_contract`.                 | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Public Block 2 Opening Verification Entrypoints | Z=0 API ]-----------------------------------+ || [B.1] API       ||
// || | DOC: WHAT - Exposes `audit_opening_with_rules` and `audit_opening_scoped` grading Block 2 into `OpeningTier`.   | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Preserves 100% of existing caller signatures while upgrading hard errors to localized DAR tickets.  | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Calls `extract_opening_profile_with_rules`, runs policy checks & records tier on `CheckReport`.     | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `audit_opening_with_rules` & `audit_opening_scoped` ([MIN/REQ]) ]---------------------------------- | || [B.1.1] ENTRY   ||
// || | - - [ Group B.1.1.a: Whole-File & Scoped Block 2 Verification ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Audits Block 2 Opening intake for one file in whole-file mode, emitting localized
 * [`DarRepairTicket`] errors (`DIAG_OPEN_0201..0205`) on `NULL:ERROR` violations and recording
 * `[OPEN]` tier counters cleanly on `report`.
 *
 * # Arguments
 * - `path`: Target file path used for class/subclass checks and DAR ticket attribution.
 * - `text`: Full UTF-8 source contents of the target file.
 * - `kind`: Classified [`MetadataFileKind`] governing class and framing policies.
 * - `rules`: Active [`RuleSet`] governing required chambers, posture honesty, and widths.
 * - `report`: Mutable [`CheckReport`] receiving emitted DAR tickets and tier counts.
 *
 * # Returns
 * Completed [`OpeningAssessment`] with graded [`OpeningTier`], profile, and upgrade gaps.
 *
 * # Panics & Invariants
 * Delegates directly to [`audit_opening_scoped`] under [`AuditScope::WholeFile`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OPEN-0201 | Tryte5 244/0xF4 Rollback]`: Missing Block 2 Opening banner or JSON key.
 * - `[E-OPEN-0202 | Tryte5 249/0xF9 TrapBounds]`: Vestibule, open-border, or JSON comment error.
 * - `[E-OPEN-0203 | Tryte5 251/0xFB TrapParityCrc]`: `@intake_posture` honesty contradiction.
 * - `[E-OPEN-0204 | Tryte5 244/0xF4 Rollback]`: Unknown or conflicting Block 2 class/subclass.
 * - `[E-OPEN-0205 | Tryte5 249/0xF9 TrapBounds]`: Incomplete framed Block 2 Opening hull.
 */                                                                                                                  // | || [B.1] DOC_AUD   ||
pub fn audit_opening_with_rules(                                                                                     // | || [B.1] FN_AUD    ||
    path: &Path, text: &str, kind: MetadataFileKind, rules: &RuleSet, report: &mut CheckReport,                      // | || [B.1] AUD_A1    ||
) -> OpeningAssessment {                                                                                             // | || [B.1] AUD_SIG   ||
    audit_opening_scoped(path, text, kind, rules, AuditScope::WholeFile, report)                                   // ==| || [B.1] AUD_RET   ||
}                                                                                                                    // | || [B.1] FN_AUDE   ||
/**
 * Audits Block 2 Opening intake with explicit whole-file vs block-unit [`AuditScope`], emitting
 * localized `[B2:O.n]` [`DarRepairTicket`]s through [`CheckReport::push_dar_issue`].
 *
 * # Arguments
 * - `path`: Target file path used for class/subclass checks and diagnostic attribution.
 * - `text`: Full UTF-8 source contents of the file or single-block template fragment.
 * - `kind`: Classified [`MetadataFileKind`] governing class rules and 4-grain gaps.
 * - `rules`: Active [`RuleSet`] governing required Block 2 banners, honesty, and ceilings.
 * - `_scope`: Whole-file or single-block [`AuditScope`] retained for signature uniformity.
 * - `report`: Mutable [`CheckReport`] receiving emitted DAR issues and tier tallies.
 *
 * # Returns
 * Completed [`OpeningAssessment`] graded into `Standard`, `Minimal`, `AlignedOutdated`, or
 * `Misaligned`.
 *
 * # Panics & Invariants
 * Pure read-only verification over `text`; never mutates disk or panics on malformed input.
 *
 * # Diagnostic & DAR Codes
 * Emits `[E-OPEN-0201 | Tryte5 244/0xF4 Rollback]`, `[E-OPEN-0202 | Tryte5 249/0xF9 TrapBounds]`,
 * `[E-OPEN-0203 | Tryte5 251/0xFB TrapParityCrc]`, `[E-OPEN-0204 | Tryte5 244/0xF4 Rollback]`,
 * and `[E-OPEN-0205 | Tryte5 249/0xF9 TrapBounds]` with room coordinates (`O.0`, `O.1`, `O.6`).
 */                                                                                                                  // | || [B.1] DOC_SCP   ||
pub fn audit_opening_scoped(                                                                                         // | || [B.1] FN_SCP    ||
    path: &Path, text: &str, kind: MetadataFileKind, rules: &RuleSet, _scope: AuditScope,                            // | || [B.1] SCP_A1    ||
    report: &mut CheckReport,                                                                                        // | || [B.1] SCP_A2    ||
) -> OpeningAssessment {                                                                                             // | || [B.1] SCP_SIG   ||
    let profile = extract_opening_profile_with_rules(text, kind, rules);                                             // | || [B.1] SCP_EX    ||
    let mut hard_errors: Vec<(Option<usize>, OmniDiagCode, String, &'static str)> = Vec::new();                      // | || [B.1] SCP_HE    ||
    let mut gaps: Vec<String> = Vec::new();                                                                          // | || [B.1] SCP_GP    ||
    if rules.require_5block && rules.open_require_block2 && !profile.has_block2_banner {                             // | || [B.1] SCP_B20   ||
        hard_errors.push((None, DIAG_OPEN_BANNER_MISSING,                                                            // | || [B.1] SCP_B21   ||
            "Missing BLOCK 2: OPENING envelope banner".into(),                                                       // | || [B.1] SCP_B21B  ||
            "Add BLOCK 2: OPENING banner or \"block_2_opening\" root key"));                                         // | || [B.1] SCP_B22   ||
    }                                                                                                                // | || [B.1] SCP_B2E   ||
    for (line_no, msg) in &profile.vestibule_geometry_errors {                                                       // | || [B.1] SCP_VG0   ||
        hard_errors.push((Some(*line_no), DIAG_OPEN_GEOMETRY_DRIFT, msg.clone(),                                     // | || [B.1] SCP_VG1   ||
            "Align Block 2 framing width, chamber order, or comment rules"));                                        // | || [B.1] SCP_VG2   ||
    }                                                                                                                // | || [B.1] SCP_VGE   ||
    if rules.open_require_posture_honesty {                                                                          // | || [B.1] SCP_PH0   ||
        for c in &profile.contradictions {                                                                           // | || [B.1] SCP_PH1   ||
            hard_errors.push((None, DIAG_OPEN_POSTURE_DRIFT, c.clone(),                                              // | || [B.1] SCP_PH2   ||
                "Reconcile @intake_posture claims with live Block 2 wiring"));                                       // | || [B.1] SCP_PH3   ||
        }                                                                                                            // | || [B.1] SCP_PHE   ||
    }                                                                                                                // | || [B.1] SCP_PHX   ||
    verify_opening_class_policy(path, kind, rules, &profile, &mut hard_errors);                                      // | || [B.1] SCP_CLS   ||
    collect_opening_gaps(kind, rules, &profile, &mut hard_errors, &mut gaps);                                        // | || [B.1] SCP_GAPS  ||
    finalize_opening_assessment(path, kind, rules, profile, hard_errors, gaps, report)                             // ==| || [B.1] SCP_FIN   ||
}                                                                                                                    // | || [B.1] FN_SCPE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Per-Kind Class Policy & Four-Grain Gap Collector | Z=0 POLICY ]-----------------------------+ || [B.2] POLICY    ||
// || | DOC: WHAT - Validates `@intake_posture class=<root>.<subclass>` across all 16 kinds & collects upgrade gaps.    | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves every existing Toml/Slate/Frame/Tablet/Cmake/Make/C/Rust/Go rule + adds Shell/JSON/JSONC. | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Modular helpers `verify_opening_class_policy` & `collect_opening_gaps` cleanly typed on `DiagCode`. | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Language Class Validators & Upgrade Gap Collectors ([MIN/REQ]) ]----------------------------------- | || [B.2.1] POLICY  ||
// || | - - [ Group B.2.1.a: `verify_opening_class_policy` & `collect_opening_gaps` ] - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * Dispatches Block 2 `@intake_posture class=<root>.<subclass>` validation by file kind.
 *
 * # Arguments
 * - `path`: Target file path inspected for filename/extension subclass conflicts.
 * - `kind`: Classified [`MetadataFileKind`] selecting the matching class validator.
 * - `rules`: Active [`RuleSet`] supplying allowed class and subclass rosters.
 * - `profile`: Extracted Block 2 [`IntakeBehavioralProfile`].
 * - `hard_errors`: Mutable vector receiving `DIAG_OPEN_CLASS_CONFLICT` violations.
 *
 * # Returns
 * `()` after running the per-format class/subclass policy check cleanly.
 *
 * # Panics & Invariants
 * Ignores doc/Generic formats with no fixed Opening class table; never panics.
 *
 * # Diagnostic & DAR Codes
 * Unknown or conflicting classes emit `[E-OPEN-0204 | Tryte5 244/0xF4 Rollback]`
 * (`DIAG_OPEN_CLASS_CONFLICT`).
 */                                                                                                                  // | || [B.2] DOC_VCP   ||
fn verify_opening_class_policy(                                                                                      // | || [B.2] FN_VCP    ||
    path: &Path, kind: MetadataFileKind, rules: &RuleSet, profile: &IntakeBehavioralProfile,                         // | || [B.2] VCP_A1    ||
    hard_errors: &mut Vec<(Option<usize>, OmniDiagCode, String, &'static str)>,                                      // | || [B.2] VCP_A2    ||
) {                                                                                                                  // | || [B.2] VCP_SIG   ||
    match kind {                                                                                                     // | || [B.2] VCP_MT    ||
        MetadataFileKind::Toml => verify_toml_class(path, rules, profile, hard_errors),                              // | || [B.2] VCP_TM    ||
        MetadataFileKind::Slate => verify_slate_class(path, rules, profile, hard_errors),                            // | || [B.2] VCP_SL    ||
        MetadataFileKind::Frame => verify_frame_class(path, profile, hard_errors),                                   // | || [B.2] VCP_FR    ||
        MetadataFileKind::Tablet => verify_tablet_class(rules, profile, hard_errors),                                // | || [B.2] VCP_TB    ||
        MetadataFileKind::Cmake => verify_cmake_class(path, rules, profile, hard_errors),                            // | || [B.2] VCP_CM    ||
        MetadataFileKind::Makefile => verify_makefile_class(path, rules, profile, hard_errors),                      // | || [B.2] VCP_MK    ||
        MetadataFileKind::C => verify_c_class(path, rules, profile, hard_errors),                                    // | || [B.2] VCP_C     ||
        MetadataFileKind::Rust => verify_rust_or_go_class(profile, &rules.open_rust_classes,                         // | || [B.2] VCP_RS0   ||
            &rules.rust_subclasses, "rust_opening", "Rust", hard_errors),                                            // | || [B.2] VCP_RS1   ||
        MetadataFileKind::Go => verify_rust_or_go_class(profile, &rules.open_go_classes,                             // | || [B.2] VCP_GO0   ||
            &rules.go_subclasses, "go_opening", "Go", hard_errors),                                                  // | || [B.2] VCP_GO1   ||
        MetadataFileKind::Shell                                                                                      // | || [B.2] VCP_SH0   ||
            if !matches!(profile.declared_class(), Some("bash_script" | "bash_runner")) =>                           // | || [B.2] VCP_SH0G  ||
        {                                                                                                            // | || [B.2] VCP_SH0B  ||
            verify_static_class(                                                                                     // | || [B.2] VCP_SH1A  ||
                profile, "shell_opening", &["script", "runner"], "Shell", hard_errors,                               // | || [B.2] VCP_SH1B  ||
            );                                                                                                       // | || [B.2] VCP_SH1   ||
        }                                                                                                            // | || [B.2] VCP_SHE   ||
        MetadataFileKind::Json => verify_static_class(                                                               // | || [B.2] VCP_JS0   ||
            profile, "json_opening", &["contract", "registry"], "JSON", hard_errors),                                // | || [B.2] VCP_JS1   ||
        MetadataFileKind::Jsonc => verify_static_class(                                                              // | || [B.2] VCP_JC0   ||
            profile, "jsonc_opening", &["config", "tooling"], "JSONC", hard_errors),                                 // | || [B.2] VCP_JC1   ||
        MetadataFileKind::Asm => verify_static_class(                                                                // | || [B.2] VCP_AS0   ||
            profile, "asm_opening", &["nasm", "gas", "boot", "probe", "include"], "ASM",                             // | || [B.2] VCP_AS1   ||
            hard_errors),                                                                                            // | || [B.2] VCP_AS2   ||
        MetadataFileKind::Ld => verify_static_class(                                                                 // | || [B.2] VCP_LD0   ||
            profile, "ld_opening", &["linker", "kernel", "firmware", "script"], "LD",                                // | || [B.2] VCP_LD1   ||
            hard_errors),                                                                                            // | || [B.2] VCP_LD2   ||
        MetadataFileKind::Systemd => verify_static_class(                                                            // | || [B.2] VCP_SY0   ||
            profile, "systemd_opening",                                                                              // | || [B.2] VCP_SY1   ||
            &["service", "timer", "socket", "target", "path", "mount"], "Systemd", hard_errors),                     // | || [B.2] VCP_SY2   ||
        MetadataFileKind::Yaml => verify_static_class(                                                               // | || [B.2] VCP_YM0   ||
            profile, "yaml_opening", &["config", "workflow", "schema"], "YAML", hard_errors),                        // | || [B.2] VCP_YM1   ||
        MetadataFileKind::Modelfile => verify_static_class(                                                          // | || [B.2] VCP_MD0   ||
            profile, "modelfile_opening", &["vocal_organ", "verifier", "agent"], "Modelfile",                        // | || [B.2] VCP_MD1   ||
            hard_errors),                                                                                            // | || [B.2] VCP_MD2   ||
        _ => {}                                                                                                      // | || [B.2] VCP_OT    ||
    }                                                                                                                // | || [B.2] VCP_MTE   ||
}                                                                                                                    // | || [B.2] FN_VCPE   ||
/**
 * Validates static dotted `<root>.<subclass>` Opening classes for Shell, JSON, and JSONC.
 *
 * # Arguments
 * - `profile`: Extracted [`IntakeBehavioralProfile`] providing `declared_class()`.
 * - `exp_root`: Expected class root (`"shell_opening"`, `"json_opening"`, `"jsonc_opening"`).
 * - `subs`: Static slice of permitted subclass tokens.
 * - `label`: Human-readable format name for diagnostic messages.
 * - `hard_errors`: Mutable vector receiving `DIAG_OPEN_CLASS_CONFLICT` faults.
 *
 * # Returns
 * `()` after checking syntax, root equality, and optional subclass membership.
 *
 * # Panics & Invariants
 * Returns immediately when no `class` token was declared; never panics.
 *
 * # Diagnostic & DAR Codes
 * Malformed or unknown classes emit `[E-OPEN-0204 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.2] DOC_VSC   ||
fn verify_static_class(                                                                                              // | || [B.2] FN_VSC    ||
    profile: &IntakeBehavioralProfile, exp_root: &str, subs: &[&str], label: &str,                                   // | || [B.2] VSC_A1    ||
    hard_errors: &mut Vec<(Option<usize>, OmniDiagCode, String, &'static str)>,                                      // | || [B.2] VSC_A2    ||
) {                                                                                                                  // | || [B.2] VSC_SIG   ||
    let Some(cls) = profile.declared_class() else { return; };                                                       // | || [B.2] VSC_GET   ||
    match split_class_and_subclass(cls) {                                                                            // | || [B.2] VSC_MT    ||
        Err(msg) => hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT,                                                // | || [B.2] VSC_ER    ||
            format!("@intake_posture {msg}"), "Fix @intake_posture class syntax")),                                  // | || [B.2] VSC_ER2   ||
        Ok((root, sub)) => {                                                                                         // | || [B.2] VSC_OK    ||
            if root != exp_root {                                                                                    // | || [B.2] VSC_R0    ||
                hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT,                                                    // | || [B.2] VSC_R1    ||
                    format!(concat!(                                                                                 // | || [B.2] VSC_R2    ||
                        "Unknown @intake_posture {} Opening class ",                                                 // | || [B.2] VSC_R2B   ||
                        "'{}' (expected {}.*)"), label, cls, exp_root),                                              // | || [B.2] VSC_R2C   ||
                    "Use canonical dotted Opening class for this file format"));                                     // | || [B.2] VSC_R3    ||
            } else if let Some(s) = sub && !subs.contains(&s) {                                                      // | || [B.2] VSC_S0    ||
                hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT,                                                    // | || [B.2] VSC_S1    ||
                    format!(concat!(                                                                                 // | || [B.2] VSC_S2    ||
                        "Unknown @intake_posture {} Opening subclass ",                                              // | || [B.2] VSC_S2B   ||
                        "'{}' (allowed: {:?})"), label, s, subs),                                                    // | || [B.2] VSC_S2C   ||
                    "Use a bounded subclass for this Opening format"));                                              // | || [B.2] VSC_S3    ||
            }                                                                                                        // | || [B.2] VSC_SE    ||
        }                                                                                                            // | || [B.2] VSC_OKE   ||
    }                                                                                                                // | || [B.2] VSC_MTE   ||
}                                                                                                                    // | || [B.2] FN_VSCE   ||
/**
 * Validates TOML and Cargo-strict (`Cargo.toml` / `.cargo/config.toml`) Opening classes and
 * table placement rules.
 *
 * # Arguments
 * - `path`: Target `.toml` path used to classify Cargo manifest vs Cargo config vs standard TOML.
 * - `rules`: Active [`RuleSet`] supplying allowed TOML and Cargo class/subclass lists.
 * - `profile`: Extracted [`IntakeBehavioralProfile`] carrying observed TOML tables and class.
 * - `hard_errors`: Mutable vector receiving `DIAG_OPEN_CLASS_CONFLICT` faults.
 *
 * # Returns
 * `()` after checking Cargo table isolation and `toml_opening`/`cargo_opening` subclasses.
 *
 * # Panics & Invariants
 * Handles missing filenames or omitted `class` safely; never panics.
 *
 * # Diagnostic & DAR Codes
 * Forbidden Cargo tables or mismatched TOML classes emit
 * `[E-OPEN-0204 | Tryte5 244/0xF4 Rollback]` (`DIAG_OPEN_CLASS_CONFLICT`).
 */                                                                                                                  // | || [B.2] DOC_VTC   ||
fn verify_toml_class(                                                                                                // | || [B.2] FN_VTC    ||
    path: &Path, rules: &RuleSet, profile: &IntakeBehavioralProfile,                                                 // | || [B.2] VTC_A1    ||
    hard_errors: &mut Vec<(Option<usize>, OmniDiagCode, String, &'static str)>,                                      // | || [B.2] VTC_A2    ||
) {                                                                                                                  // | || [B.2] VTC_SIG   ||
    let cm = is_cargo_manifest_toml_path(path);                                                                      // | || [B.2] VTC_CM    ||
    let cc = is_cargo_config_toml_path(path);                                                                        // | || [B.2] VTC_CC    ||
    let cs = cm || cc;                                                                                               // | || [B.2] VTC_CS    ||
    let fname = path.file_name().and_then(|s| s.to_str()).unwrap_or("");                                             // | || [B.2] VTC_FN    ||
    if cs && let Some(ref tbl) = profile.observed_cargo_forbidden_opening_table {                                    // | || [B.2] VTC_F0    ||
        hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT, format!(                                                   // | || [B.2] VTC_F1    ||
            "Cargo-strict TOML forbids custom [{tbl}] root table (use cargo_opening class)"),                        // | || [B.2] VTC_F2    ||
            "Remove custom [opening] table from Cargo TOML"));                                                       // | || [B.2] VTC_F3    ||
    }                                                                                                                // | || [B.2] VTC_FE    ||
    if cm && let Some(ref tbl) = profile.observed_cargo_config_open_table {                                          // | || [B.2] VTC_M0    ||
        let msg = format!(concat!(                                                                                   // | || [B.2] VTC_M1A   ||
            "Cargo crate manifest Block 2 forbids workspace-config table [{}] ",                                     // | || [B.2] VTC_M1B   ||
            "(belongs in .cargo/config.toml)"), tbl);                                                                // | || [B.2] VTC_M1C   ||
        hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT, msg,                                                       // | || [B.2] VTC_M2    ||
            "Move workspace table to .cargo/config.toml"));                                                          // | || [B.2] VTC_M2B   ||
    }                                                                                                                // | || [B.2] VTC_ME    ||
    if cc && let Some(ref tbl) = profile.observed_cargo_manifest_open_table {                                        // | || [B.2] VTC_C0    ||
        let msg = format!(concat!(                                                                                   // | || [B.2] VTC_C1A   ||
            "Cargo workspace config Block 2 forbids crate-manifest table [{}] ",                                     // | || [B.2] VTC_C1B   ||
            "(belongs in Cargo.toml)"), tbl);                                                                        // | || [B.2] VTC_C1C   ||
        hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT, msg, "Move crate table to Cargo.toml"));                   // | || [B.2] VTC_C2    ||
    }                                                                                                                // | || [B.2] VTC_CE    ||
    let Some(cls) = profile.declared_class() else { return; };                                                       // | || [B.2] VTC_CL    ||
    match split_class_and_subclass(cls) {                                                                            // | || [B.2] VTC_MT    ||
        Err(msg) => hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT,                                                // | || [B.2] VTC_ER    ||
            format!("@intake_posture {msg}"), "Fix @intake_posture class syntax")),                                  // | || [B.2] VTC_ER2   ||
        Ok((root, sub)) => {                                                                                         // | || [B.2] VTC_OK    ||
            if !rules.open_toml_classes.is_empty()                                                                   // | || [B.2] VTC_UK    ||
                && !rules.open_toml_classes.iter().any(|c| c == root)                                                // | || [B.2] VTC_UK0   ||
            {                                                                                                        // | || [B.2] VTC_UKB   ||
                hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT,                                                    // | || [B.2] VTC_UK1   ||
                    format!("Unknown @intake_posture TOML Opening class '{cls}'"),                                   // | || [B.2] VTC_UK2   ||
                    "Use toml_opening/cargo"));                                                                      // | || [B.2] VTC_UK2B  ||
            } else if root == "toml_opening" {                                                                       // | || [B.2] VTC_TO    ||
                if cs {                                                                                              // | || [B.2] VTC_TO1   ||
                    let exp = if cc { "config" } else { "manifest" };                                                // | || [B.2] VTC_TO2   ||
                    let msg = format!(concat!(                                                                       // | || [B.2] VTC_TO3A  ||
                        "@intake_posture class={} conflicts with Cargo-strict TOML ",                                // | || [B.2] VTC_TO3B  ||
                        "(expected class=cargo_opening.{})"), cls, exp);                                             // | || [B.2] VTC_TO3C  ||
                    hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT, msg,                                           // | || [B.2] VTC_TO4   ||
                        "Use cargo_opening.<manifest|config>"));                                                     // | || [B.2] VTC_TO4B  ||
                } else if let Some(s) = sub {                                                                        // | || [B.2] VTC_TO5   ||
                    if !rules.open_toml_subclasses.iter().any(|c| c == s) {                                          // | || [B.2] VTC_TO6   ||
                        let msg = format!(concat!(                                                                   // | || [B.2] VTC_TO7A  ||
                            "Unknown @intake_posture TOML Opening subclass '{}' ",                                   // | || [B.2] VTC_TO7B  ||
                            "(allowed: {:?})"), s, rules.open_toml_subclasses);                                      // | || [B.2] VTC_TO7C  ||
                        hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT, msg,                                       // | || [B.2] VTC_TO8   ||
                            "Use valid toml_opening subclass"));                                                     // | || [B.2] VTC_TO8B  ||
                    } else if fname.eq_ignore_ascii_case("track.toml") && s != "track" {                             // | || [B.2] VTC_TO9   ||
                        let msg = format!(concat!(                                                                   // | || [B.2] VTC_TOAA  ||
                            "@intake_posture class={} conflicts with track.toml ",                                   // | || [B.2] VTC_TOAB  ||
                            "(expected class=toml_opening.track)"), cls);                                            // | || [B.2] VTC_TOAC  ||
                        hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT, msg,                                       // | || [B.2] VTC_TOB   ||
                            "Set class=toml_opening.track"));                                                        // | || [B.2] VTC_TOBB  ||
                    } else if fname.eq_ignore_ascii_case("scripture_hash_ledger.toml")                               // | || [B.2] VTC_TOC   ||
                        && s != "ledger"                                                                             // | || [B.2] VTC_TOCB  ||
                    {                                                                                                // | || [B.2] VTC_TOCC  ||
                        let msg = format!(concat!(                                                                   // | || [B.2] VTC_TODA  ||
                            "@intake_posture class={} conflicts with hash ledger ",                                  // | || [B.2] VTC_TODB  ||
                            "(expected class=toml_opening.ledger)"), cls);                                           // | || [B.2] VTC_TODC  ||
                        hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT, msg,                                       // | || [B.2] VTC_TOE   ||
                            "Set class=toml_opening.ledger"));                                                       // | || [B.2] VTC_TOEB  ||
                    }                                                                                                // | || [B.2] VTC_TOF   ||
                }                                                                                                    // | || [B.2] VTC_TOG   ||
            } else if root == "cargo_opening" {                                                                      // | || [B.2] VTC_CO    ||
                if !cs {                                                                                             // | || [B.2] VTC_CO1   ||
                    let msg = format!(concat!("@intake_posture class={} used on non-Cargo TOML ",                    // | || [B.2] VTC_CO2A  ||
                        "(expected class=toml_opening)"), cls);                                                      // | || [B.2] VTC_CO2B  ||
                    hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT, msg,                                           // | || [B.2] VTC_CO3   ||
                        "Use toml_opening.<subclass>"));                                                             // | || [B.2] VTC_CO3B  ||
                } else if let Some(s) = sub {                                                                        // | || [B.2] VTC_CO4   ||
                    if !rules.open_cargo_subclasses.iter().any(|c| c == s) {                                         // | || [B.2] VTC_CO5   ||
                        let msg = format!(concat!(                                                                   // | || [B.2] VTC_CO6A  ||
                            "Unknown @intake_posture Cargo Opening subclass '{}' ",                                  // | || [B.2] VTC_CO6B  ||
                            "(allowed: {:?})"), s, rules.open_cargo_subclasses);                                     // | || [B.2] VTC_CO6C  ||
                        hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT, msg,                                       // | || [B.2] VTC_CO7   ||
                            "Use manifest or config subclass"));                                                     // | || [B.2] VTC_CO7B  ||
                    } else if cm && s != "manifest" {                                                                // | || [B.2] VTC_CO8   ||
                        let msg = format!(concat!(                                                                   // | || [B.2] VTC_CO9A  ||
                            "@intake_posture class={} conflicts with Cargo.toml ",                                   // | || [B.2] VTC_CO9B  ||
                            "(expected class=cargo_opening.manifest)"), cls);                                        // | || [B.2] VTC_CO9C  ||
                        hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT, msg,                                       // | || [B.2] VTC_COA   ||
                            "Set class=cargo_opening.manifest"));                                                    // | || [B.2] VTC_COAB  ||
                    } else if cc && s != "config" {                                                                  // | || [B.2] VTC_COB   ||
                        let msg = format!(concat!("@intake_posture class={} conflicts with ",                        // | || [B.2] VTC_COCA  ||
                            ".cargo/config.toml (expected class=cargo_opening.config)"), cls);                       // | || [B.2] VTC_COCB  ||
                        hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT, msg,                                       // | || [B.2] VTC_COD   ||
                            "Set class=cargo_opening.config"));                                                      // | || [B.2] VTC_CODB  ||
                    }                                                                                                // | || [B.2] VTC_COE   ||
                }                                                                                                    // | || [B.2] VTC_COF   ||
            }                                                                                                        // | || [B.2] VTC_COG   ||
        }                                                                                                            // | || [B.2] VTC_OKE   ||
    }                                                                                                                // | || [B.2] VTC_MTE   ||
}                                                                                                                    // | || [B.2] FN_VTCE   ||
/**
 * Validates `.slate` Opening classes and filename-bound subclasses (`cargo`, `config`, `cmake`).
 *
 * # Arguments
 * - `path`: Target `.slate` file path checked against filename-specific subclasses.
 * - `rules`: Active [`RuleSet`] supplying `open_slate_classes` and `open_slate_subclasses`.
 * - `profile`: Extracted [`IntakeBehavioralProfile`].
 * - `hard_errors`: Mutable vector receiving `DIAG_OPEN_CLASS_CONFLICT` violations.
 *
 * # Returns
 * `()` after verifying `slate_opening` or legacy `toml_opening` class and subclass rules.
 *
 * # Panics & Invariants
 * Returns early when no `class` token was declared; never panics.
 *
 * # Diagnostic & DAR Codes
 * Unknown or mismatched Slate classes emit `[E-OPEN-0204 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.2] DOC_VSL   ||
fn verify_slate_class(                                                                                               // | || [B.2] FN_VSL    ||
    path: &Path, rules: &RuleSet, profile: &IntakeBehavioralProfile,                                                 // | || [B.2] VSL_A1    ||
    hard_errors: &mut Vec<(Option<usize>, OmniDiagCode, String, &'static str)>,                                      // | || [B.2] VSL_A2    ||
) {                                                                                                                  // | || [B.2] VSL_SIG   ||
    let Some(cls) = profile.declared_class() else { return; };                                                       // | || [B.2] VSL_CL    ||
    let fname = path.file_name().and_then(|s| s.to_str()).unwrap_or("");                                             // | || [B.2] VSL_FN    ||
    match split_class_and_subclass(cls) {                                                                            // | || [B.2] VSL_MT    ||
        Err(msg) => hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT,                                                // | || [B.2] VSL_ER    ||
            format!("@intake_posture {msg}"), "Fix @intake_posture class syntax")),                                  // | || [B.2] VSL_ER2   ||
        Ok((root, sub)) => {                                                                                         // | || [B.2] VSL_OK    ||
            if rules.open_slate_classes.iter().any(|c| c == root) {                                                  // | || [B.2] VSL_SL    ||
                if let Some(s) = sub {                                                                               // | || [B.2] VSL_SB    ||
                    if !rules.open_slate_subclasses.iter().any(|c| c == s) {                                         // | || [B.2] VSL_S1    ||
                        let msg = format!(concat!(                                                                   // | || [B.2] VSL_S2A   ||
                            "Unknown @intake_posture Slate Opening subclass '{}' ",                                  // | || [B.2] VSL_S2B   ||
                            "(allowed: {:?})"), s, rules.open_slate_subclasses);                                     // | || [B.2] VSL_S2C   ||
                        hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT, msg,                                       // | || [B.2] VSL_S3    ||
                            "Use valid slate_opening subclass"));                                                    // | || [B.2] VSL_S3B   ||
                    } else if fname.eq_ignore_ascii_case("cargo.slate") && s != "cargo_manifest" {                   // | || [B.2] VSL_S4    ||
                        let msg = format!(concat!(                                                                   // | || [B.2] VSL_S5A   ||
                            "@intake_posture class={} conflicts with cargo.slate ",                                  // | || [B.2] VSL_S5B   ||
                            "(expected class=slate_opening.cargo_manifest)"), cls);                                  // | || [B.2] VSL_S5C   ||
                        hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT, msg,                                       // | || [B.2] VSL_S6    ||
                            "Set slate_opening.cargo_manifest"));                                                    // | || [B.2] VSL_S6B   ||
                    } else if fname.eq_ignore_ascii_case("config.slate") && s != "cargo_config" {                    // | || [B.2] VSL_S7    ||
                        let msg = format!(concat!(                                                                   // | || [B.2] VSL_S8A   ||
                            "@intake_posture class={} conflicts with config.slate ",                                 // | || [B.2] VSL_S8B   ||
                            "(expected class=slate_opening.cargo_config)"), cls);                                    // | || [B.2] VSL_S8C   ||
                        hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT, msg,                                       // | || [B.2] VSL_S9    ||
                            "Set slate_opening.cargo_config"));                                                      // | || [B.2] VSL_S9B   ||
                    } else if fname.eq_ignore_ascii_case("cmake.slate") && s != "cmake" {                            // | || [B.2] VSL_SA    ||
                        let msg = format!(concat!(                                                                   // | || [B.2] VSL_SBA   ||
                            "@intake_posture class={} conflicts with cmake.slate ",                                  // | || [B.2] VSL_SBB   ||
                            "(expected class=slate_opening.cmake)"), cls);                                           // | || [B.2] VSL_SBC   ||
                        hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT, msg,                                       // | || [B.2] VSL_SC    ||
                            "Set slate_opening.cmake"));                                                             // | || [B.2] VSL_SCB   ||
                    }                                                                                                // | || [B.2] VSL_SD    ||
                }                                                                                                    // | || [B.2] VSL_SBE   ||
            } else if rules.open_toml_classes.iter().any(|c| c == root) {                                            // | || [B.2] VSL_TM    ||
                let allowed = if root == "cargo_opening" { &rules.open_cargo_subclasses }                            // | || [B.2] VSL_TM1   ||
                    else { &rules.open_toml_subclasses };                                                            // | || [B.2] VSL_TM2   ||
                if let Some(s) = sub && !allowed.iter().any(|c| c == s) {                                            // | || [B.2] VSL_TM3   ||
                    let msg = format!(concat!("Unknown @intake_posture subclass '{}' for '{}' ",                     // | || [B.2] VSL_TM4A  ||
                        "(allowed: {:?})"), s, root, allowed);                                                       // | || [B.2] VSL_TM4B  ||
                    hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT, msg, "Use valid subclass"));                   // | || [B.2] VSL_TM5   ||
                }                                                                                                    // | || [B.2] VSL_TME   ||
            } else {                                                                                                 // | || [B.2] VSL_UK    ||
                hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT,                                                    // | || [B.2] VSL_UK1   ||
                    format!("Unknown @intake_posture Slate Opening class '{cls}'"),                                  // | || [B.2] VSL_UK2   ||
                    "Use slate_opening.<subcls>"));                                                                  // | || [B.2] VSL_UK2B  ||
            }                                                                                                        // | || [B.2] VSL_UKE   ||
        }                                                                                                            // | || [B.2] VSL_OKE   ||
    }                                                                                                                // | || [B.2] VSL_MTE   ||
}                                                                                                                    // | || [B.2] FN_VSLE   ||
/**
 * Validates `.frame` Opening classes (`frame_opening.<track|module|house>`).
 *
 * # Arguments
 * - `path`: Target `.frame` file path checked for `track.frame` subclass alignment.
 * - `profile`: Extracted [`IntakeBehavioralProfile`].
 * - `hard_errors`: Mutable vector receiving `DIAG_OPEN_CLASS_CONFLICT` faults.
 *
 * # Returns
 * `()` after verifying `frame_opening` root and permitted subclasses.
 *
 * # Panics & Invariants
 * Returns early when no `class` token was declared; never panics.
 *
 * # Diagnostic & DAR Codes
 * Unknown or conflicting Frame classes emit `[E-OPEN-0204 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.2] DOC_VFR   ||
fn verify_frame_class(                                                                                               // | || [B.2] FN_VFR    ||
    path: &Path, profile: &IntakeBehavioralProfile,                                                                  // | || [B.2] VFR_A1    ||
    hard_errors: &mut Vec<(Option<usize>, OmniDiagCode, String, &'static str)>,                                      // | || [B.2] VFR_A2    ||
) {                                                                                                                  // | || [B.2] VFR_SIG   ||
    const SUBS: &[&str] = &["track", "module", "house"];                                                             // | || [B.2] VFR_SB    ||
    let Some(cls) = profile.declared_class() else { return; };                                                       // | || [B.2] VFR_CL    ||
    let fname = path.file_name().and_then(|s| s.to_str()).unwrap_or("");                                             // | || [B.2] VFR_FN    ||
    match split_class_and_subclass(cls) {                                                                            // | || [B.2] VFR_MT    ||
        Err(msg) => hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT,                                                // | || [B.2] VFR_ER    ||
            format!("@intake_posture {msg}"), "Fix @intake_posture class syntax")),                                  // | || [B.2] VFR_ER2   ||
        Ok((root, sub)) => {                                                                                         // | || [B.2] VFR_OK    ||
            if root == "frame_opening" {                                                                             // | || [B.2] VFR_R0    ||
                if let Some(s) = sub {                                                                               // | || [B.2] VFR_R1    ||
                    if !SUBS.contains(&s) {                                                                          // | || [B.2] VFR_R2    ||
                        let msg = format!(concat!(                                                                   // | || [B.2] VFR_R3A   ||
                            "Unknown @intake_posture Frame Opening subclass '{}' ",                                  // | || [B.2] VFR_R3B   ||
                            "(allowed: {:?})"), s, SUBS);                                                            // | || [B.2] VFR_R3C   ||
                        hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT, msg,                                       // | || [B.2] VFR_R4    ||
                            "Use track|module|house"));                                                              // | || [B.2] VFR_R4B   ||
                    } else if fname.eq_ignore_ascii_case("track.frame") && s != "track" {                            // | || [B.2] VFR_R5    ||
                        let msg = format!(concat!(                                                                   // | || [B.2] VFR_R6A   ||
                            "@intake_posture class={} conflicts with track.frame ",                                  // | || [B.2] VFR_R6B   ||
                            "(expected class=frame_opening.track)"), cls);                                           // | || [B.2] VFR_R6C   ||
                        hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT, msg,                                       // | || [B.2] VFR_R7    ||
                            "Set class=frame_opening.track"));                                                       // | || [B.2] VFR_R7B   ||
                    }                                                                                                // | || [B.2] VFR_R8    ||
                }                                                                                                    // | || [B.2] VFR_R9    ||
            } else {                                                                                                 // | || [B.2] VFR_UK    ||
                let msg = format!(concat!("Unknown @intake_posture Frame Opening class '{}' ",                       // | || [B.2] VFR_UKA   ||
                    "(expected frame_opening.<track|module|house>)"), cls);                                          // | || [B.2] VFR_UKB   ||
                hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT, msg,                                               // | || [B.2] VFR_UKC   ||
                    "Use frame_opening.<track|module|house>"));                                                      // | || [B.2] VFR_UKC2  ||
            }                                                                                                        // | || [B.2] VFR_UKE   ||
        }                                                                                                            // | || [B.2] VFR_OKE   ||
    }                                                                                                                // | || [B.2] VFR_MTE   ||
}                                                                                                                    // | || [B.2] FN_VFRE   ||
/**
 * Validates `.tablet` Opening classes (`tablet_opening.<subclass>` and legacy `toml_opening`).
 *
 * # Arguments
 * - `rules`: Active [`RuleSet`] supplying legacy `open_toml_subclasses`.
 * - `profile`: Extracted [`IntakeBehavioralProfile`].
 * - `hard_errors`: Mutable vector receiving `DIAG_OPEN_CLASS_CONFLICT` faults.
 *
 * # Returns
 * `()` after checking `tablet_opening` or legacy `toml_opening` class/subclass membership.
 *
 * # Panics & Invariants
 * Returns early when no `class` token was declared; never panics.
 *
 * # Diagnostic & DAR Codes
 * Unknown Tablet classes or subclasses emit `[E-OPEN-0204 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.2] DOC_VTB   ||
fn verify_tablet_class(                                                                                              // | || [B.2] FN_VTB    ||
    rules: &RuleSet, profile: &IntakeBehavioralProfile,                                                              // | || [B.2] VTB_A1    ||
    hard_errors: &mut Vec<(Option<usize>, OmniDiagCode, String, &'static str)>,                                      // | || [B.2] VTB_A2    ||
) {                                                                                                                  // | || [B.2] VTB_SIG   ||
    const SUBS: &[&str] = &["abi", "data", "error_codes", "profile", "config", "rules", "rule"];                     // | || [B.2] VTB_SB    ||
    let Some(cls) = profile.declared_class() else { return; };                                                       // | || [B.2] VTB_CL    ||
    match split_class_and_subclass(cls) {                                                                            // | || [B.2] VTB_MT    ||
        Err(msg) => hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT,                                                // | || [B.2] VTB_ER    ||
            format!("@intake_posture {msg}"), "Fix @intake_posture class syntax")),                                  // | || [B.2] VTB_ER2   ||
        Ok((root, sub)) => {                                                                                         // | || [B.2] VTB_OK    ||
            if root == "tablet_opening" {                                                                            // | || [B.2] VTB_R0    ||
                if let Some(s) = sub && !SUBS.contains(&s) {                                                         // | || [B.2] VTB_R1    ||
                    let msg = format!(concat!(                                                                       // | || [B.2] VTB_R2A   ||
                        "Unknown @intake_posture Tablet Opening subclass '{}' ",                                     // | || [B.2] VTB_R2B   ||
                        "(allowed: {:?})"), s, SUBS);                                                                // | || [B.2] VTB_R2C   ||
                    hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT, msg,                                           // | || [B.2] VTB_R3    ||
                        "Use valid tablet_opening subclass"));                                                       // | || [B.2] VTB_R3B   ||
                }                                                                                                    // | || [B.2] VTB_R4    ||
            } else if root == "toml_opening" {                                                                       // | || [B.2] VTB_L0    ||
                if let Some(s) = sub && !rules.open_toml_subclasses.iter().any(|c| c == s) {                         // | || [B.2] VTB_L1    ||
                    let msg = format!(concat!(                                                                       // | || [B.2] VTB_L2A   ||
                        "Unknown @intake_posture legacy Tablet subclass '{}' ",                                      // | || [B.2] VTB_L2B   ||
                        "(allowed: {:?})"), s, rules.open_toml_subclasses);                                          // | || [B.2] VTB_L2C   ||
                    hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT, msg,                                           // | || [B.2] VTB_L3    ||
                        "Use valid tablet_opening subclass"));                                                       // | || [B.2] VTB_L3B   ||
                }                                                                                                    // | || [B.2] VTB_L4    ||
            } else {                                                                                                 // | || [B.2] VTB_UK    ||
                let msg = format!(concat!("Unknown @intake_posture Tablet Opening class '{}' ",                      // | || [B.2] VTB_UKA   ||
                    "(expected tablet_opening.<subclass>)"), cls);                                                   // | || [B.2] VTB_UKB   ||
                hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT, msg,                                               // | || [B.2] VTB_UKC   ||
                    "Use tablet_opening.<subclass>"));                                                               // | || [B.2] VTB_UKC2  ||
            }                                                                                                        // | || [B.2] VTB_UKE   ||
        }                                                                                                            // | || [B.2] VTB_OKE   ||
    }                                                                                                                // | || [B.2] VTB_MTE   ||
}                                                                                                                    // | || [B.2] FN_VTBE   ||
/**
 * Validates CMake Opening classes (`cmake_opening.<orchestrator|module>` and legacy roots).
 *
 * # Arguments
 * - `path`: Target CMake path distinguishing `CMakeLists.txt` orchestrators vs `*.cmake` modules.
 * - `rules`: Active [`RuleSet`] supplying `open_cmake_classes`.
 * - `profile`: Extracted [`IntakeBehavioralProfile`].
 * - `hard_errors`: Mutable vector receiving `DIAG_OPEN_CLASS_CONFLICT` faults.
 *
 * # Returns
 * `()` after checking CMake orchestrator/module class and subclass alignment.
 *
 * # Panics & Invariants
 * Returns early when no `class` token was declared; never panics.
 *
 * # Diagnostic & DAR Codes
 * Conflicting CMake classes emit `[E-OPEN-0204 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.2] DOC_VCM   ||
fn verify_cmake_class(                                                                                               // | || [B.2] FN_VCM    ||
    path: &Path, rules: &RuleSet, profile: &IntakeBehavioralProfile,                                                 // | || [B.2] VCM_A1    ||
    hard_errors: &mut Vec<(Option<usize>, OmniDiagCode, String, &'static str)>,                                      // | || [B.2] VCM_A2    ||
) {                                                                                                                  // | || [B.2] VCM_SIG   ||
    const SUBS: &[&str] = &["orchestrator", "module"];                                                               // | || [B.2] VCM_SB    ||
    let cm_mod = is_cmake_module_path(path);                                                                         // | || [B.2] VCM_MD    ||
    let Some(cls) = profile.declared_class() else { return; };                                                       // | || [B.2] VCM_CL    ||
    match split_class_and_subclass(cls) {                                                                            // | || [B.2] VCM_MT    ||
        Err(msg) => hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT,                                                // | || [B.2] VCM_ER    ||
            format!("@intake_posture {msg}"), "Fix @intake_posture class syntax")),                                  // | || [B.2] VCM_ER2   ||
        Ok((root, sub)) => {                                                                                         // | || [B.2] VCM_OK    ||
            if !rules.open_cmake_classes.is_empty()                                                                  // | || [B.2] VCM_UK    ||
                && !rules.open_cmake_classes.iter().any(|c| c == root)                                               // | || [B.2] VCM_UK0   ||
            {                                                                                                        // | || [B.2] VCM_UKB   ||
                hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT,                                                    // | || [B.2] VCM_UK1   ||
                    format!("Unknown @intake_posture CMake Opening class '{cls}'"),                                  // | || [B.2] VCM_UK2   ||
                    "Use cmake_opening.<subcls>"));                                                                  // | || [B.2] VCM_UK2B  ||
            } else if root == "cmake_opening" {                                                                      // | || [B.2] VCM_R0    ||
                if let Some(s) = sub {                                                                               // | || [B.2] VCM_R1    ||
                    if !SUBS.contains(&s) {                                                                          // | || [B.2] VCM_R2    ||
                        let msg = format!(concat!(                                                                   // | || [B.2] VCM_R3A   ||
                            "Unknown @intake_posture CMake Opening subclass '{}' ",                                  // | || [B.2] VCM_R3B   ||
                            "(allowed: {:?})"), s, SUBS);                                                            // | || [B.2] VCM_R3C   ||
                        hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT, msg,                                       // | || [B.2] VCM_R4    ||
                            "Use orchestrator or module"));                                                          // | || [B.2] VCM_R4B   ||
                    } else if cm_mod && s != "module" {                                                              // | || [B.2] VCM_R5    ||
                        let msg = format!(concat!(                                                                   // | || [B.2] VCM_R6A   ||
                            "@intake_posture class={} used on CMake module (*.cmake) ",                              // | || [B.2] VCM_R6B   ||
                            "(expected class=cmake_opening.module or legacy ",                                       // | || [B.2] VCM_R6C   ||
                            "class=cmake_module)"), cls);                                                            // | || [B.2] VCM_R6D   ||
                        hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT, msg,                                       // | || [B.2] VCM_R7    ||
                            "Use cmake_opening.module"));                                                            // | || [B.2] VCM_R7B   ||
                    } else if !cm_mod && s != "orchestrator" {                                                       // | || [B.2] VCM_R8    ||
                        let msg = format!(concat!(                                                                   // | || [B.2] VCM_R9A   ||
                            "@intake_posture class={} used on CMakeLists.txt orchestrator ",                         // | || [B.2] VCM_R9B   ||
                            "(expected class=cmake_opening.orchestrator or legacy ",                                 // | || [B.2] VCM_R9C   ||
                            "class=cmake_orchestrator)"), cls);                                                      // | || [B.2] VCM_R9D   ||
                        hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT, msg,                                       // | || [B.2] VCM_RA    ||
                            "Use cmake_opening.orchestrator"));                                                      // | || [B.2] VCM_RAB   ||
                    }                                                                                                // | || [B.2] VCM_RB    ||
                }                                                                                                    // | || [B.2] VCM_RC    ||
            } else if sub.is_some() {                                                                                // | || [B.2] VCM_LG0   ||
                let msg = format!(concat!("@intake_posture legacy class={} cannot take subclass ",                   // | || [B.2] VCM_LG1A  ||
                    "(use class=cmake_opening.<orchestrator|module>)"), cls);                                        // | || [B.2] VCM_LG1B  ||
                hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT, msg,                                               // | || [B.2] VCM_LG2   ||
                    "Use cmake_opening.<orchestrator|module>"));                                                     // | || [B.2] VCM_LG2B  ||
            } else if cm_mod && root == "cmake_orchestrator" {                                                       // | || [B.2] VCM_LG3   ||
                let msg = concat!(                                                                                   // | || [B.2] VCM_LG4A  ||
                    "@intake_posture class=cmake_orchestrator used on CMake module (*.cmake) ",                      // | || [B.2] VCM_LG4B  ||
                    "(expected class=cmake_opening.module or legacy class=cmake_module)",                            // | || [B.2] VCM_LG4C  ||
                ).to_string();                                                                                       // | || [B.2] VCM_LG4D  ||
                hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT, msg, "Use cmake_opening.module"));                 // | || [B.2] VCM_LG5   ||
            } else if !cm_mod && root == "cmake_module" {                                                            // | || [B.2] VCM_LG6   ||
                let msg = concat!(                                                                                   // | || [B.2] VCM_LG7A  ||
                    "@intake_posture class=cmake_module used on CMakeLists.txt orchestrator ",                       // | || [B.2] VCM_LG7B  ||
                    "(expected class=cmake_opening.orchestrator or legacy ",                                         // | || [B.2] VCM_LG7C  ||
                    "class=cmake_orchestrator)",                                                                     // | || [B.2] VCM_LG7D  ||
                ).to_string();                                                                                       // | || [B.2] VCM_LG7E  ||
                hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT, msg,                                               // | || [B.2] VCM_LG8   ||
                    "Use cmake_opening.orchestrator"));                                                              // | || [B.2] VCM_LG8B  ||
            }                                                                                                        // | || [B.2] VCM_LGE   ||
        }                                                                                                            // | || [B.2] VCM_OKE   ||
    }                                                                                                                // | || [B.2] VCM_MTE   ||
}                                                                                                                    // | || [B.2] FN_VCME   ||
/**
 * Validates Makefile Opening classes (`makefile_opening.<hub|forwarder>` and legacy roots).
 *
 * # Arguments
 * - `path`: Target Makefile path checked for forwarder template alignment.
 * - `rules`: Active [`RuleSet`] supplying `open_makefile_classes` and `makefile_subclasses`.
 * - `profile`: Extracted [`IntakeBehavioralProfile`].
 * - `hard_errors`: Mutable vector receiving `DIAG_OPEN_CLASS_CONFLICT` faults.
 *
 * # Returns
 * `()` after checking Makefile root, subclass, and forwarder compatibility.
 *
 * # Panics & Invariants
 * Returns early when no `class` token was declared; never panics.
 *
 * # Diagnostic & DAR Codes
 * Conflicting Makefile classes emit `[E-OPEN-0204 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.2] DOC_VMK   ||
fn verify_makefile_class(                                                                                            // | || [B.2] FN_VMK    ||
    path: &Path, rules: &RuleSet, profile: &IntakeBehavioralProfile,                                                 // | || [B.2] VMK_A1    ||
    hard_errors: &mut Vec<(Option<usize>, OmniDiagCode, String, &'static str)>,                                      // | || [B.2] VMK_A2    ||
) {                                                                                                                  // | || [B.2] VMK_SIG   ||
    let Some(cls) = profile.declared_class() else { return; };                                                       // | || [B.2] VMK_CL    ||
    let is_fwd = path.file_name().and_then(|s| s.to_str())                                                           // | || [B.2] VMK_FW0   ||
        .is_some_and(|n| n.to_ascii_lowercase().contains("forwarder"));                                              // | || [B.2] VMK_FW1   ||
    match split_class_and_subclass(cls) {                                                                            // | || [B.2] VMK_MT    ||
        Err(msg) => hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT,                                                // | || [B.2] VMK_ER    ||
            format!("@intake_posture {msg}"), "Fix @intake_posture class syntax")),                                  // | || [B.2] VMK_ER2   ||
        Ok((root, sub)) => {                                                                                         // | || [B.2] VMK_OK    ||
            if !rules.open_makefile_classes.iter().any(|c| c == root) {                                              // | || [B.2] VMK_UK    ||
                let msg = format!(concat!("Unknown @intake_posture Makefile Opening class '{}' ",                    // | || [B.2] VMK_UK1A  ||
                    "(expected makefile_opening.<hub|forwarder>)"), cls);                                            // | || [B.2] VMK_UK1B  ||
                hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT, msg,                                               // | || [B.2] VMK_UK2   ||
                    "Use makefile_opening.<hub|forwarder>"));                                                        // | || [B.2] VMK_UK2B  ||
            } else if root == "makefile_opening" {                                                                   // | || [B.2] VMK_R0    ||
                if let Some(s) = sub {                                                                               // | || [B.2] VMK_R1    ||
                    if !rules.makefile_subclasses.iter().any(|c| c == s) {                                           // | || [B.2] VMK_R2    ||
                        let msg = format!(concat!("Unknown @intake_posture Makefile subclass '{}' ",                 // | || [B.2] VMK_R3A   ||
                            "(allowed: {:?})"), s, rules.makefile_subclasses);                                       // | || [B.2] VMK_R3B   ||
                        hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT, msg,                                       // | || [B.2] VMK_R4    ||
                            "Use hub or forwarder"));                                                                // | || [B.2] VMK_R4B   ||
                    } else if is_fwd && s != "forwarder" {                                                           // | || [B.2] VMK_R5    ||
                        let msg = format!(concat!(                                                                   // | || [B.2] VMK_R6A   ||
                            "@intake_posture class={} conflicts with forwarder template ",                           // | || [B.2] VMK_R6B   ||
                            "(expected class=makefile_opening.forwarder)"), cls);                                    // | || [B.2] VMK_R6C   ||
                        hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT, msg,                                       // | || [B.2] VMK_R7    ||
                            "Use makefile_opening.forwarder"));                                                      // | || [B.2] VMK_R7B   ||
                    }                                                                                                // | || [B.2] VMK_R8    ||
                }                                                                                                    // | || [B.2] VMK_R9    ||
            } else if sub.is_some() {                                                                                // | || [B.2] VMK_LG0   ||
                let msg = format!(concat!("@intake_posture legacy class={} cannot take subclass ",                   // | || [B.2] VMK_LG1A  ||
                    "(use makefile_opening.<hub|forwarder>)"), cls);                                                 // | || [B.2] VMK_LG1B  ||
                hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT, msg,                                               // | || [B.2] VMK_LG2   ||
                    "Use makefile_opening.<hub|forwarder>"));                                                        // | || [B.2] VMK_LG2B  ||
            }                                                                                                        // | || [B.2] VMK_LGE   ||
        }                                                                                                            // | || [B.2] VMK_OKE   ||
    }                                                                                                                // | || [B.2] VMK_MTE   ||
}                                                                                                                    // | || [B.2] FN_VMKE   ||
/**
 * Validates C and C++ Opening classes (`c_opening.*` / `cpp_opening.*`) against file extensions.
 *
 * # Arguments
 * - `path`: Target C/C++ path whose extension distinguishes headers (`.h`/`.hpp`) from units.
 * - `rules`: Active [`RuleSet`] supplying `open_c_classes` and `c_subclasses`.
 * - `profile`: Extracted [`IntakeBehavioralProfile`].
 * - `hard_errors`: Mutable vector receiving `DIAG_OPEN_CLASS_CONFLICT` faults.
 *
 * # Returns
 * `()` after verifying C vs C++ root alignment and header vs unit subclass constraints.
 *
 * # Panics & Invariants
 * Returns early when no `class` token was declared; never panics on extensionless paths.
 *
 * # Diagnostic & DAR Codes
 * Cross-language or header/unit mismatches emit `[E-OPEN-0204 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.2] DOC_VCC   ||
fn verify_c_class(                                                                                                   // | || [B.2] FN_VCC    ||
    path: &Path, rules: &RuleSet, profile: &IntakeBehavioralProfile,                                                 // | || [B.2] VCC_A1    ||
    hard_errors: &mut Vec<(Option<usize>, OmniDiagCode, String, &'static str)>,                                      // | || [B.2] VCC_A2    ||
) {                                                                                                                  // | || [B.2] VCC_SIG   ||
    let Some(cls) = profile.declared_class() else { return; };                                                       // | || [B.2] VCC_CL    ||
    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");                                               // | || [B.2] VCC_EX    ||
    let is_sub_t = path.file_name().and_then(|s| s.to_str()).unwrap_or("")                                           // | || [B.2] VCC_ST0   ||
        .to_ascii_lowercase().contains("_sub_orchestrator.");                                                        // | || [B.2] VCC_ST1   ||
    let is_ch = ext.eq_ignore_ascii_case("h");                                                                       // | || [B.2] VCC_CH    ||
    let is_cph = ext.eq_ignore_ascii_case("hpp") || ext.eq_ignore_ascii_case("hh");                                  // | || [B.2] VCC_CPH   ||
    let is_cu = ext.eq_ignore_ascii_case("c");                                                                       // | || [B.2] VCC_CU    ||
    let is_cpu = ext.eq_ignore_ascii_case("cpp") || ext.eq_ignore_ascii_case("cc")                                   // | || [B.2] VCC_CPU0  ||
        || ext.eq_ignore_ascii_case("cxx");                                                                          // | || [B.2] VCC_CPU1  ||
    let hdr_ok = |s: &str| {                                                                                         // | || [B.2] VCC_HOK   ||
        matches!(s, "base" | "header" | "sub_orchestrator" | "orchestrator" | "reader" | "abi")                      // | || [B.2] VCC_HOK2  ||
    };                                                                                                               // | || [B.2] VCC_HOK3  ||
    let unit_ok = |s: &str| matches!(s, "unit" | "entry" | "probe");                                                 // | || [B.2] VCC_UOK   ||
    match split_class_and_subclass(cls) {                                                                            // | || [B.2] VCC_MT    ||
        Err(msg) => hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT,                                                // | || [B.2] VCC_ER    ||
            format!("@intake_posture {msg}"), "Fix @intake_posture class syntax")),                                  // | || [B.2] VCC_ER2   ||
        Ok((root, sub)) => {                                                                                         // | || [B.2] VCC_OK    ||
            if !rules.open_c_classes.is_empty() && !rules.open_c_classes.iter().any(|c| c == root) {                 // | || [B.2] VCC_UK    ||
                hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT,                                                    // | || [B.2] VCC_UK1   ||
                    format!("Unknown @intake_posture C/C++ Opening class '{cls}'"),                                  // | || [B.2] VCC_UK2   ||
                    "Use c_opening/cpp_opening"));                                                                   // | || [B.2] VCC_UK2B  ||
            } else if root == "c_opening" || root == "cpp_opening" {                                                 // | || [B.2] VCC_R0    ||
                let want_cpp = root == "cpp_opening";                                                                // | || [B.2] VCC_WC    ||
                if (!want_cpp && (is_cph || is_cpu)) || (want_cpp && (is_ch || is_cu)) {                             // | || [B.2] VCC_CF0   ||
                    let (lang, exp) = if want_cpp {                                                                  // | || [B.2] VCC_CF1   ||
                        ("C", "c_opening")                                                                           // | || [B.2] VCC_CF1B  ||
                    } else { ("C++", "cpp_opening") };                                                               // | || [B.2] VCC_CF1C  ||
                    let msg = format!(concat!(                                                                       // | || [B.2] VCC_CF2A  ||
                        "@intake_posture class={} conflicts with {} file (.{}) ",                                    // | || [B.2] VCC_CF2B  ||
                        "(expected class={}.<subclass>)"), cls, lang, ext, exp);                                     // | || [B.2] VCC_CF2C  ||
                    hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT, msg,                                           // | || [B.2] VCC_CF3   ||
                        "Match c_opening vs cpp_opening"));                                                          // | || [B.2] VCC_CF3B  ||
                } else if let Some(s) = sub {                                                                        // | || [B.2] VCC_SB0   ||
                    if !rules.c_subclasses.iter().any(|c| c == s) {                                                  // | || [B.2] VCC_SB1   ||
                        let lbl = if want_cpp { "C++" } else { "C" };                                                // | || [B.2] VCC_SB2   ||
                        let msg = format!(concat!(                                                                   // | || [B.2] VCC_SB3A  ||
                            "Unknown @intake_posture {} Opening subclass '{}' ",                                     // | || [B.2] VCC_SB3B  ||
                            "(allowed: {:?})"), lbl, s, rules.c_subclasses);                                         // | || [B.2] VCC_SB3C  ||
                        hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT, msg,                                       // | || [B.2] VCC_SB4   ||
                            "Use valid C/C++ subclass"));                                                            // | || [B.2] VCC_SB4B  ||
                    } else if is_sub_t && s != "sub_orchestrator" {                                                  // | || [B.2] VCC_SB5   ||
                        let msg = format!(concat!(                                                                   // | || [B.2] VCC_SB6A  ||
                            "@intake_posture class={} conflicts with sub-orchestrator ",                             // | || [B.2] VCC_SB6B  ||
                            "template (expected class={}.sub_orchestrator)"), cls, root);                            // | || [B.2] VCC_SB6C  ||
                        hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT, msg,                                       // | || [B.2] VCC_SB7   ||
                            "Use .sub_orchestrator subclass"));                                                      // | || [B.2] VCC_SB7B  ||
                    } else if (is_ch || is_cph) && !hdr_ok(s) {                                                      // | || [B.2] VCC_SB8   ||
                        let lbl = if is_cph { "C++ header (.hpp)" } else { "C header (.h)" };                        // | || [B.2] VCC_SB9   ||
                        let msg = format!(concat!("@intake_posture class={} conflicts with {} ",                     // | || [B.2] VCC_SBAA  ||
                            "(expected base|header|sub_orchestrator|orchestrator|",                                  // | || [B.2] VCC_SBAB  ||
                            "reader|abi)"), cls, lbl);                                                               // | || [B.2] VCC_SBAC  ||
                        hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT, msg,                                       // | || [B.2] VCC_SBB   ||
                            "Use header subclass"));                                                                 // | || [B.2] VCC_SBB2  ||
                    } else if (is_cu || is_cpu) && !unit_ok(s) {                                                     // | || [B.2] VCC_SBC   ||
                        let lbl = if is_cpu { "C++ unit (.cpp)" } else { "C unit (.c)" };                            // | || [B.2] VCC_SBD   ||
                        let msg = format!(concat!("@intake_posture class={} conflicts with {} ",                     // | || [B.2] VCC_SBEA  ||
                            "(expected class={}.unit, {}.entry, or {}.probe)"),                                      // | || [B.2] VCC_SBEB  ||
                            cls, lbl, root, root, root);                                                             // | || [B.2] VCC_SBEC  ||
                        hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT, msg,                                       // | || [B.2] VCC_SBF   ||
                            "Use unit|entry|probe subclass"));                                                       // | || [B.2] VCC_SBF2  ||
                    }                                                                                                // | || [B.2] VCC_SBG   ||
                }                                                                                                    // | || [B.2] VCC_SBE2  ||
            } else if sub.is_some() {                                                                                // | || [B.2] VCC_LG0   ||
                let msg = format!(concat!("@intake_posture legacy class={} cannot take subclass ",                   // | || [B.2] VCC_LG1A  ||
                    "(use c_opening.<subclass> or cpp_opening.<subclass>)"), cls);                                   // | || [B.2] VCC_LG1B  ||
                hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT, msg,                                               // | || [B.2] VCC_LG2   ||
                    "Use c_opening/cpp_opening.<subclass>"));                                                        // | || [B.2] VCC_LG2B  ||
            } else if is_ch && !matches!(root, "c_header" | "c_sub_orchestrator") {                                  // | || [B.2] VCC_LG3   ||
                hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT,                                                    // | || [B.2] VCC_LG4   ||
                    format!("@intake_posture class={cls} conflicts with C header (.h)"),                             // | || [B.2] VCC_LG5   ||
                    "Use c_opening.header"));                                                                        // | || [B.2] VCC_LG5B  ||
            } else if is_cph && !matches!(root, "cpp_header" | "cpp_sub_orchestrator") {                             // | || [B.2] VCC_LG6   ||
                hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT,                                                    // | || [B.2] VCC_LG7   ||
                    format!("@intake_posture class={cls} conflicts with C++ header (.hpp)"),                         // | || [B.2] VCC_LG8   ||
                    "Use cpp_opening"));                                                                             // | || [B.2] VCC_LG8B  ||
            } else if is_cu && !matches!(root, "c_unit" | "c_probe") {                                               // | || [B.2] VCC_LG9   ||
                hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT,                                                    // | || [B.2] VCC_LGA   ||
                    format!("@intake_posture class={cls} conflicts with C unit (.c)"),                               // | || [B.2] VCC_LGB   ||
                    "Use c_opening.unit"));                                                                          // | || [B.2] VCC_LGB2  ||
            } else if is_cpu && !matches!(root, "cpp_unit" | "cpp_probe") {                                          // | || [B.2] VCC_LGC   ||
                hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT,                                                    // | || [B.2] VCC_LGD   ||
                    format!("@intake_posture class={cls} conflicts with C++ unit (.cpp)"),                           // | || [B.2] VCC_LGE   ||
                    "Use cpp_opening.unit"));                                                                        // | || [B.2] VCC_LGE2  ||
            }                                                                                                        // | || [B.2] VCC_LGF   ||
        }                                                                                                            // | || [B.2] VCC_OKE   ||
    }                                                                                                                // | || [B.2] VCC_MTE   ||
}                                                                                                                    // | || [B.2] FN_VCCE   ||
/**
 * Validates Rust or Go Opening classes and dotted subclasses against [`RuleSet`] rosters.
 *
 * # Arguments
 * - `profile`: Extracted [`IntakeBehavioralProfile`].
 * - `classes`: Permitted root class names for the language.
 * - `subs`: Permitted subclass identifiers for `exp_root`.
 * - `exp_root`: Modern dotted root (`"rust_opening"` or `"go_opening"`).
 * - `label`: Human-readable language name (`"Rust"` or `"Go"`) for diagnostics.
 * - `hard_errors`: Mutable vector receiving `DIAG_OPEN_CLASS_CONFLICT` faults.
 *
 * # Returns
 * `()` after checking class syntax, root membership, and dotted subclass rules.
 *
 * # Panics & Invariants
 * Returns early when no `class` token was declared; never panics.
 *
 * # Diagnostic & DAR Codes
 * Unknown classes or legacy subclass misuse emit `[E-OPEN-0204 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.2] DOC_VRG   ||
fn verify_rust_or_go_class(                                                                                          // | || [B.2] FN_VRG    ||
    profile: &IntakeBehavioralProfile, classes: &[String], subs: &[String], exp_root: &str,                          // | || [B.2] VRG_A1    ||
    label: &str, hard_errors: &mut Vec<(Option<usize>, OmniDiagCode, String, &'static str)>,                         // | || [B.2] VRG_A2    ||
) {                                                                                                                  // | || [B.2] VRG_SIG   ||
    let Some(cls) = profile.declared_class() else { return; };                                                       // | || [B.2] VRG_CL    ||
    match split_class_and_subclass(cls) {                                                                            // | || [B.2] VRG_MT    ||
        Err(msg) => hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT,                                                // | || [B.2] VRG_ER    ||
            format!("@intake_posture {msg}"), "Fix @intake_posture class syntax")),                                  // | || [B.2] VRG_ER2   ||
        Ok((root, sub)) => {                                                                                         // | || [B.2] VRG_OK    ||
            if !classes.is_empty() && !classes.iter().any(|c| c == root) {                                           // | || [B.2] VRG_UK    ||
                hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT,                                                    // | || [B.2] VRG_UK1   ||
                    format!(concat!(                                                                                 // | || [B.2] VRG_UK2   ||
                        "Unknown @intake_posture {} Opening class ",                                                 // | || [B.2] VRG_UK2B  ||
                        "'{}' (allowed: {:?})"), label, cls, classes),                                               // | || [B.2] VRG_UK2C  ||
                    "Use canonical Opening class for this language"));                                               // | || [B.2] VRG_UK3   ||
            } else if root == exp_root {                                                                             // | || [B.2] VRG_R0    ||
                if let Some(s) = sub && !subs.iter().any(|c| c == s) {                                               // | || [B.2] VRG_R1    ||
                    hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT,                                                // | || [B.2] VRG_R2    ||
                        format!(concat!(                                                                             // | || [B.2] VRG_R3    ||
                            "Unknown @intake_posture {} Opening subclass ",                                          // | || [B.2] VRG_R3B   ||
                            "'{}' (allowed: {:?})"), label, s, subs),                                                // | || [B.2] VRG_R3C   ||
                        "Use valid language Opening subclass"));                                                     // | || [B.2] VRG_R4    ||
                }                                                                                                    // | || [B.2] VRG_R5    ||
            } else if sub.is_some() {                                                                                // | || [B.2] VRG_LG0   ||
                let msg = format!(concat!("@intake_posture legacy class={} cannot take subclass ",                   // | || [B.2] VRG_LG1A  ||
                    "(use {}.<subclass>)"), cls, exp_root);                                                          // | || [B.2] VRG_LG1B  ||
                hard_errors.push((None, DIAG_OPEN_CLASS_CONFLICT, msg, "Use dotted Opening class"));                 // | || [B.2] VRG_LG2   ||
            }                                                                                                        // | || [B.2] VRG_LGE   ||
        }                                                                                                            // | || [B.2] VRG_OKE   ||
    }                                                                                                                // | || [B.2] VRG_MTE   ||
}                                                                                                                    // | || [B.2] FN_VRGE   ||
/**
 * Collects Block 2 Opening upgrade gaps and upgrades incomplete closed hulls to hard errors.
 *
 * # Arguments
 * - `kind`: Classified [`MetadataFileKind`] dispatching pure JSON, Generic, or Vault rules.
 * - `rules`: Active [`RuleSet`] defining required chambers, Z-relief, O.0 index, and room docs.
 * - `profile`: Extracted Block 2 [`IntakeBehavioralProfile`].
 * - `hard_errors`: Mutable vector receiving `DIAG_OPEN_INCOMPLETE_HULL` on incomplete Vaults.
 * - `gaps`: Mutable vector receiving itemized Block 2 upgrade debt gaps.
 *
 * # Returns
 * `()` after populating all grain-specific gaps and delegating `v0.2.0` subclass checks.
 *
 * # Panics & Invariants
 * Pure read-only inspection of `profile`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Incomplete closed vestibules emit `[E-OPEN-0205 | Tryte5 249/0xF9 TrapBounds]`
 * (`DIAG_OPEN_INCOMPLETE_HULL`); non-fatal gaps grade `Minimal` or `AlignedOutdated`.
 */                                                                                                                  // | || [B.2] DOC_COG   ||
fn collect_opening_gaps(                                                                                             // | || [B.2] FN_COG    ||
    kind: MetadataFileKind, rules: &RuleSet, profile: &IntakeBehavioralProfile,                                      // | || [B.2] COG_A1    ||
    hard_errors: &mut Vec<(Option<usize>, OmniDiagCode, String, &'static str)>,                                      // | || [B.2] COG_A2    ||
    gaps: &mut Vec<String>,                                                                                          // | || [B.2] COG_A3    ||
) {                                                                                                                  // | || [B.2] COG_SIG   ||
    if kind == MetadataFileKind::Json {                                                                              // | || [B.2] COG_JS0   ||
        if !profile.has_opening_index { gaps.push("json-std:o0_index".into()); }                                     // | || [B.2] COG_JS1   ||
        if profile.declared_posture.is_empty() { gaps.push("json-std:intake_posture".into()); }                      // | || [B.2] COG_JS2   ||
        if !profile.has_tri_audience { gaps.push("json-std:tri_audience".into()); }                                  // | || [B.2] COG_JS3   ||
        return;                                                                                                      // | || [B.2] COG_JSR   ||
    }                                                                                                                // | || [B.2] COG_JSE   ||
    if kind == MetadataFileKind::Generic {                                                                           // | || [B.2] COG_GN0   ||
        if profile.declared_posture.is_empty() {                                                                     // | || [B.2] COG_GN1   ||
            gaps.push("intake-posture (@intake_posture t=0 declaration)".into());                                    // | || [B.2] COG_GN2   ||
        }                                                                                                            // | || [B.2] COG_GN3   ||
        if !profile.has_tri_audience { gaps.push("generic-std:tri-audience".into()); }                               // | || [B.2] COG_GN4   ||
        return;                                                                                                      // | || [B.2] COG_GNR   ||
    }                                                                                                                // | || [B.2] COG_GNE   ||
    if kind.supports_vault_140() {                                                                                   // | || [B.2] COG_V0    ||
        if rules.open_forbid_orphan_preamble && profile.orphan_preamble_lines > 0 {                                  // | || [B.2] COG_OR0   ||
            gaps.push(format!("orphan-preamble ({} active line(s) stranded before BLOCK 2)",                         // | || [B.2] COG_OR1   ||
                profile.orphan_preamble_lines));                                                                     // | || [B.2] COG_OR2   ||
        }                                                                                                            // | || [B.2] COG_ORE   ||
        if rules.open_require_vestibule_140 && !profile.has_140_vestibule {                                          // | || [B.2] COG_VS0   ||
            gaps.push(format!(                                                                                       // | || [B.2] COG_VS1   ||
                "vestibule-{} (missing 140-col Block 2 Vestibule)", rules.vault_cols));                              // | || [B.2] COG_VS1B  ||
        }                                                                                                            // | || [B.2] COG_VSE   ||
        for c in &rules.open_standard_chambers {                                                                     // | || [B.2] COG_CH0   ||
            if matches!(                                                                                             // | || [B.2] COG_CHJ   ||
                kind, MetadataFileKind::Jsonc | MetadataFileKind::Yaml | MetadataFileKind::Modelfile                 // | || [B.2] COG_CHJ2  ||
                    | MetadataFileKind::Systemd                                                                      // | || [B.2] COG_CHJ3  ||
            ) && c == "O.4" { continue; }                                                                            // | || [B.2] COG_CHJ4  ||
            if !profile.chambers_found.contains(c) && !profile.omitted_chambers.contains(c) {                        // | || [B.2] COG_CH1   ||
                gaps.push(format!("chamber:{c}"));                                                                   // | || [B.2] COG_CH2   ||
            }                                                                                                        // | || [B.2] COG_CH3   ||
        }                                                                                                            // | || [B.2] COG_CHE   ||
        if !profile.is_open_border_doc {                                                                             // | || [B.2] COG_Z0    ||
            for z in &rules.meta_z_markers {                                                                         // | || [B.2] COG_Z1    ||
                if !profile.z_markers_found.contains(z) { gaps.push(format!("z-relief:{z}")); }                      // | || [B.2] COG_Z2    ||
            }                                                                                                        // | || [B.2] COG_Z3    ||
            if rules.open_require_flow_gate && !profile.has_flow_gate {                                              // | || [B.2] COG_FG0   ||
                gaps.push("flow-gate (V-SPACE / OPENING --> BODY)".into());                                          // | || [B.2] COG_FG1   ||
            }                                                                                                        // | || [B.2] COG_FGE   ||
        }                                                                                                            // | || [B.2] COG_ZE    ||
        if rules.open_require_dual_audience && !profile.has_dual_audience {                                          // | || [B.2] COG_DA0   ||
            gaps.push("dual-audience-opening (Everyday + Systems)".into());                                          // | || [B.2] COG_DA1   ||
        }                                                                                                            // | || [B.2] COG_DAE   ||
        if rules.open_require_intake_posture && profile.declared_posture.is_empty() {                                // | || [B.2] COG_IP0   ||
            gaps.push("intake-posture (@intake_posture t=0 declaration)".into());                                    // | || [B.2] COG_IP1   ||
        }                                                                                                            // | || [B.2] COG_IPE   ||
        let pre_v02_asm = kind == MetadataFileKind::Asm                                                              // | || [B.2] COG_IHA   ||
            && !profile.declared_posture.contains_key("class")                                                       // | || [B.2] COG_IHB   ||
            && !profile.declared_posture.contains_key("schema_tier");                                                // | || [B.2] COG_IHC   ||
        if profile.has_140_vestibule && !gaps.is_empty() && !pre_v02_asm                                             // | || [B.2] COG_IH0   ||
            && !matches!(                                                                                            // | || [B.2] COG_IH1   ||
                kind, MetadataFileKind::Shell | MetadataFileKind::Jsonc                                              // | || [B.2] COG_IH1B  ||
                    | MetadataFileKind::Yaml | MetadataFileKind::Modelfile                                           // | || [B.2] COG_IH1C  ||
            )                                                                                                        // | || [B.2] COG_IH1D  ||
        {                                                                                                            // | || [B.2] COG_IH2   ||
            hard_errors.push((None, DIAG_OPEN_INCOMPLETE_HULL, format!(                                              // | || [B.2] COG_IH3   ||
                "Incomplete {}-col Opening Vestibule missing: {}",                                                   // | || [B.2] COG_IH4   ||
                profile.detected_vault_cols, gaps.join(", ")),                                                       // | || [B.2] COG_IH4B  ||
                "Populate missing Block 2 Opening chambers, Z-relief, and @intake_posture"));                        // | || [B.2] COG_IH5   ||
        }                                                                                                            // | || [B.2] COG_IHE   ||
        if rules.open_require_index_o0 && !profile.has_opening_index {                                               // | || [B.2] COG_O00   ||
            gaps.push("index:O.0 (upgrade Block 2 to include O.0 Opening Index)".into());                            // | || [B.2] COG_O01   ||
        }                                                                                                            // | || [B.2] COG_O0E   ||
        if rules.open_require_room_doc && profile.has_140_vestibule                                                  // | || [B.2] COG_RD0   ||
            && matches!(kind, MetadataFileKind::Toml | MetadataFileKind::Cmake                                       // | || [B.2] COG_RD1   ||
                | MetadataFileKind::Makefile | MetadataFileKind::C | MetadataFileKind::Rust                          // | || [B.2] COG_RD2   ||
                | MetadataFileKind::Go | MetadataFileKind::Shell                                                     // | || [B.2] COG_RD2B  ||
                | MetadataFileKind::Asm | MetadataFileKind::Ld | MetadataFileKind::Systemd)                          // | || [B.2] COG_RD2C  ||
            && (!profile.has_room_connected_doc || profile.has_detached_doc_subbox)                                  // | || [B.2] COG_RD3   ||
        {                                                                                                            // | || [B.2] COG_RD4   ||
            gaps.push(concat!("room-doc (weld DOC: WHAT/WHY/HOW inside Z=0 chambers; ",                              // | || [B.2] COG_RD5A  ||
                "avoid detached Z=-1 [ DOC: ] sub-boxes)").into());                                                  // | || [B.2] COG_RD5B  ||
        }                                                                                                            // | || [B.2] COG_RDE   ||
        let open_cols = open_ceiling_for_kind(kind, rules);                                                          // | || [B.2] COG_OC    ||
        let matched_ob = profile.is_open_border_doc && profile.detected_vault_cols == open_cols;                     // | || [B.2] COG_MOB   ||
        if profile.has_140_vestibule && !matched_ob && profile.detected_vault_cols != 0                              // | || [B.2] COG_TR0   ||
            && profile.detected_vault_cols != rules.vault_cols && hard_errors.is_empty()                             // | || [B.2] COG_TR1   ||
        {                                                                                                            // | || [B.2] COG_TR2   ||
            gaps.push(format!(concat!("vestibule-{} (transitional {}-col hull; ",                                    // | || [B.2] COG_TR3A  ||
                "upgrade to Option A {}+1 LF = {} B)"),                                                              // | || [B.2] COG_TR3B  ||
                rules.vault_cols, profile.detected_vault_cols,                                                       // | || [B.2] COG_TR3C  ||
                rules.vault_cols, rules.vault_cols + 1));                                                            // | || [B.2] COG_TR3D  ||
        }                                                                                                            // | || [B.2] COG_TRE   ||
        if matches!(kind, MetadataFileKind::Toml | MetadataFileKind::Slate | MetadataFileKind::Frame                 // | || [B.2] COG_V20   ||
            | MetadataFileKind::Tablet | MetadataFileKind::Cmake | MetadataFileKind::Makefile                        // | || [B.2] COG_V21   ||
            | MetadataFileKind::C | MetadataFileKind::Rust                                                           // | || [B.2] COG_V22   ||
            | MetadataFileKind::Go | MetadataFileKind::Shell                                                         // | || [B.2] COG_V22B  ||
            | MetadataFileKind::Asm | MetadataFileKind::Ld | MetadataFileKind::Systemd)                              // | || [B.2] COG_V22C  ||
            && profile.has_140_vestibule && hard_errors.is_empty()                                                   // | || [B.2] COG_V23   ||
        {                                                                                                            // | || [B.2] COG_V24   ||
            collect_v02_opening_gaps(kind, profile, gaps);                                                           // | || [B.2] COG_V25   ||
        }                                                                                                            // | || [B.2] COG_V2E   ||
    } else if rules.open_require_intake_posture && profile.declared_posture.is_empty() {                             // | || [B.2] COG_NV0   ||
        gaps.push("intake-posture (@intake_posture t=0 declaration)".into());                                        // | || [B.2] COG_NV1   ||
    }                                                                                                                // | || [B.2] COG_NVE   ||
}                                                                                                                    // | || [B.2] FN_COGE   ||
/**
 * Appends `v0.2.0` dotted subclass, `schema_tier`, and tri-audience upgrade notices on framed
 * Block 2 Opening vestibules.
 *
 * # Arguments
 * - `kind`: Classified [`MetadataFileKind`] checking Tablet and Makefile dotted class upgrades.
 * - `profile`: Extracted Block 2 [`IntakeBehavioralProfile`].
 * - `gaps`: Mutable vector receiving `legacy:v0.2-*` or `minimal:schema-tier-minimum` entries.
 *
 * # Returns
 * `()` after recording any remaining `v0.2.0` maturity debt gaps.
 *
 * # Panics & Invariants
 * Pure in-memory inspection; never emits hard errors or panics.
 *
 * # Diagnostic & DAR Codes
 * Routes legacy files cleanly to `-1:OUTDATED` (`0` errors) and explicit minimum files to
 * `0:MINIMAL` (`0` errors) without tripping `[E-OPEN-0204 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.2] DOC_V02   ||
fn collect_v02_opening_gaps(                                                                                         // | || [B.2] FN_V02    ||
    kind: MetadataFileKind, profile: &IntakeBehavioralProfile, gaps: &mut Vec<String>,                               // | || [B.2] V02_A1    ||
) {                                                                                                                  // | || [B.2] V02_SIG   ||
    match profile.declared_class() {                                                                                 // | || [B.2] V02_MT    ||
        Some(cls) if kind == MetadataFileKind::Tablet && !cls.starts_with("tablet_opening.") => {                    // | || [B.2] V02_TB    ||
            gaps.push(format!(concat!(                                                                               // | || [B.2] V02_TB1   ||
                "legacy:v0.2-tablet-class ",                                                                         // | || [B.2] V02_TB1B  ||
                "(upgrade class={} to tablet_opening.<subclass>)"), cls));                                           // | || [B.2] V02_TB1C  ||
        }                                                                                                            // | || [B.2] V02_TBE   ||
        Some(cls) if kind == MetadataFileKind::Makefile                                                              // | || [B.2] V02_MK    ||
            && !cls.starts_with("makefile_opening.") =>                                                              // | || [B.2] V02_MK0   ||
        {                                                                                                            // | || [B.2] V02_MKB   ||
            gaps.push(format!(concat!(                                                                               // | || [B.2] V02_MK1   ||
                "legacy:v0.2-makefile-class ",                                                                       // | || [B.2] V02_MK1B  ||
                "(upgrade class={} to makefile_opening.<hub|fwd>)"), cls));                                          // | || [B.2] V02_MK1C  ||
        }                                                                                                            // | || [B.2] V02_MKE   ||
        Some(cls) if !cls.contains('.') => {                                                                         // | || [B.2] V02_SC    ||
            gaps.push(format!(concat!(                                                                               // | || [B.2] V02_SC1   ||
                "legacy:v0.2-subclass ",                                                                             // | || [B.2] V02_SC1B  ||
                "(upgrade bare class={} to dotted <root>.<subclass>)"), cls));                                       // | || [B.2] V02_SC1C  ||
        }                                                                                                            // | || [B.2] V02_SCE   ||
        None => gaps.push(concat!(                                                                                   // | || [B.2] V02_NN    ||
            "legacy:v0.2-subclass ",                                                                                 // | || [B.2] V02_NN1   ||
            "(declare dotted class=<root>.<subclass> in @intake_posture)",                                           // | || [B.2] V02_NN2   ||
        ).into()),                                                                                                   // | || [B.2] V02_NN3   ||
        Some(_) => {}                                                                                                // | || [B.2] V02_OK    ||
    }                                                                                                                // | || [B.2] V02_MTE   ||
    let tier = profile.declared_posture.get("schema_tier").map(|v| v.to_ascii_lowercase());                          // | || [B.2] V02_TI    ||
    match tier.as_deref() {                                                                                          // | || [B.2] V02_TMT   ||
        None => gaps.push(concat!(                                                                                   // | || [B.2] V02_TN0   ||
            "legacy:v0.2-schema-tier ",                                                                              // | || [B.2] V02_TN0B  ||
            "(declare schema_tier=minimum|standard|extended in @intake_posture)",                                    // | || [B.2] V02_TN1   ||
        ).into()),                                                                                                   // | || [B.2] V02_TN2   ||
        Some("minimum") => gaps.push(                                                                                // | || [B.2] V02_TM    ||
            "minimal:schema-tier-minimum (explicit v0.2.0 minimum schema tier)".into()),                             // | || [B.2] V02_TM2   ||
        Some(_) => {}                                                                                                // | || [B.2] V02_TOK   ||
    }                                                                                                                // | || [B.2] V02_TMTE  ||
    let aud = profile.declared_posture.get("audience").map(|v| v.to_ascii_lowercase());                              // | || [B.2] V02_AU    ||
    if tier.as_deref() != Some("minimum")                                                                            // | || [B.2] V02_AU0   ||
        && (aud.as_deref() != Some("tri") || !profile.has_tri_audience)                                              // | || [B.2] V02_AU0B  ||
    {                                                                                                                // | || [B.2] V02_AU0C  ||
        gaps.push(concat!(                                                                                           // | || [B.2] V02_AU1   ||
            "legacy:v0.2-tri-audience ",                                                                             // | || [B.2] V02_AU1B  ||
            "(upgrade O.5 & @intake_posture to audience=tri)",                                                       // | || [B.2] V02_AU1C  ||
        ).into());                                                                                                   // | || [B.2] V02_AU1D  ||
    }                                                                                                                // | || [B.2] V02_AUE   ||
}                                                                                                                    // | || [B.2] FN_V02E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Localized DAR Ticket Finalizer & Status Evaluator | Z=0 FINALIZER ]---------------------------+ || [B.3] FINALIZE  ||
// || | DOC: WHAT - Maps Block 2 hard faults onto `[B2:O.n]` `DarRepairTicket`s & projects `OpeningVerifyStatus`.       | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Every Block 2 error emits both Tryte5 DAR code + localized `[B2:O.n]` room + plain recovery hint.   | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `DarRepairTicket::for_framework_room` + `report.push_dar_issue` & grades `OpeningTier`.       | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `finalize_opening_assessment` & `eval_opening_verify_status` ([MIN/REQ]) ]------------------------- | || [B.3.1] FIN     ||
// || | - - [ Group B.3.1.a: DAR Room Mapping, Finalizer & T4 Verifier Status ] - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Returns the canonical open-border ceiling column width for an open-border [`MetadataFileKind`].
 *
 * # Arguments
 * - `kind`: Classified [`MetadataFileKind`] (`Md`, `Jsonc`, or `Adoc`).
 * - `rules`: Active [`RuleSet`] supplying Markdown and AsciiDoc ceiling widths.
 *
 * # Returns
 * Canonical open-border width (`rules.md_ceiling_cols`, `100`, or `rules.adoc_ceiling_cols`).
 *
 * # Panics & Invariants
 * Pure lookup over `kind` and `rules`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Used to distinguish compliant `100`-col open-border spans from transitional hulls under
 * `[E-OPEN-0202 | Tryte5 249/0xF9 TrapBounds]`.
 */                                                                                                                  // | || [B.3] DOC_OCF   ||
fn open_ceiling_for_kind(kind: MetadataFileKind, rules: &RuleSet) -> usize {                                         // | || [B.3] FN_OCF    ||
    match kind {                                                                                                     // | || [B.3] OCF_MT    ||
        MetadataFileKind::Md => rules.md_ceiling_cols,                                                               // | || [B.3] OCF_MD    ||
        MetadataFileKind::Jsonc => JSON_OPEN_CEILING_COLS,                                                           // | || [B.3] OCF_JC    ||
        MetadataFileKind::Yaml => rules.yaml_max_line_cols,                                                          // | || [B.3] OCF_YM    ||
        MetadataFileKind::Modelfile => rules.modelfile_max_line_cols,                                                // | || [B.3] OCF_MF    ||
        _ => rules.adoc_ceiling_cols,                                                                                // | || [B.3] OCF_DF    ||
    }                                                                                                                // | || [B.3] OCF_MTE   ||
}                                                                                                                    // | || [B.3] FN_OCFE   ||
/**
 * Maps a Block 2 [`OmniDiagCode`] onto its localized `(room_id, z_depth, DarRepairTier)`.
 *
 * # Arguments
 * - `code`: Structured `DIAG_OPEN_*` diagnostic code being localized into Block 2 rooms.
 *
 * # Returns
 * Tuple `(room_id, z_depth, DarRepairTier)` targeting `O.0`, `O.1`, or `O.6`.
 *
 * # Panics & Invariants
 * Pure read-only routing table; never panics or allocates.
 *
 * # Diagnostic & DAR Codes
 * Routes `[E-OPEN-0202 | Tryte5 249/0xF9 TrapBounds]` to `Tier1Mechanical` (`O.0`) and
 * semantic codes (`0201`, `0203`, `0204`, `0205`) to `Tier2Semantic`.
 */                                                                                                                  // | || [B.3] DOC_DRO   ||
fn dar_room_and_tier_for_open(code: OmniDiagCode) -> (&'static str, i8, DarRepairTier) {                             // | || [B.3] FN_DRO    ||
    if code == DIAG_OPEN_GEOMETRY_DRIFT { return ("O.0", 1, DarRepairTier::Tier1Mechanical); }                       // | || [B.3] DRO_GE    ||
    if code == DIAG_OPEN_BANNER_MISSING { return ("O.0", 1, DarRepairTier::Tier2Semantic); }                         // | || [B.3] DRO_BN    ||
    if code == DIAG_OPEN_INCOMPLETE_HULL { return ("O.1", 0, DarRepairTier::Tier2Semantic); }                        // | || [B.3] DRO_IH    ||
    if code == DIAG_OPEN_POSTURE_DRIFT { return ("O.6", -1, DarRepairTier::Tier2Semantic); }                         // | || [B.3] DRO_PS    ||
    ("O.6", -1, DarRepairTier::Tier2Semantic)                                                                      // ==| || [B.3] DRO_DF    ||
}                                                                                                                    // | || [B.3] FN_DROE   ||
/**
 * Emits all hard Block 2 DAR tickets onto `report`, grades [`OpeningTier`], and builds
 * [`OpeningAssessment`].
 *
 * # Arguments
 * - `path`: Target file path attributed on each emitted DAR ticket.
 * - `kind`: Classified [`MetadataFileKind`] supplying open-border ceiling lookup.
 * - `rules`: Active [`RuleSet`] governing skeleton admission and vault column widths.
 * - `profile`: Owned [`IntakeBehavioralProfile`] attached to the returned assessment.
 * - `hard_errors`: Accumulated `(line_no, OmniDiagCode, message, action)` fault tuples.
 * - `gaps`: Accumulated non-fatal upgrade debt gaps.
 * - `report`: Mutable [`CheckReport`] receiving DAR tickets and Opening tier tallies.
 *
 * # Returns
 * Completed [`OpeningAssessment`] with finalized [`OpeningTier`].
 *
 * # Panics & Invariants
 * Always calls `report.record_opening_tier(tier)` exactly once per audited file; never panics.
 *
 * # Diagnostic & DAR Codes
 * Non-empty `hard_errors` emits `[B2:O.n]` `DIAG_OPEN_0201..0205` tickets via
 * `CheckReport::push_dar_issue` and grades `OpeningTier::Misaligned`.
 */                                                                                                                  // | || [B.3] DOC_FIN   ||
fn finalize_opening_assessment(                                                                                      // | || [B.3] FN_FIN    ||
    path: &Path, kind: MetadataFileKind, rules: &RuleSet, profile: IntakeBehavioralProfile,                          // | || [B.3] FIN_A1    ||
    hard_errors: Vec<(Option<usize>, OmniDiagCode, String, &'static str)>, gaps: Vec<String>,                        // | || [B.3] FIN_A2    ||
    report: &mut CheckReport,                                                                                        // | || [B.3] FIN_A3    ||
) -> OpeningAssessment {                                                                                             // | || [B.3] FIN_SIG   ||
    let open_cols = open_ceiling_for_kind(kind, rules);                                                              // | || [B.3] FIN_OC    ||
    let matched_ob = profile.is_open_border_doc && profile.detected_vault_cols == open_cols;                         // | || [B.3] FIN_MOB   ||
    let is_trans_140 = profile.has_140_vestibule && !matched_ob                                                      // | || [B.3] FIN_T0    ||
        && profile.detected_vault_cols != 0 && profile.detected_vault_cols != rules.vault_cols;                      // | || [B.3] FIN_T1    ||
    let is_legacy = !profile.has_skeleton_marker && !profile.is_structured_json                                      // | || [B.3] FIN_LG0   ||
        && (profile.orphan_preamble_lines > 0 || profile.has_legacy_subassembly);                                    // | || [B.3] FIN_LG1   ||
    let has_non_min = gaps.iter().any(|g| !g.starts_with("minimal:"));                                               // | || [B.3] FIN_NM    ||
    let has_framed_debt = profile.has_140_vestibule && has_non_min;                                                  // | || [B.3] FIN_FD    ||
    let tier = if !hard_errors.is_empty() {                                                                          // | || [B.3] FIN_H0    ||
        for (line_no, code, msg, action) in hard_errors {                                                            // | || [B.3] FIN_H1    ||
            let (room, z, rtier) = dar_room_and_tier_for_open(code);                                                 // | || [B.3] FIN_H1A   ||
            let ticket = DarRepairTicket::for_framework_room(                                                        // | || [B.3] FIN_H1B   ||
                code, 2, room, line_no, Some(z), rtier, action);                                                     // | || [B.3] FIN_H1C   ||
            report.push_dar_issue(path, line_no, Severity::Error, ticket, msg);                                      // | || [B.3] FIN_H2    ||
        }                                                                                                            // | || [B.3] FIN_H3    ||
        OpeningTier::Misaligned                                                                                      // | || [B.3] FIN_H4    ||
    } else if gaps.is_empty() {                                                                                      // | || [B.3] FIN_S     ||
        OpeningTier::Standard                                                                                        // | || [B.3] FIN_SR    ||
    } else if profile.is_structured_json {                                                                           // | || [B.3] FIN_JS    ||
        OpeningTier::Minimal                                                                                         // | || [B.3] FIN_JSR   ||
    } else if !rules.open_allow_minimal_skeleton || is_trans_140 || is_legacy || has_framed_debt {                   // | || [B.3] FIN_O0    ||
        OpeningTier::AlignedOutdated                                                                                 // | || [B.3] FIN_OR    ||
    } else {                                                                                                         // | || [B.3] FIN_M     ||
        OpeningTier::Minimal                                                                                         // | || [B.3] FIN_MR    ||
    };                                                                                                               // | || [B.3] FIN_TE    ||
    report.record_opening_tier(tier);                                                                                // | || [B.3] FIN_REC   ||
    OpeningAssessment { tier, profile, gaps }                                                                      // ==| || [B.3] FIN_RET   ||
}                                                                                                                    // | || [B.3] FN_FINE   ||
/**
 * Projects an [`OpeningAssessment`] into its quad-state [`OpeningVerifyStatus`].
 *
 * # Arguments
 * - `assessment`: Completed Block 2 [`OpeningAssessment`] to classify.
 *
 * # Returns
 * [`OpeningVerifyStatus::Proceed`] for `Standard`, [`OpeningVerifyStatus::Await`] for
 * `Minimal` or `AlignedOutdated`, and [`OpeningVerifyStatus::Rollback`] for `Misaligned`.
 *
 * # Panics & Invariants
 * Pure exhaustive match over `assessment.tier`; never panics or allocates.
 *
 * # Diagnostic & DAR Codes
 * - `OpeningTier::Standard` -> `+1:PROCEED` (`Tryte5 246/0xF6 Proceed`)
 * - `OpeningTier::Minimal` / `AlignedOutdated` -> `0:AWAIT` (`Tryte5 245/0xF5 Await`)
 * - `OpeningTier::Misaligned` -> `Rollback` (`[E-OPEN-0201..0205]`)
 */                                                                                                                  // | || [B.3] DOC_EVV   ||
#[must_use]                                                                                                          // | || [B.3] MU_EVV    ||
pub fn eval_opening_verify_status(assessment: &OpeningAssessment) -> OpeningVerifyStatus {                           // | || [B.3] FN_EVV    ||
    match assessment.tier {                                                                                          // | || [B.3] EVV_MT    ||
        OpeningTier::Standard => OpeningVerifyStatus::Proceed,                                                     // ==| || [B.3] EVV_P     ||
        OpeningTier::Minimal | OpeningTier::AlignedOutdated => OpeningVerifyStatus::Await,                           // | || [B.3] EVV_A     ||
        OpeningTier::Misaligned => OpeningVerifyStatus::Rollback,                                                    // | || [B.3] EVV_R     ||
    }                                                                                                                // | || [B.3] EVV_MTE   ||
}                                                                                                                    // | || [B.3] FN_EVVE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Grades Block 2 startup setup fairly and explains exact room fixes when anything drifts.: || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Emits localized `[B2:O.n]` `DarRepairTicket`s (`DIAG_OPEN_0201..0205`) across    : || [B.4] INTERMED  ||
// ||   :   all 16 file kinds while preserving 100% of existing class, subclass & posture honesty assertions.           : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-6B (`0x04`) verifier leaf strictly downward over `opening::{types, : || [B.4] ENGINE    ||
// ||   :   scan}`, `metadata`, `rules`, `core`, `common`, and `error` (`no_leak=true`) with zero external crates.      : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true | zero_unsafe=true : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Opening Verify 4x4      | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Opening Verifier DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]----------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.lib : Rung-6B (`0x04`) Block 2 verifier calipers, self-audit, tests & 16B Proof Sheet.     | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 5 compile-time calipers locking `types` + `scan` seals, Rev 5 & 12B/16B.     | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `opening_verify_self_audit` proving 4-tier grading + localized DAR tickets.  | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `opening_verify_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP`.        | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section inline `#[cfg(test)]` suite verifying `DIAG_OPEN_0201..0205`.      | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `opening_verify_proof_sheet` (16B POD, 1x eval, baton `0x04`).    | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`AUDIT --> CLOSING`).                  | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (Minimal/Outdated) | -1:ROLLBACK (E-OPEN-0201..0205) | NULL:HALT (0206).     | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (5 Compile-Time Verifier Calipers) | Z=0 CALIBERS ]-------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks `OPENING_TYPES_SEALED`, `OPENING_SCAN_SEALED`, Rev 5, baton `0x04` & 12B/16B PODs.            | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero-cost compile-time calipers prevent Block 2 verifier baton or ABI drift before runtime.         | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Five `const _: () = assert!(...)` assertions paired with `const fn opening_verify_static_proof()`.  | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Interlock, Baton & POD Assertions ([MIN/REQ]) ]--------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Five Zero-Cost Compile-Time Rung-6B Verifier Calipers ] - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(OPENING_TYPES_SEALED == 1 && opening_types_static_proof());                                  // ==| || [A.1] LOW_1     ||
const _: () = assert!(OPENING_SCAN_SEALED == 1 && opening_scan_static_proof());                                    // ==| || [A.1] LOW_2     ||
const _: () = assert!(OPENING_VERIFY_REV == 5 && OPENING_VERIFY_BATON_BIT == 0x04);                                // ==| || [A.1] REV_PIN   ||
const _: () = assert!(core::mem::size_of::<OpeningVerifyFlightCard>() == 12);                                      // ==| || [A.1] FC_PIN    ||
const _: () = assert!(core::mem::size_of::<OpeningVerifyProofSheet>() == 16);                                      // ==| || [A.1] PS_PIN    ||
/**
 * Returns `true` when all static Rung-6B `opening::verify` invariants hold at compile time.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `true` when `OPENING_TYPES_SEALED == 1`, `OPENING_SCAN_SEALED == 1`, lower static proofs,
 * `Rev 5`, baton `0x04`, and exact 12B/16B `#[repr(C)]` POD sizes all hold.
 *
 * # Panics & Invariants
 * Pure `const fn` zero-heap static caliper paired with Block 4 compile-time asserts; never
 * panics.
 *
 * # Diagnostic & DAR Codes
 * Returning `false` drives [`opening_verify_proof_sheet`] into
 * `[E-OPEN-0206 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn opening_verify_static_proof() -> bool {                                                                 // | || [A.1] FN_SP     ||
    OPENING_TYPES_SEALED == 1 && OPENING_SCAN_SEALED == 1                                                            // | || [A.1] SP_1      ||
        && opening_types_static_proof() && opening_scan_static_proof()                                               // | || [A.1] SP_2      ||
        && OPENING_VERIFY_REV == 5 && OPENING_VERIFY_BATON_BIT == 0x04                                               // | || [A.1] SP_3      ||
        && core::mem::size_of::<OpeningVerifyFlightCard>() == 12                                                     // | || [A.1] SP_4      ||
        && core::mem::size_of::<OpeningVerifyProofSheet>() == 16                                                   // ==| || [A.1] SP_RET    ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Quad-State & DAR Ticket Self-Audit) | Z=0 AUDIT ]-------------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Verifies Minimal (`0:MINIMAL`), Legacy (`-1:OUTDATED`), C honesty & localized DAR ticket emission.  | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves Block 2 verifier grades all tiers accurately and attaches `[B2:O.n]` `DarRepairTicket`s.     | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure in-memory `audit_opening_with_rules` probes returning `Err("[E-OPEN-0206]")` on any drift.     | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Quad-State & Localized DAR Self-Audit (`opening_verify_self_audit`) ([MIN/REQ]) ]------------------ | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: `opening_verify_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Executes a non-destructive self-audit verifying Block 2 quad-state grading, posture honesty,
 * and localized `[B2:O.n]` [`DarRepairTicket`] attachment.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `Ok(())` when minimal skeleton (`0:MINIMAL`), legacy file (`-1:OUTDATED`), dishonest posture
 * (`Misaligned` + `DIAG_OPEN_POSTURE_DRIFT` ticket), and honest C header all verify cleanly.
 *
 * # Errors
 * Returns `Err("[E-OPEN-0206] ...")` if any Block 2 verifier invariant drifts.
 *
 * # Panics & Invariants
 * Pure in-memory probe with zero filesystem I/O; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Exercises `[E-OPEN-0203 | Tryte5 251/0xFB TrapParityCrc]` (`DIAG_OPEN_POSTURE_DRIFT`).
 * - Escalates self-audit failure to `[E-OPEN-0206 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn opening_verify_self_audit() -> Result<(), &'static str> {                                                     // | || [A.2] FN_SA     ||
    let rules = RuleSet::builtin_rev5();                                                                             // | || [A.2] SA_RL     ||
    let skel = "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n";                                       // | || [A.2] SA_SK     ||
    let mut r_sk = CheckReport::default();                                                                           // | || [A.2] SA_RSK    ||
    let a_sk = audit_opening_with_rules(                                                                             // | || [A.2] SA_ASK    ||
        Path::new("sk.toml"), skel, MetadataFileKind::Toml, &rules, &mut r_sk,                                       // | || [A.2] SA_ASK1   ||
    );                                                                                                               // | || [A.2] SA_ASK2   ||
    if a_sk.tier != OpeningTier::Minimal || r_sk.error_count() != 0 {                                                // | || [A.2] SA_C1     ||
        return Err(concat!(                                                                                          // | || [A.2] SA_E1     ||
            "[E-OPEN-0206] opening self-audit failed: ",                                                             // | || [A.2] SA_E1B    ||
            "clean skeleton did not yield 0:MINIMAL"                                                                 // | || [A.2] SA_E1C    ||
        ));                                                                                                          // | || [A.2] SA_E1D    ||
    }                                                                                                                // | || [A.2] SA_C1E    ||
    let leg = concat!(                                                                                               // | || [A.2] SA_LG     ||
        "# BLOCK 1:\n# BLOCK 2:\n# Sub-Assembly 2.1: Legacy\n",                                                      // | || [A.2] SA_LG1    ||
        "# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",                                                                      // | || [A.2] SA_LG2    ||
    );                                                                                                               // | || [A.2] SA_LG3    ||
    let mut r_lg = CheckReport::default();                                                                           // | || [A.2] SA_RLG    ||
    let a_lg = audit_opening_with_rules(                                                                             // | || [A.2] SA_ALG    ||
        Path::new("lg.toml"), leg, MetadataFileKind::Toml, &rules, &mut r_lg,                                        // | || [A.2] SA_ALG1   ||
    );                                                                                                               // | || [A.2] SA_ALG2   ||
    if a_lg.tier != OpeningTier::AlignedOutdated || r_lg.error_count() != 0 {                                        // | || [A.2] SA_C2     ||
        return Err(concat!(                                                                                          // | || [A.2] SA_E2     ||
            "[E-OPEN-0206] opening self-audit failed: ",                                                             // | || [A.2] SA_E2B    ||
            "clean legacy did not yield -1:OUTDATED"                                                                 // | || [A.2] SA_E2C    ||
        ));                                                                                                          // | || [A.2] SA_E2D    ||
    }                                                                                                                // | || [A.2] SA_C2E    ||
    let bad = concat!(                                                                                               // | || [A.2] SA_BD0    ||
        "# BLOCK 1:\n# BLOCK 2:\n# @intake_posture zero_deps=true\n",                                                // | || [A.2] SA_BD1    ||
        "[dependencies]\nserde = \"1.0\"\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",                                     // | || [A.2] SA_BD2    ||
    );                                                                                                               // | || [A.2] SA_BDE    ||
    let mut r_bd = CheckReport::default();                                                                           // | || [A.2] SA_RBD    ||
    let a_bd = audit_opening_with_rules(                                                                             // | || [A.2] SA_ABD    ||
        Path::new("bd.toml"), bad, MetadataFileKind::Toml, &rules, &mut r_bd,                                        // | || [A.2] SA_ABD1   ||
    );                                                                                                               // | || [A.2] SA_ABD2   ||
    if a_bd.tier != OpeningTier::Misaligned || !r_bd.has_diag_code(DIAG_OPEN_POSTURE_DRIFT)                          // | || [A.2] SA_C3     ||
        || r_bd.first_dar_ticket(DIAG_OPEN_POSTURE_DRIFT).is_none()                                                  // | || [A.2] SA_C3B    ||
    {                                                                                                                // | || [A.2] SA_C3C    ||
        return Err(concat!(                                                                                          // | || [A.2] SA_E3     ||
            "[E-OPEN-0206] opening self-audit failed: ",                                                             // | || [A.2] SA_E3B    ||
            "posture drift missed localized DAR ticket"                                                              // | || [A.2] SA_E3C    ||
        ));                                                                                                          // | || [A.2] SA_E3D    ||
    }                                                                                                                // | || [A.2] SA_C3E    ||
    let c_ok = concat!(                                                                                              // | || [A.2] SA_CO0    ||
        "/* BLOCK 1: */\n/* BLOCK 2: */\n#include <stddef.h>\n",                                                     // | || [A.2] SA_CO1    ||
        "#ifdef __cplusplus\nextern \"C\" {\n#endif\n",                                                              // | || [A.2] SA_CO1B   ||
        "// @intake_posture freestanding=true|zero_deps=true|",                                                      // | || [A.2] SA_CO2    ||
        "zero_heap=true|extern_c=true\n/* BLOCK 3: */\n",                                                            // | || [A.2] SA_CO2B   ||
    );                                                                                                               // | || [A.2] SA_COE    ||
    let mut r_co = CheckReport::default();                                                                           // | || [A.2] SA_RCO    ||
    let a_co = audit_opening_with_rules(                                                                             // | || [A.2] SA_ACO    ||
        Path::new("ok.h"), c_ok, MetadataFileKind::C, &rules, &mut r_co,                                             // | || [A.2] SA_ACO1   ||
    );                                                                                                               // | || [A.2] SA_ACO2   ||
    if !a_co.profile.contradictions.is_empty() || r_co.error_count() != 0 {                                          // | || [A.2] SA_C4     ||
        return Err("[E-OPEN-0206] opening self-audit failed: honest C posture flagged false error");                 // | || [A.2] SA_E4     ||
    }                                                                                                                // | || [A.2] SA_C4E    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Signal Triad Gate & DAR Map | AUDIT --> CLOSING ]-----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `opening_verify_triad_gate` over `Option<&OpeningAssessment>` & publishes `DAR_MAP`.           | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) when verifier self-audit breaks before Block 5 commits Block 2 assessments.   | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `opening_verify_self_audit` + `eval_opening_verify_status` cleanly.                        | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `opening_verify_triad_gate` & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the live Signal Triad gate over `Option<&OpeningAssessment>` cleanly.
 *
 * # Arguments
 * - `assessment`: Optional [`OpeningAssessment`] evaluated after self-audit clears.
 *
 * # Returns
 * [`OpeningVerifyStatus`] (`Proceed`, `Await`, `Rollback`, or `Halt`).
 *
 * # Panics & Invariants
 * Fails closed to `Halt` when [`opening_verify_self_audit`] fails; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Self-audit failure -> `OpeningVerifyStatus::Halt` (`[E-OPEN-0206 | Tryte5 243/0xF3 Halt]`).
 * - Misaligned assessment -> `Rollback` (`[E-OPEN-0201..0205]` via
 *   [`eval_opening_verify_status`]).
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn opening_verify_triad_gate(assessment: Option<&OpeningAssessment>) -> OpeningVerifyStatus {                    // | || [A.3] FN_TG     ||
    if opening_verify_self_audit().is_err() { return OpeningVerifyStatus::Halt; }                                    // | || [A.3] TG_HL     ||
    match assessment {                                                                                               // | || [A.3] TG_RET0   ||
        Some(a) => eval_opening_verify_status(a),                                                                    // | || [A.3] TG_RET1   ||
        None => OpeningVerifyStatus::Proceed,                                                                        // | || [A.3] TG_RET2   ||
    }                                                                                                              // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Opening Verifier Signal Semantics                   | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_pins@R20 | A.2=verify_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5                | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Ontological Unit Suite | Z=0 UNIT_TESTS ]----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline `#[cfg(test)]` tests verifying coded `DIAG_OPEN_0201..0205`, Shell, JSON & JSONC.     | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms localized `[B2:O.n]` DAR emission and 4-grain class rules alongside 16B Proof Sheet.       | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test symbols leak outside Block 4.                     | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline Opening Verifier Unit Tests ([STD]) ]------------------------------------------ | || [A.4.1] UNIT    ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW_IT  ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUP   ||
    /**
     * Section 1 (`Always Pass`) inline test confirming clean minimal JSON yields `0:MINIMAL`.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `audit_opening_with_rules` classifies `{"block_2_opening": {}}` as `Minimal`
     * with `0` errors.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if minimal JSON Block 2 grading regresses.
     *
     * # Diagnostic & DAR Codes
     * Confirms `0:MINIMAL` emits zero `[E-OPEN-0201..0205]` hard diagnostics.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_opening_verify_sec1_always_pass_minimal_json_and_generic() {                                             // | || [A.4] T1_FN     ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T1_RL     ||
        let mut r1 = CheckReport::default();                                                                         // | || [A.4] T1_R1     ||
        let a1 = audit_opening_with_rules(Path::new("a.json"), "{\n  \"block_2_opening\": {}\n}\n",                  // | || [A.4] T1_A10    ||
            MetadataFileKind::Json, &rules, &mut r1);                                                                // | || [A.4] T1_A11    ||
        assert_eq!(a1.tier, OpeningTier::Minimal);                                                                   // | || [A.4] T1_CK1    ||
        assert_eq!(r1.error_count(), 0);                                                                             // | || [A.4] T1_CK2    ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test verifying missing Block 2 banner emits coded DAR.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when a bannerless Shell script records `DIAG_OPEN_BANNER_MISSING` and its ticket.
     *
     * # Panics & Invariants
     * Panics via `assert!` if missing-banner diagnostic or `[B2:O.n]` ticket attachment drops.
     *
     * # Diagnostic & DAR Codes
     * Verifies `[E-OPEN-0201 | Tryte5 244/0xF4 Rollback]` (`DIAG_OPEN_BANNER_MISSING`) emission.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_opening_verify_sec2_never_fail_coded_class_and_banner_tickets() {                                        // | || [A.4] T2_FN     ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T2_RL     ||
        let mut r1 = CheckReport::default();                                                                         // | || [A.4] T2_R1     ||
        let _ = audit_opening_with_rules(                                                                            // | || [A.4] T2_A10    ||
            Path::new("x.sh"), "#!/bin/sh\n", MetadataFileKind::Shell, &rules,                                       // | || [A.4] T2_A10B   ||
            &mut r1);                                                                                                // | || [A.4] T2_A11    ||
        assert!(r1.has_diag_code(DIAG_OPEN_BANNER_MISSING));                                                         // | || [A.4] T2_CK1    ||
        assert!(r1.first_dar_ticket(DIAG_OPEN_BANNER_MISSING).is_some());                                            // | || [A.4] T2_CK2    ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test ensuring bogus Shell subclass emits `DIAG_OPEN_0204`.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `class=shell_opening.bogus` records `DIAG_OPEN_CLASS_CONFLICT` with DAR ticket.
     *
     * # Panics & Invariants
     * Panics via `assert!` if Shell dotted-subclass validation fails to reject `.bogus`.
     *
     * # Diagnostic & DAR Codes
     * Verifies `[E-OPEN-0204 | Tryte5 244/0xF4 Rollback]` (`DIAG_OPEN_CLASS_CONFLICT`) emission.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_opening_verify_sec3_invariants_rejects_bad_shell_subclass() {                                            // | || [A.4] T3_FN     ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T3_RL     ||
        let bad = "#!/usr/bin/env bash\n# BLOCK 2:\n# @intake_posture class=shell_opening.bogus\n";                  // | || [A.4] T3_BD     ||
        let mut rep = CheckReport::default();                                                                        // | || [A.4] T3_RP     ||
        let _ = audit_opening_with_rules(                                                                            // | || [A.4] T3_AUD    ||
            Path::new("x.sh"), bad, MetadataFileKind::Shell, &rules, &mut rep,                                       // | || [A.4] T3_AUD1   ||
        );                                                                                                           // | || [A.4] T3_AUD2   ||
        assert!(rep.has_diag_code(DIAG_OPEN_CLASS_CONFLICT));                                                        // | || [A.4] T3_CK1    ||
        assert!(rep.first_dar_ticket(DIAG_OPEN_CLASS_CONFLICT).is_some());                                           // | || [A.4] T3_CK2    ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying Proof Sheet synthesis and `0x04` commit.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `opening_verify_proof_sheet` sets `0x000F`, readiness holds, and commit clears.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` if Proof Sheet baton or Commit Law regresses.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x04` release without `[E-OPEN-0206 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_opening_verify_sec4_emergence_proof_sheet_and_commit() {                                                 // | || [A.4] T4_FN     ||
        let ps = opening_verify_proof_sheet(None);                                                                   // | || [A.4] T4_PS     ||
        let card = opening_verify_flight_card(None);                                                                 // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_opening_verify_ready());                                                                          // | || [A.4] T4_RD     ||
        assert_eq!(commit_opening_verify_baton(&card), Ok(OPENING_VERIFY_BATON_BIT));                                // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `OpeningVerifyProofSheet` evaluating Sec 1..Sec 4 once (`1x`) & releasing `0x04`.   | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `opening/mod.rs` verify `verify.rs` in O(1) without cascading re-evaluations.                  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `opening_verify_flight_card` and `is_opening_verify_ready`.                  | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `opening_verify_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `opening::verify` criteria once (`1x`) and synthesizes a 16B
 * [`OpeningVerifyProofSheet`].
 *
 * # Arguments
 * - `assessment`: Optional [`OpeningAssessment`] graded for Section 3 live soundness (`None`
 *   runs in standby `+1`).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`OpeningVerifyProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x04` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 206` (`[E-OPEN-0206 | Tryte5 243/0xF3 Halt]`) on halt or
 *   `203` (`[E-OPEN-0203 | Tryte5 251/0xFB TrapParityCrc]`) on rollback.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn opening_verify_proof_sheet(                                                                                   // | || [A.5] FN_PS     ||
    assessment: Option<&OpeningAssessment>,                                                                          // | || [A.5] FN_PS1    ||
) -> OpeningVerifyProofSheet {                                                                                       // | || [A.5] FN_PS2    ||
    let s1: i8 = if opening_verify_static_proof() { 1 } else { -2 };                                                 // | || [A.5] PS_S1     ||
    let s2: i8 = if opening_verify_self_audit().is_ok() { 1 } else { -2 };                                           // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 {                                                                                        // | || [A.5] PS_S3     ||
        assessment.map_or(1, |a| eval_opening_verify_status(a) as i8)                                                // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3C    ||
    let s4: i8 = if s1 == 1 && s2 == 1 && OPENING_VERIFY_SEALED == 1 { s3 } else { -2 };                             // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let validity: i8 = if s1 == 1 && s2 == 1 { 1 } else { -2 };                                                      // | || [A.5] PS_VAL    ||
    let soundness: i8 = if t4 >= 1 { 1 } else if t4 == 0 { 0 } else { -1 };                                          // | || [A.5] PS_SND    ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if s1 >= 0 { mask |= 0x0001; }                                                                                   // | || [A.5] PS_M1     ||
    if s2 >= 0 { mask |= 0x0002; }                                                                                   // | || [A.5] PS_M2     ||
    if s3 >= 0 { mask |= 0x0004; }                                                                                   // | || [A.5] PS_M3     ||
    if s4 >= 0 { mask |= 0x0008; }                                                                                   // | || [A.5] PS_M4     ||
    let esc: u16 = if t4 == -2 { 206 } else if t4 == -1 { 203 } else { 0 };                                          // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_E0     ||
        (OPENING_VERIFY_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                         // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_E2     ||
    OpeningVerifyProofSheet {                                                                                        // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RETE   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms Block 2 checks emit clear grades and exact room repair hints cleanly.         : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks 5 compile-time calipers, quad-state self-audit & 16B Proof Sheet.          : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-6B (`0x04`) `rust_audit.lib` bench releasing `0x04` baton strictly : || [A.6] ENGINE    ||
// ||   :   when all localized `DIAG_OPEN_0201..0205` & 4-grain verification proofs clear (`no_leak=true`).             : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.lib | domain=toolchain | verify=true | validate=true                         : || [A.6] CONTR_1   ||
// ||   : @audit_contract+ four_sections=true | proof_sheet=true | dar_table=true | no_leak=true | audience=tri         : || [A.6] CONTR_2   ||
// ||   : @audit_contract+ schema_tier=standard | subsections=5 | groups=5                                              : || [A.6] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | PLAY->PROJECT->RECORD->COMMIT->WITNESS) | Z=0 T4 PORT ]--------+ || [REQ] C.0 INDEX ||
// || | - [C.1] [PLAY]    Readiness & Card : `opening_verify_flight_card` & `is_opening_verify_ready`.                  | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] Double-Rail/T5   : `project_opening_verify_rail` & `project_opening_verify_tryte5`.           | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  Earned Baton     : `OPENING_VERIFY_SEALED = 1` & Proof Card reconciliation (`0x04`).          | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  Commit Gate      : `can_commit_opening_verify` & `commit_opening_verify_baton`.               | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] 4 States & 3rd   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live Readiness & 12B Flight Card Synthesizer | Z=0 PLAY ]--------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12B `OpeningVerifyFlightCard` via 1x `opening_verify_proof_sheet` & readiness gate.     | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero double-eval: Flight Card reads `ProofSheet` once (`1x`) and reports gap/honesty telemetry.     | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only constructors returning exact 12B POD and boolean readiness predicate.                    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `opening_verify_flight_card` & `is_opening_verify_ready` ([MIN/REQ]) ]----------------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: 1x Flight Card & Readiness Predicate ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes the 12-byte [`OpeningVerifyFlightCard`] by evaluating
 * [`opening_verify_proof_sheet`] once (`1x`).
 *
 * # Arguments
 * - `assessment`: Optional [`OpeningAssessment`] summarized into error, gap, and honesty flags.
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`OpeningVerifyFlightCard`] packing `error_count`, `gap_count`,
 * `posture_honest`, and both CPI-/SI rails.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation saturating gap count at `u32::MAX`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Propagates `validity` and `t4_verdict` across `[E-OPEN-0203 | Tryte5 251/0xFB TrapParityCrc]`
 * and `[E-OPEN-0206 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn opening_verify_flight_card(                                                                                   // | || [C.1] FN_FC     ||
    assessment: Option<&OpeningAssessment>,                                                                          // | || [C.1] FN_FC1    ||
) -> OpeningVerifyFlightCard {                                                                                       // | || [C.1] FN_FC2    ||
    let ps = opening_verify_proof_sheet(assessment);                                                                 // | || [C.1] FC_PS     ||
    let errs = assessment.map_or(0, |a| u32::from(a.tier == OpeningTier::Misaligned));                               // | || [C.1] FC_ER     ||
    let gaps = assessment.map_or(0, |a| u32::try_from(a.gaps.len()).unwrap_or(u32::MAX));                            // | || [C.1] FC_GP     ||
    let hon = assessment.map_or(1, |a| u8::from(a.profile.contradictions.is_empty()));                               // | || [C.1] FC_HN     ||
    OpeningVerifyFlightCard {                                                                                        // | || [C.1] FC_0      ||
        error_count: errs, gap_count: gaps, macro_cpi: if ps.validity > 0 { 1 } else { -2 },                         // | || [C.1] FC_1      ||
        micro_si: ps.t4_verdict, posture_honest: hon, reserved: 0,                                                   // | || [C.1] FC_2      ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `opening::verify` earns its `0x04` leaf baton cleanly.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `true` when standby [`opening_verify_proof_sheet`] yields a non-zero `earned_baton`, else
 * `false`.
 *
 * # Panics & Invariants
 * Non-destructive leaf readiness gate consumed by `opening::mod`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Returns `false` whenever `[E-OPEN-0203 | Tryte5 251/0xFB TrapParityCrc]` or
 * `[E-OPEN-0206 | Tryte5 243/0xF3 Halt]` suppresses baton release.
 */                                                                                                                  // | || [C.1] DOC_RD    ||
#[must_use]                                                                                                          // | || [C.1] MU_RD     ||
pub fn is_opening_verify_ready() -> bool {                                                                           // | || [C.1] FN_RD     ||
    opening_verify_proof_sheet(None).earned_baton != 0                                                             // ==| || [C.1] RD_RET    ||
}                                                                                                                    // | || [C.1] FN_RDE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail Label & Tryte5 Sentinel Projectors | Z=0 PROJECT ]-------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `OpeningVerifyFlightCard` onto CPI-/SI Double-Rail labels & Tryte5 sentinel bytes.         | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps verifier telemetry uniform with Track 0 Tryte5 (`243..246`) and CPI-SI Double-Rail labels.    | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` matchers reverse-walking `Closing <-- Audit` over `(macro_cpi, micro_si)`.          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail & Tryte5 Projection Functions ([STD]) ]------------------------------------------------ | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: `project_opening_verify_rail` & `project_opening_verify_tryte5` ] - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects [`OpeningVerifyFlightCard`] onto its CPI-/SI Double-Rail status label.
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`OpeningVerifyFlightCard`] synthesized in Block 5.
 *
 * # Returns
 * Static rail label `"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"THROW:ROLLBACK"`, or
 * `"TRIPWIRE:HALT"`.
 *
 * # Panics & Invariants
 * Pure `const fn` zero-heap matcher over `(card.macro_cpi, card.micro_si)`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `"THROW:ROLLBACK"` aligns with `[E-OPEN-0203 | Tryte5 251/0xFB TrapParityCrc]`.
 * - `"TRIPWIRE:HALT"` aligns with `[E-OPEN-0206 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.2] DOC_RL    ||
#[must_use]                                                                                                          // | || [C.2] MU_RL     ||
pub const fn project_opening_verify_rail(card: &OpeningVerifyFlightCard) -> &'static str {                           // | || [C.2] FN_RL     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] RL_MT     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] RL_1      ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] RL_2      ||
        (_, -1) => "THROW:ROLLBACK",                                                                                 // | || [C.2] RL_3      ||
        _ => "TRIPWIRE:HALT",                                                                                        // | || [C.2] RL_4      ||
    }                                                                                                                // | || [C.2] RL_MTE    ||
}                                                                                                                    // | || [C.2] FN_RLE    ||
/**
 * Projects [`OpeningVerifyFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`OpeningVerifyFlightCard`] synthesized in Block 5.
 *
 * # Returns
 * `246` (`Proceed`), `245` (`Await`), `244` (`Rollback`), or `243` (`Halt`).
 *
 * # Panics & Invariants
 * Pure `const fn` total mapping over `card.micro_si`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps verifier telemetry onto Track 0 Tryte5 trunks (`243..=246`) for `[E-OPEN-0201..0206]`.
 */                                                                                                                  // | || [C.2] DOC_T5    ||
#[must_use]                                                                                                          // | || [C.2] MU_T5     ||
pub const fn project_opening_verify_tryte5(card: &OpeningVerifyFlightCard) -> u8 {                                   // | || [C.2] FN_T5     ||
    match card.micro_si { 1 => 246, 0 => 245, -1 => 244, _ => 243 }                                                // ==| || [C.2] T5_RET    ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Earned Leaf Baton Seal (`0x04`) | Z=0 RECORD ]------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes compile-time sealed baton `OPENING_VERIFY_SEALED = 1` consumed by `opening/mod.rs`.       | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Enables O(1) earned-baton rollup `0x01 | 0x02 | 0x04 == 0x07` inside `opening/mod.rs`.              | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Single `pub const u32` locked by Block 4 `A.5` and verified by `opening/mod.rs` `A.1`.              | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Compile-Time Earned Baton Lock ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] BATON   ||
// || | - - [ Group C.3.1.a: `OPENING_VERIFY_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/**
 * Compile-time earned baton seal confirming Rung-6B `opening::verify` (`0x04`) stands sealed.
 *
 * # Value & Invariants
 * Fixed at `1`; locked by Block 4 `opening_verify_proof_sheet` and checked statically by
 * `opening::mod`.
 *
 * # Diagnostic & DAR Codes
 * Drift from `1` trips `[E-OPEN-0206 | Tryte5 243/0xF3 Halt]` fail-closed.
 */                                                                                                                  // | || [C.3] DOC_SL    ||
pub const OPENING_VERIFY_SEALED: u32 = 1;                                                                          // ==| || [PIN] SEALED=1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate | Z=0 COMMIT ]---------------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Releases `OPENING_VERIFY_BATON_BIT` (`0x04`) strictly when `card` clears Commit Law invariants.     | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses to release a baton when hard verification errors or self-audit halt states are present.     | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_opening_verify` pure predicate gating `commit_opening_verify_baton`.                    | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Release ([MIN/REQ]) ]------------------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: `can_commit_opening_verify` & `commit_opening_verify_baton` ] - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release baton `0x04`.
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`OpeningVerifyFlightCard`] under commit review.
 *
 * # Returns
 * `true` when `error_count == 0`, `macro_cpi > 0`, `micro_si >= 0`, and `reserved == 0`,
 * otherwise `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` zero-heap gate enforcing fail-closed Commit Law; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal causes [`commit_opening_verify_baton`] to return
 * `[E-OPEN-0206 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_opening_verify(card: &OpeningVerifyFlightCard) -> bool {                                     // | || [C.4] FN_CAN    ||
    card.error_count == 0 && card.macro_cpi > 0 && card.micro_si >= 0 && card.reserved == 0                        // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_opening_verify`] before releasing `OPENING_VERIFY_BATON_BIT`
 * (`0x04`).
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`OpeningVerifyFlightCard`] validated against Commit Law.
 *
 * # Returns
 * `Ok(OPENING_VERIFY_BATON_BIT)` (`0x04`) when Commit Law clears cleanly.
 *
 * # Errors
 * Returns `Err("[E-OPEN-0206] ...")` when [`can_commit_opening_verify`] returns `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate with zero heap allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal maps deterministically to `[E-OPEN-0206 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_opening_verify_baton(                                                                            // | || [C.4] FN_CMT    ||
    card: &OpeningVerifyFlightCard,                                                                                  // | || [C.4] FN_CMT1   ||
) -> Result<u32, &'static str> {                                                                                     // | || [C.4] FN_CMT2   ||
    if can_commit_opening_verify(card) { Ok(OPENING_VERIFY_BATON_BIT) }                                              // | || [C.4] CMT_OK    ||
    else { Err("[E-OPEN-0206] opening::verify commit law refused baton release") }                                 // ==| || [C.4] CMT_ERR   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes Block 2 checking with honest grades and clear localized repair pointers.        : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Emits coded `[B2:O.n]` `DIAG_OPEN_0201..0205` DAR tickets across all 16 kinds.   : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-6B (`0x04`) leaf closing with 12B/16B PODs & ALGO-02 V2 witness.   : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=operational | t4_state=+1:PROCEED | t4_positions=4       : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ double_rail=true | proof_bound=true | commit_mode=pass_on | witness_states=4 | no_leak=true: || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ audience=tri | schema_tier=standard | third_key=true | subsections=4 | groups=4            : || [C.5] CONTR_3   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Block 2 `+1:STANDARD` & honest `@intake_posture` clear cleanly (`0x04`).   : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Clean `0:MINIMAL` or `-1:OUTDATED` Block 2 resting with zero hard errors.  : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Missing banner, hull drift, class clash, or lie emits `DIAG_OPEN_*`.       : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Lower-leaf interlock or verifier self-audit failure stops closed (`0206`). : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Proverbs 20:6 (open:WEB) [C69.197[+0-++]]                                                : || [C.5] 3RD_KEY   ||
// ||   :   "Many men claim to be men of unfailing love, but who can find a faithful man?"                              : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
