// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Rung 6E Closing Verifier & DAR          | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/framework/closing/verify.rs                                     | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.framework.closing.verify                            | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.framework                                                    | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 6E - Block 5 Closing Policy Verifier, Witness Guard & Coded DAR Reporter            | || [M.2] LAYER     ||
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
// || | @role          Verify Block 5 Closing Order, 4-State Witnesses & Emit Coded DIAG_CLOS_* Tryte5 DAR Diagnostics  | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-6E Verifier Leaf)                            | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(L) Block 5 verification with deterministic coded CheckReport output                            | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0:MINIMAL | IDEAL=+1:STANDARD | MAX=Full Track 0..7 Audit                   | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: closing/mod.rs | below: closing/{types,scan}, metadata, error, core, rules | out: CLI    | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Emits coded `DIAG_CLOS_0501..0505` preserving all existing diagnostic substrings cleanly.     | || [M.6] INVAR 2   ||
// || |                3. Grades `0:MINIMAL` vs `+1:STANDARD` accurately across Shell, Json, Jsonc & Generic files.     | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Ezra 3:7                                                                                       : || [Z:-1] KJV (0)  ||
// ||   :   "They gave money also unto the masons, and to the carpenters... to bring cedar trees from Lebanon to the    : || [Z:-1] KJV_TXT  ||
// ||   :    sea of Joppa..."                                                                                           : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Acts 7:33                                                                                      : || [Z:-1] WEB (+1) ||
// ||   :   "The Lord said to him, 'Take your sandals off of your feet, for the place where you stand is holy ground.'" : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C49.197[+0-++]] (Ezra 3:7) | [C111.176[+-00+]] (Acts 7:33) dual-witness coordinates           : || [Z:-1] ANCHOR   ||
// ||   : @principle     Grounded closing verification honors every completed file before releasing its Rung-6 baton    : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:47ef1c250c3e52496cc9d32f:eb5e9357cb2a5e38a950d5db432f758235260a17f0aa250d      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Confirms each file closes honestly with verified witnesses, safe-stop states, and a  : || [M.8] HUMAN     ||
// ||   :     clear closing contract across code, scripts, JSON, JSONC, and docs.                                       : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `audit_closing_with_rules`, `audit_closing_file_with_rules`, and    : || [M.8] INTERMED  ||
// ||   :     `audit_closing_files` emitting structured `DIAG_CLOS_*` DAR repair tickets across all 17 file kinds.      : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Rung-6E (`0x04`) verifier leaf closing the 5-Block audit pipeline     : || [M.8] ENGINE    ||
// ||   :     with 12B FlightCard & 16B `ClosingVerifyProofSheet` PODs chained downward over `closing::{types,scan}`.   : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Block 5 verifier contract, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.  : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Closing Verifier Imports & PODs   | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Rustdoc | O.2 Imports | O.3 Pins | O.4 Verify PODs | O.5 Model | O.6 Gate       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Block 5 Verifier Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Rung-6E (`0x04`) Block 5 policy verifier & localized DAR ticket emitter.          | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc      : Closed `/*! ... */` docs mapping `DIAG_CLOS_0501..0506` & DAR rooms. | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Imports    : Strictly below (`error`, `core`, `rules`, `metadata`, `types`, `sc`).| || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable Pins      : Rev 5, baton `0x04` and Rung-6E verifier leaf identifier.            | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Verifier PODs       : `ClosingVerifyStatus`, 12B Card & 16B `ClosingVerifyProofSheet`.     | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module-Level Multi-Line Rustdoc Header | Z=0 THRESHOLD ]-----------------------------------------------+ || [O.1] DOC_STD   ||
// || | DOC: WHAT - Documents Rung-6E (`0x04`) Block 5 Closing verifier, Commit Law guard & localized DAR tickets.      | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Upgrades bare string errors to structured `[B5:C.n]` DAR tickets across all 16 file kinds cleanly.  | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A multi-line `/*! ... */` window (`<= 96` interior cols, zero rail pollution).        | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_HDR ||
// || | - - [ Group O.1.1.a: Tri-Audience Closing Verifier Overview & Localized DAR Codes ] - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Rung-6E (`0x04`) Block 5 Closing policy verifier, Commit Law guard & localized DAR emitter.
 *
 * # Diagnostic & DAR Emission (`CheckReport::push_dar_issue`)
 * - `[E-CLOS-0501 | Tryte5 244/0xF4 Rollback]` (`[B5:C.0]`): Missing Block 5 banner or JSON key.
 * - `[E-CLOS-0502 | Tryte5 249/0xF9 TrapBounds]` (`[B5:C.0]`): Closing port/open-border drift.
 * - `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]` (`[B5:C.5]`): `@closing_contract` drift.
 * - `[E-CLOS-0504 | Tryte5 244/0xF4 Rollback]` (`[B5:C.4]`): Block 1..4 leakage or Commit Law.
 * - `[E-CLOS-0505 | Tryte5 244/0xF4 Rollback]` (`[B5:C.5]`): Unknown/conflicting Closing class.
 * - `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]` (`[B5:C.0]`): Self-audit or commit law tripwire.
 *
 * # For Everyday Builders & Non-Programmers
 * Grades every file's Block 5 shipping dock honestly (`+1:STANDARD`, `0:MINIMAL`, `-1:OUTDATED`,
 * or `NULL:ERROR`) with exact room coordinates and plain-English recovery hints.
 *
 * # For Systems Programmers & Crate Architects
 * Downward-DAG leaf strictly over `closing::{types,scan}`, `metadata`, `rules`, `core`, and
 * `error` releasing leaf baton `0x04` into `closing/mod.rs`.
 */                                                                                                                  // | || [O.1] DOC_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward-DAG Import Firewall | Z=0 FIREWALL ]----------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits std `Path` plus downward `core`, `error`, `rules`, `metadata` & `closing::{types,scan}`.     | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Locks acyclic Rung-6E verification (`types 0x01 -> scan 0x02 -> verify 0x04`) with zero crates.     | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports; zero glob imports and zero upward dependencies.                             | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Sealed Downward Imports ([MIN/REQ]) ]-------------------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Core, Error, Rules, Metadata & Closing-Leaf Seams ] - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PTH   ||
use crate::auditors::framework::metadata::{JSON_OPEN_CEILING_COLS, MetadataFileKind};                                // | || [O.2] USE_MT    ||
use crate::core::{AuditScope, CheckReport, ClosingTier, Severity};                                                   // | || [O.2] USE_CR    ||
use crate::error::{DarRepairTicket, DarRepairTier, OmniDiagCode};                                                    // | || [O.2] USE_ERR   ||
use crate::rules::RuleSet;                                                                                           // | || [O.2] USE_RUL   ||
use super::scan::{CLOSING_SCAN_SEALED, closing_scan_static_proof, extract_closing_profile_inner};                    // | || [O.2] USE_SCN   ||
use super::types::{                                                                                                  // | || [O.2] USE_TY0   ||
    CLOSING_TYPES_SEALED, ClosingAssessment, ClosingContractProfile, DIAG_CLOS_BANNER_MISSING,                       // | || [O.2] USE_TY1   ||
    DIAG_CLOS_CLASS_CONFLICT, DIAG_CLOS_CONTRACT_DRIFT, DIAG_CLOS_GEOMETRY_DRIFT,                                    // | || [O.2] USE_TY2   ||
    DIAG_CLOS_LEAK_OR_COMMIT, closing_types_static_proof,                                                            // | || [O.2] USE_TY3   ||
};                                                                                                                 // ==| || [O.2] USE_TYE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Verifier Revision & Baton Pins | Z=0 PINS ]--------------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x04` and Rung-6E verifier leaf module identifier.                         | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors intra-capsule `0x01 | 0x02 | 0x04 == 0x07` rollup inside `closing/mod.rs`.                  | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified statically by Block 4 `A.1` const calipers.                                                | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Verifier Module Identity, Revision & Baton Constants ([MIN/REQ]) ]--------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: `CLOSING_VERIFY_MODULE_ID`, `CLOSING_VERIFY_REV` & `CLOSING_VERIFY_BATON_BIT` ] - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Canonical dot-separated leaf identifier matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Fixed ASCII path `"omnicode.track7.validator.omnicheck.auditors.framework.closing.verify"`,
 * verified non-empty at compile time in `closing_verify_static_proof`.
 *
 * # Diagnostic & DAR Codes
 * Aliased by Block 5 `C.3` `CLOSING_VERIFY_CLOSING_ID`; empty ID trips `[E-CLOS-0506]`.
 */                                                                                                                  // | || [O.3] DOC_ID    ||
pub const CLOSING_VERIFY_MODULE_ID: &str =                                                                           // | || [O.3] ID_0      ||
    "omnicode.track7.validator.omnicheck.auditors.framework.closing.verify";                                       // ==| || [PIN] MOD_ID    ||
/**
 * Interface revision pin for `closing::verify` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed scalar `5`, locked statically in Block 4 `A.1` calipers alongside
 * `CLOSING_VERIFY_BATON_BIT`.
 *
 * # Diagnostic & DAR Codes
 * Revision drift fails `closing_verify_static_proof` under `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const CLOSING_VERIFY_REV: u32 = 5;                                                                             // ==| || [PIN] REV=5     ||
/**
 * Intra-capsule leaf baton bit owned by `closing::verify` (`0x04`).
 *
 * # Value & Invariants
 * Disjoint bit `0x04` inside Block 5 `CLOSING_FULL_MASK` (`0x01 | 0x02 | 0x04 == 0x07`),
 * packed into high 16 bits of [`ClosingVerifyProofSheet::earned_baton`].
 *
 * # Diagnostic & DAR Codes
 * Released strictly by `commit_closing_verify_baton`; refused under `[E-CLOS-0503]` /
 * `[E-CLOS-0504]` / `[E-CLOS-0506]`.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const CLOSING_VERIFY_BATON_BIT: u32 = 0x04;                                                                    // ==| || [PIN] BIT=0x04  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Verifier Quad-State Status & 12B/16B Proof PODs | Z=0 ONTOLOGY ]---------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `ClosingVerifyStatus`, 12B `ClosingVerifyFlightCard` & 16B `ClosingVerifyProofSheet`.       | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Gives `closing/mod.rs` and `framework/mod.rs` zero-heap Block 5 verification telemetry.             | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Fixed `#[repr(C)]` PODs pinned strictly to `12` and `16` bytes in Block 4 `A.1`.                    | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Verifier T4 Status, 12B Flight Card & 16B Proof Sheet ([STD]) ]------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: `ClosingVerifyStatus`, `ClosingVerifyFlightCard` & `ClosingVerifyProofSheet` ] - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 outcome for `closing::verify` Block 5 policy grading (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: `ClosingTier::Standard` verified with zero hard errors.
 * - `Await (0)`: clean `ClosingTier::Minimal` or `ClosingTier::AlignedOutdated` resting cleanly.
 * - `Rollback (-1)`: `ClosingTier::Misaligned` emitting localized `DIAG_CLOS_0501..0505` tickets.
 * - `Halt (-2)`: lower-leaf interlock or verifier self-audit failure.
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` single-byte scalar matching Track 0 T4 ordering (`1, 0, -1, -2`).
 *
 * # Invariants
 * Non-negative values (`>= 0`) satisfy Commit Law; negative values refuse leaf baton `0x04`.
 *
 * # Diagnostic & DAR Codes
 * - `Proceed (+1)` -> `[Tryte5 246/0xF6 Proceed]` (`CLEAR`).
 * - `Await (0)` -> `[Tryte5 245/0xF5 Await]` (`CLEAR`).
 * - `Rollback (-1)` -> `[E-CLOS-0501..0505]` emitted on `CheckReport`.
 * - `Halt (-2)` -> `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum ClosingVerifyStatus {                                                                                       // | || [O.4] ST_DEF    ||
    /**
     * Block 5 graded `+1:STANDARD` cleanly with zero hard errors (`+1:PROCEED`).
     */                                                                                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Clean `0:MINIMAL` or `-1:OUTDATED` Block 5 resting with zero errors (`0:AWAIT`).
     */                                                                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Hard Block 5 errors emitted via localized `DIAG_CLOS_0501..0505` DAR tickets.
     */                                                                                                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Lower-leaf interlock or verifier self-audit failure (`NULL:HALT`).
     */                                                                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding `closing::verify` Flight Card POD emitted in Block 5.
 *
 * # Fields
 * - `error_count`: `1` if `ClosingTier::Misaligned`, else `0`.
 * - `gap_count`: count of itemized upgrade debt gaps (`gaps.len()`).
 * - `macro_cpi`: Macro CPI- ground clarity (`+1` clear, `-2` trip).
 * - `micro_si`: Micro -SI verification verdict (`+1/0/-1/-2`).
 * - `sealed_ok`: `1` when zero Block 1..4 leaks occurred, else `0`.
 * - `reserved`: explicit zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact `12` bytes, alignment `4`, zero hidden padding (pinned in Block 4 `A.1`).
 *
 * # Invariants
 * `can_commit_closing_verify` requires `error_count == 0`, `sealed_ok == 1`, `macro_cpi > 0`,
 * `micro_si >= 0`, and `reserved == 0`.
 *
 * # Diagnostic & DAR Codes
 * Projected via `project_closing_verify_diag_tag` onto `"E-CLOS-0506"`, `"E-CLOS-0504"`,
 * `"E-CLOS-0503"`, or `"CLEAR"`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct ClosingVerifyFlightCard {                                                                                 // | || [O.4] FC_DEF    ||
    /**
     * `1` if `ClosingTier::Misaligned`, else `0`.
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
     * `1` when zero Block 1..4 leaks occurred, else `0`.
     */                                                                                                              // | || [O.4] FC_D5     ||
    pub sealed_ok: u8,                                                                                               // | || [POD] SEAL_OK   ||
    /**
     * Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_D6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding `closing::verify` Proof Sheet POD synthesized in `A.5`.
 *
 * # Fields
 * - `earned_baton`: packs `CLOSING_VERIFY_BATON_BIT` (`0x04`) in high 16 bits when valid, else `0`.
 * - `criteria_mask`: 4-bit pass mask across Sec 1..Sec 4 (`0x000F` full pass).
 * - `escalation_code`: DAR subcode (`0` clear, `503` rollback, `506` halt).
 * - `sec1_verify..sec4_emerge`: per-section T4 verdicts (`+1/0/-1/-2`).
 * - `validity`, `soundness`, `t4_verdict`: monotone meet-semilattice rollups.
 * - `reserved`: explicit zero tail byte (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact `16` bytes, alignment `4`, zero hidden padding (pinned in Block 4 `A.1`).
 *
 * # Invariants
 * Interlocks downward on `CLOSING_TYPES_SEALED == 1` and `CLOSING_SCAN_SEALED == 1`;
 * `earned_baton` is non-zero strictly when `validity > 0` and `t4_verdict >= 0`.
 *
 * # Diagnostic & DAR Codes
 * - `escalation_code == 503`: `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]`.
 * - `escalation_code == 506`: `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct ClosingVerifyProofSheet {                                                                                 // | || [O.4] PS_DEF    ||
    /**
     * Earned baton word (`CLOSING_VERIFY_BATON_BIT = 0x04` in high 16 bits, else `0`).
     */                                                                                                              // | || [O.4] PS_D1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold).
     */                                                                                                              // | || [O.4] PS_D2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * DAR escalation subcode (`0` none, `503` rollback, `506` halt).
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
// ||   : For Everyday Builders: Turns Block 5 checks into clear grades and localized plain-English repair tickets.     : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Enforces Block 5 Commit Law, 4-state witness & 4-grain policy across all 16 file : || [O.5] INTERMED  ||
// ||   :   kinds and emits structured `[B5:C.n]` `DarRepairTicket`s (`DIAG_CLOS_0501..0505`) via `push_dar_issue`.     : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-6E (`0x04`) verifier leaf strictly downward over `types` (`0x01`)  : || [O.5] ENGINE    ||
// ||   :   and `scan` (`0x02`) with exact 12B/16B `#[repr(C)]` proof PODs feeding `closing/mod.rs`.                    : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Closing Policy & Localized DAR Emission   | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] Public APIs | [B.2] Four-Grain Gaps | [B.3] DAR Finalizer | [B.4] WHY/Contract  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Verifier Map (class=rust_body.lib | B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 MAP ]-----+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Public Entrypoints : `audit_closing_with_rules` & `audit_closing_scoped` (`Whole|Block`).    | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Four-Grain Gaps    : Complete Block 5 gap collector across all 16 file kinds & 4 grains.     | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   DAR Finalizer      : Localized `DarRepairTicket::for_framework_room` (`[B5:C.n]`) & eval.    | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Aud WHY & Gate : Strict zero-`#[test]` Body boundary + `@body_contract`.                 | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Public Block 5 Closing Verification Entrypoints | Z=0 API ]-----------------------------------+ || [B.1] API       ||
// || | DOC: WHAT - Exposes `audit_closing_with_rules` and `audit_closing_scoped` grading Block 5 into `ClosingTier`.   | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Preserves 100% of existing caller signatures while emitting localized `[B5:C.n]` DAR tickets.       | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Calls `extract_closing_profile_inner`, grades hard errors/gaps & records `[CLOSING]` on `report`.   | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `audit_closing_with_rules` & `audit_closing_scoped` ([MIN/REQ]) ]---------------------------------- | || [B.1.1] ENTRY   ||
// || | - - [ Group B.1.1.a: Whole-File & Scoped Block 5 Verification ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Audits Block 5 Closing Output Port for one file in whole-file mode, emitting localized
 * [`DarRepairTicket`] errors (`DIAG_CLOS_0501..0505`) on `NULL:ERROR` violations and recording
 * `[CLOSING]` tier counters cleanly on `report`.
 *
 * # Arguments
 * - `path`: Target file path used for kind-aware path rules and diagnostic attribution.
 * - `text`: Full UTF-8 file text to scan and grade.
 * - `kind`: Classified [`MetadataFileKind`] governing four-grain Closing Frame policy.
 * - `rules`: Active [`RuleSet`] toggle and column-ceiling parameters.
 * - `report`: Mutable [`CheckReport`] receiving localized DAR issues and tier counts.
 *
 * # Returns
 * A [`ClosingAssessment`] containing the graded [`ClosingTier`], extracted
 * [`ClosingContractProfile`], and non-blocking upgrade debt `gaps`.
 *
 * # Panics & Invariants
 * Never panics; delegates directly to [`audit_closing_scoped`] under [`AuditScope::WholeFile`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-CLOS-0501 | Tryte5 244/0xF4 Rollback]`: Missing Block 5 Closing banner or JSON key.
 * - `[E-CLOS-0502 | Tryte5 249/0xF9 TrapBounds]`: Closing port, `C.0` order, or JSON drift.
 * - `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]`: `@closing_contract` contradiction.
 * - `[E-CLOS-0504 | Tryte5 244/0xF4 Rollback]`: Block 1..4 leakage or Commit Law breach.
 * - `[E-CLOS-0505 | Tryte5 244/0xF4 Rollback]`: Unknown or conflicting Block 5 class/subclass.
 */                                                                                                                  // | || [B.1] DOC_AUD   ||
pub fn audit_closing_with_rules(                                                                                     // | || [B.1] FN_AUD    ||
    path: &Path, text: &str, kind: MetadataFileKind, rules: &RuleSet, report: &mut CheckReport,                      // | || [B.1] AUD_A1    ||
) -> ClosingAssessment {                                                                                             // | || [B.1] AUD_SIG   ||
    audit_closing_scoped(path, text, kind, rules, AuditScope::WholeFile, report)                                   // ==| || [B.1] AUD_RET   ||
}                                                                                                                    // | || [B.1] FN_AUDE   ||
/**
 * Audits Block 5 Closing Output Port with explicit whole-file vs block-unit [`AuditScope`],
 * emitting localized `[B5:C.n]` [`DarRepairTicket`]s through [`CheckReport::push_dar_issue`].
 *
 * # Arguments
 * - `path`: Target file path used for manifest/path detection and issue attribution.
 * - `text`: Full UTF-8 source or document text to extract and verify.
 * - `kind`: Classified [`MetadataFileKind`] across all 16 file kinds and 4 grains.
 * - `rules`: Active [`RuleSet`] controlling banner, leakage, contract honesty, and gap policy.
 * - `_scope`: Explicit [`AuditScope`] retained for parity across Block `1..5` verifiers.
 * - `report`: Mutable [`CheckReport`] receiving localized DAR tickets and `[CLOSING]` counters.
 *
 * # Returns
 * A [`ClosingAssessment`] carrying the resolved [`ClosingTier`], [`ClosingContractProfile`],
 * and non-blocking upgrade debt `gaps`.
 *
 * # Panics & Invariants
 * Never panics; always records exactly one closing tier tally on `report`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CLOS-0501 | Tryte5 244/0xF4 Rollback]`: Missing Block 5 banner
 *   (`DIAG_CLOS_BANNER_MISSING`).
 * - `[E-CLOS-0502 | Tryte5 249/0xF9 TrapBounds]`: Geometry/JSON drift (`DIAG_CLOS_GEOMETRY_DRIFT`).
 * - `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]`: Contract lie (`DIAG_CLOS_CONTRACT_DRIFT`).
 * - `[E-CLOS-0504 | Tryte5 244/0xF4 Rollback]`: Block 1..4 leak/commit
 *   (`DIAG_CLOS_LEAK_OR_COMMIT`).
 * - `[E-CLOS-0505 | Tryte5 244/0xF4 Rollback]`: Class conflict (`DIAG_CLOS_CLASS_CONFLICT`).
 */                                                                                                                  // | || [B.1] DOC_SCP   ||
pub fn audit_closing_scoped(                                                                                         // | || [B.1] FN_SCP    ||
    path: &Path, text: &str, kind: MetadataFileKind, rules: &RuleSet,                                                // | || [B.1] SCP_A1    ||
    _scope: AuditScope, report: &mut CheckReport,                                                                    // | || [B.1] SCP_A1B   ||
) -> ClosingAssessment {                                                                                             // | || [B.1] SCP_SIG   ||
    let profile = extract_closing_profile_inner(Some(path), text, kind, rules);                                      // | || [B.1] SCP_EX    ||
    let mut hard_errors: Vec<(Option<usize>, OmniDiagCode, String, &'static str)> = Vec::new();                      // | || [B.1] SCP_HE    ||
    let mut gaps: Vec<String> = Vec::new();                                                                          // | || [B.1] SCP_GP    ||
    if rules.require_5block && rules.closing_require_block5 && !profile.has_block5_banner {                          // | || [B.1] SCP_B50   ||
        hard_errors.push((None, DIAG_CLOS_BANNER_MISSING,                                                            // | || [B.1] SCP_B51   ||
            "BLOCK 5 (`CLOSING BLOCK`) missing under strict 5-Block standard".into(),                                // | || [B.1] SCP_B52   ||
            "Add BLOCK 5: CLOSING BLOCK banner or \"block_5_closing\" root key"));                                   // | || [B.1] SCP_B53   ||
    }                                                                                                                // | || [B.1] SCP_B5E   ||
    for &(ln, ref msg) in &profile.frame_geometry_errors {                                                           // | || [B.1] SCP_FG0   ||
        hard_errors.push((Some(ln), DIAG_CLOS_GEOMETRY_DRIFT, msg.clone(),                                           // | || [B.1] SCP_FG1   ||
            "Align Block 5 Closing Frame width, C.0 room order, or comment rules"));                                 // | || [B.1] SCP_FG2   ||
    }                                                                                                                // | || [B.1] SCP_FGE   ||
    let enforce_guard = !matches!(                                                                                   // | || [B.1] SCP_EG    ||
        kind, MetadataFileKind::Adoc | MetadataFileKind::Md | MetadataFileKind::Jsonc                                // | || [B.1] SCP_EG1   ||
            | MetadataFileKind::Yaml | MetadataFileKind::Modelfile                                                   // | || [B.1] SCP_EG1B  ||
    );                                                                                                               // | || [B.1] SCP_EG2   ||
    if rules.closing_forbid_block_leakage && enforce_guard && profile.has_block_leakage {                            // | || [B.1] SCP_LK0   ||
        hard_errors.push((None, DIAG_CLOS_LEAK_OR_COMMIT,                                                            // | || [B.1] SCP_LK1   ||
            "Block leakage in BLOCK 5: Block 1-4 tables or defs found inside CLOSING BLOCK".into(),                  // | || [B.1] SCP_LK2   ||
            "Relocate upstream Block 1..4 tables, tests, or defs out of Block 5"));                                  // | || [B.1] SCP_LK3   ||
    }                                                                                                                // | || [B.1] SCP_LKE   ||
    if rules.closing_require_contract_honesty {                                                                      // | || [B.1] SCP_CH0   ||
        for lie in &profile.contradictions {                                                                         // | || [B.1] SCP_CH1   ||
            let is_cls = lie.contains("class") || lie.contains("subclass");                                          // | || [B.1] SCP_CH2   ||
            let is_cmt = lie.contains("commit_mode") || lie.contains("proof_bound");                                 // | || [B.1] SCP_CH3   ||
            let code = if is_cls { DIAG_CLOS_CLASS_CONFLICT }                                                        // | || [B.1] SCP_CH4   ||
                else if is_cmt { DIAG_CLOS_LEAK_OR_COMMIT }                                                          // | || [B.1] SCP_CH4B  ||
                else { DIAG_CLOS_CONTRACT_DRIFT };                                                                   // | || [B.1] SCP_CH5   ||
            hard_errors.push((None, code, lie.clone(),                                                               // | || [B.1] SCP_CH6   ||
                "Reconcile @closing_contract claims, Commit Law & class with live Block 5 state"));                  // | || [B.1] SCP_CH7   ||
        }                                                                                                            // | || [B.1] SCP_CH8   ||
    }                                                                                                                // | || [B.1] SCP_CHE   ||
    collect_closing_gaps(kind, rules, &profile, hard_errors.is_empty(), &mut gaps);                                  // | || [B.1] SCP_GAP   ||
    finalize_closing_assessment(path, kind, rules, profile, hard_errors, gaps, report)                             // ==| || [B.1] SCP_FIN   ||
}                                                                                                                    // | || [B.1] FN_SCPE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Four-Grain Closing Gap Collector & v0.2.0 Schema Policy | Z=0 POLICY ]----------------------+ || [B.2] POLICY    ||
// || | DOC: WHAT - Evaluates non-blocking upgrade debt gaps cleanly across all 16 file kinds and 4 structural grains.  | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves `-1:OUTDATED` vs `0:MINIMAL` vs `+1:STANDARD` accuracy across legacy and new templates.   | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Evaluates frame, C.0 map, rooms, 4 T4 switches, witnesses, Proof Card, Shell/JSON/JSONC gaps.       | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `collect_closing_gaps` & `collect_v02_closing_gaps` ([MIN/REQ]) ]---------------------------------- | || [B.2.1] POLICY  ||
// || | - - [ Group B.2.1.a: Multi-Grain Closing Gap Collection ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * Resolves the active open-border column ceiling for Block 5 documentation and JSONC formats.
 *
 * # Arguments
 * - `kind`: Classified [`MetadataFileKind`] for the target file.
 * - `rules`: Active [`RuleSet`] holding Markdown and AsciiDoc open-border ceilings.
 *
 * # Returns
 * Open-border ceiling width (`rules.md_ceiling_cols`, `JSON_OPEN_CEILING_COLS`, or
 * `rules.adoc_ceiling_cols`).
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * Non-emitting helper feeding gap classification (`[Tryte5 246/0xF6 Proceed]`).
 */                                                                                                                  // | || [B.2] DOC_COC   ||
fn closing_open_ceiling(kind: MetadataFileKind, rules: &RuleSet) -> usize {                                          // | || [B.2] FN_COC    ||
    match kind {                                                                                                     // | || [B.2] COC_MT    ||
        MetadataFileKind::Md => rules.md_ceiling_cols,                                                               // | || [B.2] COC_MD    ||
        MetadataFileKind::Jsonc => JSON_OPEN_CEILING_COLS,                                                           // | || [B.2] COC_JC    ||
        MetadataFileKind::Yaml => rules.yaml_max_line_cols,                                                          // | || [B.2] COC_YM    ||
        MetadataFileKind::Modelfile => rules.modelfile_max_line_cols,                                                // | || [B.2] COC_MF    ||
        _ => rules.adoc_ceiling_cols,                                                                                // | || [B.2] COC_DF    ||
    }                                                                                                                // | || [B.2] COC_MTE   ||
}                                                                                                                    // | || [B.2] FN_COCE   ||
/**
 * Collects non-blocking Block 5 upgrade debt gaps across all 16 file kinds and 4 grains.
 *
 * # Arguments
 * - `kind`: Classified [`MetadataFileKind`] determining framed vs open-border vs JSON rules.
 * - `rules`: Active [`RuleSet`] governing required Block 5 rooms, switches, and contracts.
 * - `profile`: Extracted [`ClosingContractProfile`] from `closing::scan`.
 * - `no_hard_err`: `true` when zero hard `NULL:ERROR` faults were detected, enabling v0.2.0
 *   living-schema upgrade debt collection.
 * - `gaps`: Mutable vector receiving human-readable gap tags (`legacy:*`, `minimal:*`, etc.).
 *
 * # Returns
 * `()`; appends every detected non-blocking gap directly onto `gaps`.
 *
 * # Panics & Invariants
 * Never panics; distinguishes transitional frames, legacy WEB echo witnesses, missing 4-state
 * witnesses, missing room-welded `DOC:` lines, and v0.2.0 living-schema requirements cleanly.
 *
 * # Diagnostic & DAR Codes
 * Non-blocking debt collector; zero hard errors emitted (routes clean debt to
 * `[Tryte5 245/0xF5 Await]` via `0:MINIMAL` or `-1:OUTDATED`).
 */                                                                                                                  // | || [B.2] DOC_CCG   ||
#[allow(clippy::too_many_lines)]                                                                                     // | || [B.2] CCG_AL    ||
fn collect_closing_gaps(                                                                                             // | || [B.2] FN_CCG    ||
    kind: MetadataFileKind, rules: &RuleSet, profile: &ClosingContractProfile, no_hard_err: bool,                    // | || [B.2] CCG_A1    ||
    gaps: &mut Vec<String>,                                                                                          // | || [B.2] CCG_A2    ||
) {                                                                                                                  // | || [B.2] CCG_SIG   ||
    let open_cols = closing_open_ceiling(kind, rules);                                                               // | || [B.2] CCG_OC    ||
    let matched_ob = profile.is_open_border_doc && profile.detected_vault_cols == open_cols;                         // | || [B.2] CCG_OB    ||
    if kind.supports_vault_140() && rules.closing_require_frame_140 && !profile.has_140_frame {                      // | || [B.2] CCG_F0    ||
        gaps.push(format!(                                                                                           // | || [B.2] CCG_F1    ||
            "frame-{} (missing {}-col Block 5 Closing Frame)",                                                       // | || [B.2] CCG_F1B   ||
            rules.vault_cols, rules.vault_cols));                                                                    // | || [B.2] CCG_F1C   ||
    } else if kind.supports_vault_140() && rules.closing_require_frame_140 && profile.has_140_frame                  // | || [B.2] CCG_F2    ||
        && !matched_ob && profile.detected_vault_cols != 0                                                           // | || [B.2] CCG_F3    ||
        && profile.detected_vault_cols != rules.vault_cols                                                           // | || [B.2] CCG_F3B   ||
    {                                                                                                                // | || [B.2] CCG_F4    ||
        gaps.push(format!(concat!("frame-{} (transitional {}-col hull; upgrade to Option A ",                        // | || [B.2] CCG_F5A   ||
            "{}+1 LF = {} B)"), rules.vault_cols, profile.detected_vault_cols, rules.vault_cols,                     // | || [B.2] CCG_F5B   ||
            rules.vault_cols + 1));                                                                                  // | || [B.2] CCG_F5C   ||
    }                                                                                                                // | || [B.2] CCG_FE    ||
    if rules.closing_require_closing_map && !profile.has_closing_map {                                               // | || [B.2] CCG_CM    ||
        gaps.push("closing-map (missing C.0: Closing Index)".into());                                                // | || [B.2] CCG_CM1   ||
    }                                                                                                                // | || [B.2] CCG_CME   ||
    if rules.closing_require_non_empty && (profile.rooms_found.is_empty() || !profile.has_content) {                 // | || [B.2] CCG_RC    ||
        gaps.push("rooms-content (missing C.1..C.K chambers or Closing body)".into());                               // | || [B.2] CCG_RC1   ||
    }                                                                                                                // | || [B.2] CCG_RCE   ||
    if !profile.is_open_border_doc && !profile.is_structured_json                                                    // | || [B.2] CCG_FG0   ||
        && kind != MetadataFileKind::Generic                                                                         // | || [B.2] CCG_FG0B  ||
        && rules.closing_require_flow_gate && !profile.has_flow_gate                                                 // | || [B.2] CCG_FG1   ||
    { gaps.push("flow-gate (missing AUDIT --> CLOSING & T4 gate)".into()); }                                         // | || [B.2] CCG_FG2   ||
    if rules.closing_require_dual_audience && !profile.has_dual_audience {                                           // | || [B.2] CCG_DA    ||
        gaps.push("dual-audience (missing WHY Everyday + Systems rationale)".into());                                // | || [B.2] CCG_DA1   ||
    }                                                                                                                // | || [B.2] CCG_DAE   ||
    if rules.closing_require_t4_positions && profile.observed_t4_positions.len() < 4 {                               // | || [B.2] CCG_T40   ||
        gaps.push(format!("t4-positions (need all 4 switch states +1/0/-1/NULL, found {})",                          // | || [B.2] CCG_T41   ||
            profile.observed_t4_positions.len()));                                                                   // | || [B.2] CCG_T42   ||
    }                                                                                                                // | || [B.2] CCG_T4E   ||
    if rules.closing_require_contract && profile.declared_contract.is_empty() {                                      // | || [B.2] CCG_CT    ||
        gaps.push("closing-contract (missing @closing_contract declaration)".into());                                // | || [B.2] CCG_CT1   ||
    }                                                                                                                // | || [B.2] CCG_CTE   ||
    if !profile.has_third_key                                                                                        // | || [B.2] CCG_3K0   ||
        && (profile.has_web_echo || profile.declared_contract.contains_key("web_echo"))                              // | || [B.2] CCG_3K0B  ||
    {                                                                                                                // | || [B.2] CCG_3K0C  ||
        gaps.push(concat!("legacy:block5-web-echo (upgrade @scripture_web_echo + web_echo=true to ",                 // | || [B.2] CCG_3K1   ||
            "@scripture_third_key + third_key=true)").into());                                                       // | || [B.2] CCG_3K2   ||
    }                                                                                                                // | || [B.2] CCG_3KE   ||
    if profile.detected_vault_cols == rules.vault_cols && profile.blank_gutter_lines > 0 {                           // | || [B.2] CCG_BG0   ||
        gaps.push(format!("blank-gutter ({} empty Option A right-rail lines inside Block 5)",                        // | || [B.2] CCG_BG1   ||
            profile.blank_gutter_lines));                                                                            // | || [B.2] CCG_BG2   ||
    }                                                                                                                // | || [B.2] CCG_BGE   ||
    if profile.has_detached_doc_box {                                                                                // | || [B.2] CCG_DD    ||
        gaps.push(concat!(                                                                                           // | || [B.2] CCG_DD1   ||
            "detached-doc (upgrade standalone `+ - [ DOC:` box ",                                                    // | || [B.2] CCG_DD1B  ||
            "to room-welded `DOC:` lines)",                                                                          // | || [B.2] CCG_DD1C  ||
        ).into());                                                                                                   // | || [B.2] CCG_DD1D  ||
    }                                                                                                                // | || [B.2] CCG_DDE   ||
    if matches!(kind, MetadataFileKind::Toml | MetadataFileKind::Cmake | MetadataFileKind::Makefile                  // | || [B.2] CCG_CD0   ||
        | MetadataFileKind::C | MetadataFileKind::Rust                                                               // | || [B.2] CCG_CD1   ||
        | MetadataFileKind::Go | MetadataFileKind::Shell                                                             // | || [B.2] CCG_CD1B  ||
        | MetadataFileKind::Asm | MetadataFileKind::Ld | MetadataFileKind::Systemd)                                  // | || [B.2] CCG_CD1C  ||
        && profile.detected_vault_cols == rules.vault_cols                                                           // | || [B.2] CCG_CD2   ||
    {                                                                                                                // | || [B.2] CCG_CD3   ||
        if !profile.declared_contract.contains_key("class") {                                                        // | || [B.2] CCG_CD4   ||
            gaps.push("closing-class (missing class=... in @closing_contract)".into());                              // | || [B.2] CCG_CD5   ||
        }                                                                                                            // | || [B.2] CCG_CD6   ||
        if !profile.has_proof_sheet_binding {                                                                        // | || [B.2] CCG_CD7   ||
            gaps.push(                                                                                               // | || [B.2] CCG_CD8   ||
                "proof-card (missing PROOF_CARD / proof_sheet_ref binding in Block 5)".into());                      // | || [B.2] CCG_CD8B  ||
        }                                                                                                            // | || [B.2] CCG_CD9   ||
        if profile.observed_witness_states.len() < 4 {                                                               // | || [B.2] CCG_CDA   ||
            gaps.push(format!(                                                                                       // | || [B.2] CCG_CDB   ||
                "witness-states (missing 4 witness_proceed..witness_halt statements, found {})",                     // | || [B.2] CCG_CDB2  ||
                profile.observed_witness_states.len()));                                                             // | || [B.2] CCG_CDC   ||
        }                                                                                                            // | || [B.2] CCG_CDD   ||
        if matches!(kind, MetadataFileKind::Cmake | MetadataFileKind::Makefile | MetadataFileKind::C                 // | || [B.2] CCG_CDE   ||
            | MetadataFileKind::Rust | MetadataFileKind::Go | MetadataFileKind::Shell                                // | || [B.2] CCG_CDF   ||
            | MetadataFileKind::Asm | MetadataFileKind::Ld | MetadataFileKind::Systemd)                              // | || [B.2] CCG_CDFB  ||
        {                                                                                                            // | || [B.2] CCG_CDG   ||
            if !profile.has_room_doc {                                                                               // | || [B.2] CCG_CDH   ||
                gaps.push("room-doc (missing room-welded DOC: WHAT/WHY/HOW lines)".into());                          // | || [B.2] CCG_CDI   ||
            }                                                                                                        // | || [B.2] CCG_CDJ   ||
            if profile.subroom_count == 0 {                                                                          // | || [B.2] CCG_CDK   ||
                gaps.push("minimal:closing-subrooms (missing C.x.y sub-room dividers)".into());                      // | || [B.2] CCG_CDL   ||
            }                                                                                                        // | || [B.2] CCG_CDM   ||
        }                                                                                                            // | || [B.2] CCG_CDN   ||
        if kind == MetadataFileKind::C { collect_c_closing_gaps(profile, gaps); }                                    // | || [B.2] CCG_C     ||
    }                                                                                                                // | || [B.2] CCG_CDE2  ||
    if no_hard_err { collect_v02_closing_gaps(kind, profile, gaps); }                                                // | || [B.2] CCG_V02   ||
}                                                                                                                    // | || [B.2] FN_CCGE   ||
/**
 * Collects C/C++ header-specific Block 5 upgrade gaps (`double_rail=true` and `flight_card=true`)
 * for non-pure-types C/C++ closing classes.
 *
 * # Arguments
 * - `profile`: Extracted [`ClosingContractProfile`] for a C/C++ file.
 * - `gaps`: Mutable vector receiving `minimal:double-rail` and `minimal:flight-card` hints.
 *
 * # Returns
 * `()`; returns early without pushing gaps when `archetype` is `pure_types` or `documentation`.
 *
 * # Panics & Invariants
 * Never panics; covers both legacy bare C closing classes and v0.2.0 dotted `c_closing.*` /
 * `cpp_closing.*` header classes.
 *
 * # Diagnostic & DAR Codes
 * Non-blocking `minimal:*` debt helper (`[Tryte5 245/0xF5 Await]` until `+1:STANDARD`).
 */                                                                                                                  // | || [B.2] DOC_CCC   ||
fn collect_c_closing_gaps(profile: &ClosingContractProfile, gaps: &mut Vec<String>) {                                // | || [B.2] FN_CCC    ||
    let is_pt = matches!(profile.declared_contract.get("archetype").map(String::as_str),                             // | || [B.2] CCC_0     ||
        Some("pure_types" | "documentation"));                                                                       // | || [B.2] CCC_1     ||
    if is_pt { return; }                                                                                             // | || [B.2] CCC_2     ||
    let cls = profile.declared_contract.get("class").map(String::as_str).unwrap_or("");                              // | || [B.2] CCC_3     ||
    if profile.declared_contract.get("double_rail").map(String::as_str) != Some("true") {                            // | || [B.2] CCC_4     ||
        gaps.push(concat!("minimal:double-rail (declare double_rail=true Macro CPI- <-> Micro -SI ",                 // | || [B.2] CCC_5     ||
            "for +1:STANDARD)").into());                                                                             // | || [B.2] CCC_6     ||
    }                                                                                                                // | || [B.2] CCC_7     ||
    let is_hdr_cls = matches!(cls,                                                                                   // | || [B.2] CCC_8     ||
        "c_header" | "c_sub_orchestrator" | "cpp_header" | "cpp_sub_orchestrator"                                    // | || [B.2] CCC_8B    ||
        | "c_closing.base" | "c_closing.header" | "c_closing.sub_orchestrator"                                       // | || [B.2] CCC_9     ||
        | "c_closing.orchestrator"                                                                                   // | || [B.2] CCC_9B    ||
        | "c_closing.reader" | "c_closing.abi" | "cpp_closing.base" | "cpp_closing.header"                           // | || [B.2] CCC_A     ||
        | "cpp_closing.sub_orchestrator" | "cpp_closing.orchestrator"                                                // | || [B.2] CCC_B     ||
        | "cpp_closing.reader" | "cpp_closing.abi");                                                                 // | || [B.2] CCC_B2    ||
    if is_hdr_cls                                                                                                    // | || [B.2] CCC_C     ||
        && profile.declared_contract.get("flight_card").map(String::as_str) != Some("true")                          // | || [B.2] CCC_C2    ||
    {                                                                                                                // | || [B.2] CCC_C3    ||
        gaps.push(concat!("minimal:flight-card (declare flight_card=true + stack POD Flight Card ",                  // | || [B.2] CCC_D     ||
            "in C.1 for +1:STANDARD)").into());                                                                      // | || [B.2] CCC_E     ||
    }                                                                                                                // | || [B.2] CCC_F     ||
}                                                                                                                    // | || [B.2] FN_CCCE   ||
/**
 * Collects v0.2.0 living-schema Block 5 upgrade debt (`dotted class`, `schema_tier`,
 * `audience=tri`, and `.tablet` Proof Card / 4-state witness parity) on clean framed files.
 *
 * # Arguments
 * - `kind`: Classified [`MetadataFileKind`] selecting v0.2.0-tracked formats.
 * - `profile`: Extracted [`ClosingContractProfile`] with zero hard errors.
 * - `gaps`: Mutable vector receiving `legacy:v0.2-*` or `minimal:schema-tier-minimum` entries.
 *
 * # Returns
 * `()`; skips untracked or unframed files cleanly.
 *
 * # Panics & Invariants
 * Never panics; respects explicit `schema_tier=minimum` without forcing `tri` audience debt.
 *
 * # Diagnostic & DAR Codes
 * Non-blocking living-schema debt helper routing legacy files to `-1:OUTDATED` and explicit
 * minimum files to `0:MINIMAL` (`[Tryte5 245/0xF5 Await]`).
 */                                                                                                                  // | || [B.2] DOC_V02   ||
fn collect_v02_closing_gaps(                                                                                         // | || [B.2] FN_V02    ||
    kind: MetadataFileKind, profile: &ClosingContractProfile, gaps: &mut Vec<String>,                                // | || [B.2] FN_V02B   ||
) {                                                                                                                  // | || [B.2] FN_V02C   ||
    let tracked = matches!(kind,                                                                                     // | || [B.2] V02_T0    ||
        MetadataFileKind::Toml | MetadataFileKind::Slate | MetadataFileKind::Frame                                   // | || [B.2] V02_T0B   ||
        | MetadataFileKind::Tablet | MetadataFileKind::Cmake | MetadataFileKind::Makefile                            // | || [B.2] V02_T1    ||
        | MetadataFileKind::C | MetadataFileKind::Rust | MetadataFileKind::Go                                        // | || [B.2] V02_T2    ||
        | MetadataFileKind::Shell | MetadataFileKind::Jsonc                                                          // | || [B.2] V02_T2B   ||
        | MetadataFileKind::Asm | MetadataFileKind::Ld | MetadataFileKind::Systemd);                                 // | || [B.2] V02_T2C   ||
    if !tracked || !profile.has_140_frame { return; }                                                                // | || [B.2] V02_SK    ||
    if let Some(cls) = profile.declared_contract.get("class").map(String::as_str) {                                  // | || [B.2] V02_C0    ||
        if kind == MetadataFileKind::Tablet && !cls.starts_with("tablet_closing.") {                                 // | || [B.2] V02_C1    ||
            gaps.push(format!(concat!(                                                                               // | || [B.2] V02_C2    ||
                "legacy:v0.2-tablet-class ",                                                                         // | || [B.2] V02_C2B   ||
                "(upgrade class={} to tablet_closing.<subclass>)"), cls));                                           // | || [B.2] V02_C2C   ||
        } else if kind == MetadataFileKind::Makefile && !cls.starts_with("makefile_closing.") {                      // | || [B.2] V02_C3    ||
            gaps.push(format!(concat!("legacy:v0.2-makefile-class (upgrade class={} to ",                            // | || [B.2] V02_C4A   ||
                "makefile_closing.<hub|forwarder>)"), cls));                                                         // | || [B.2] V02_C4B   ||
        } else if !cls.contains('.') {                                                                               // | || [B.2] V02_C5    ||
            gaps.push(format!(concat!(                                                                               // | || [B.2] V02_C6    ||
                "legacy:v0.2-subclass ",                                                                             // | || [B.2] V02_C6B   ||
                "(upgrade bare class={} to dotted <root>.<subclass>)"), cls));                                       // | || [B.2] V02_C6C   ||
        }                                                                                                            // | || [B.2] V02_C7    ||
    } else if matches!(                                                                                              // | || [B.2] V02_C8    ||
        kind, MetadataFileKind::Slate | MetadataFileKind::Frame | MetadataFileKind::Tablet                           // | || [B.2] V02_C8B   ||
    ) {                                                                                                              // | || [B.2] V02_C8C   ||
        gaps.push(concat!(                                                                                           // | || [B.2] V02_C9    ||
            "legacy:v0.2-subclass ",                                                                                 // | || [B.2] V02_C9B   ||
            "(declare dotted class=<root>.<subclass> in @closing_contract)",                                         // | || [B.2] V02_C9C   ||
        ).into());                                                                                                   // | || [B.2] V02_C9D   ||
    }                                                                                                                // | || [B.2] V02_CE    ||
    let tier = profile.declared_contract.get("schema_tier").map(|v| v.to_ascii_lowercase());                         // | || [B.2] V02_ST    ||
    match tier.as_deref() {                                                                                          // | || [B.2] V02_SM    ||
        None => gaps.push(concat!(                                                                                   // | || [B.2] V02_SN0   ||
            "legacy:v0.2-schema-tier (declare schema_tier=minimum|standard|extended ",                               // | || [B.2] V02_SN0B  ||
            "in @closing_contract)").into()),                                                                        // | || [B.2] V02_SN1   ||
        Some("minimum") => gaps.push(                                                                                // | || [B.2] V02_SMN   ||
            "minimal:schema-tier-minimum (explicit v0.2.0 minimum schema tier)".into()),                             // | || [B.2] V02_SMN2  ||
        Some(_) => {}                                                                                                // | || [B.2] V02_SOK   ||
    }                                                                                                                // | || [B.2] V02_SME   ||
    let aud = profile.declared_contract.get("audience").map(|v| v.to_ascii_lowercase());                             // | || [B.2] V02_AU    ||
    if tier.as_deref() != Some("minimum")                                                                            // | || [B.2] V02_A0    ||
        && (aud.as_deref() != Some("tri") || !profile.has_tri_audience)                                              // | || [B.2] V02_A0B   ||
    {                                                                                                                // | || [B.2] V02_A0C   ||
        gaps.push(concat!(                                                                                           // | || [B.2] V02_A1    ||
            "legacy:v0.2-tri-audience ",                                                                             // | || [B.2] V02_A1B   ||
            "(upgrade Block 5 WHY & @closing_contract to audience=tri)",                                             // | || [B.2] V02_A1C   ||
        ).into());                                                                                                   // | || [B.2] V02_A1D   ||
    }                                                                                                                // | || [B.2] V02_AE    ||
    if kind == MetadataFileKind::Tablet && tier.as_deref() != Some("minimum") {                                      // | || [B.2] V02_TB0   ||
        if !profile.has_proof_sheet_binding {                                                                        // | || [B.2] V02_TB1   ||
            gaps.push(concat!(                                                                                       // | || [B.2] V02_TB2   ||
                "legacy:v0.2-proof-card ",                                                                           // | || [B.2] V02_TB2B  ||
                "(upgrade Block 5 to include PROOF_CARD / proof_sheet_ref)",                                         // | || [B.2] V02_TB2C  ||
            ).into());                                                                                               // | || [B.2] V02_TB2D  ||
        }                                                                                                            // | || [B.2] V02_TB3   ||
        if profile.observed_witness_states.len() < 4 {                                                               // | || [B.2] V02_TB4   ||
            gaps.push(format!(concat!("legacy:v0.2-witness-states (upgrade Block 5 to 4 ",                           // | || [B.2] V02_TB5A  ||
                "witness_proceed..witness_halt statements, found {})"),                                              // | || [B.2] V02_TB5B  ||
                profile.observed_witness_states.len()));                                                             // | || [B.2] V02_TB5C  ||
        }                                                                                                            // | || [B.2] V02_TB6   ||
    }                                                                                                                // | || [B.2] V02_TBE   ||
}                                                                                                                    // | || [B.2] FN_V02E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Localized DAR Finalizer & T4 Verifier Evaluator | Z=0 FINALIZER ]-----------------------------+ || [B.3] FINALIZE  ||
// || | DOC: WHAT - Emits localized `[B5:C.n]` `DarRepairTicket`s via `push_dar_issue` & grades `ClosingTier`.          | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Pinpoints every Block 5 failure to exact room, line, Tryte5 trunk & repair tier cleanly.            | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Maps `DIAG_CLOS_0501..0505` -> `[B5:C.0|C.4|C.5]` and records tier on `CheckReport`.                | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `finalize_closing_assessment` & `eval_closing_verify_status` ([MIN/REQ]) ]------------------------- | || [B.3.1] FIN     ||
// || | - - [ Group B.3.1.a: DAR Room Mapping, Finalizer & T4 Verifier Status ] - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Maps a Block 5 [`OmniDiagCode`] to its localized `[B5:C.n]` chamber, Z-depth, and repair tier.
 *
 * # Arguments
 * - `code`: Block 5 diagnostic code (`DIAG_CLOS_0501..0505`).
 *
 * # Returns
 * Tuple `(room, z_depth, repair_tier)`: `("C.0", 1, Tier1Mechanical)` for geometry drift,
 * `("C.0", 1, Tier2Semantic)` for missing banner, `("C.4", 0, Tier2Semantic)` for leakage/commit
 * breach, or `("C.5", -1, Tier2Semantic)` for contract/class conflicts.
 *
 * # Panics & Invariants
 * Never panics; deterministic total mapping over all Block 5 diagnostic codes.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CLOS-0501 | Tryte5 244/0xF4 Rollback]` -> `("C.0", 1, Tier2Semantic)`.
 * - `[E-CLOS-0502 | Tryte5 249/0xF9 TrapBounds]` -> `("C.0", 1, Tier1Mechanical)`.
 * - `[E-CLOS-0504 | Tryte5 244/0xF4 Rollback]` -> `("C.4", 0, Tier2Semantic)`.
 * - `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]` and
 *   `[E-CLOS-0505 | Tryte5 244/0xF4 Rollback]` -> `("C.5", -1, Tier2Semantic)`.
 */                                                                                                                  // | || [B.3] DOC_DRC   ||
fn dar_room_and_tier_for_closing(code: OmniDiagCode) -> (&'static str, i8, DarRepairTier) {                          // | || [B.3] FN_DRC    ||
    if code == DIAG_CLOS_GEOMETRY_DRIFT { return ("C.0", 1, DarRepairTier::Tier1Mechanical); }                       // | || [B.3] DRC_GE    ||
    if code == DIAG_CLOS_BANNER_MISSING { return ("C.0", 1, DarRepairTier::Tier2Semantic); }                         // | || [B.3] DRC_BN    ||
    if code == DIAG_CLOS_LEAK_OR_COMMIT { return ("C.4", 0, DarRepairTier::Tier2Semantic); }                         // | || [B.3] DRC_LC    ||
    ("C.5", -1, DarRepairTier::Tier2Semantic)                                                                      // ==| || [B.3] DRC_DF    ||
}                                                                                                                    // | || [B.3] FN_DRCE   ||
/**
 * Emits localized `[B5:C.n]` [`DarRepairTicket`]s for all hard errors, resolves the final
 * [`ClosingTier`], records it on `report`, and returns the completed [`ClosingAssessment`].
 *
 * # Arguments
 * - `path`: Target file path for emitted DAR issues.
 * - `kind`: Classified [`MetadataFileKind`] governing open-border vs framed tier decisions.
 * - `rules`: Active [`RuleSet`] governing `closing_allow_minimal_skeleton` and `vault_cols`.
 * - `profile`: Extracted [`ClosingContractProfile`] owned into the returned assessment.
 * - `hard_errors`: Collected `(line_no, code, message, action)` hard Block 5 violations.
 * - `gaps`: Collected non-blocking upgrade debt descriptions.
 * - `report`: Mutable [`CheckReport`] updated with DAR issues and `[CLOSING]` tier counters.
 *
 * # Returns
 * The completed [`ClosingAssessment`] with final [`ClosingTier`], `profile`, and `gaps`.
 *
 * # Panics & Invariants
 * Never panics; `hard_errors` non-empty always yields `ClosingTier::Misaligned` and emits one
 * localized `[B5:C.n]` [`DarRepairTicket`] per hard error.
 *
 * # Diagnostic & DAR Codes
 * Emits `DIAG_CLOS_0501..0505` tickets on `Misaligned`; zero hard issues on `Standard`
 * (`[Tryte5 246/0xF6 Proceed]`) or `Minimal` / `AlignedOutdated` (`[Tryte5 245/0xF5 Await]`).
 */                                                                                                                  // | || [B.3] DOC_FIN   ||
fn finalize_closing_assessment(                                                                                      // | || [B.3] FN_FIN    ||
    path: &Path, kind: MetadataFileKind, rules: &RuleSet, profile: ClosingContractProfile,                           // | || [B.3] FIN_A1    ||
    hard_errors: Vec<(Option<usize>, OmniDiagCode, String, &'static str)>, gaps: Vec<String>,                        // | || [B.3] FIN_A2    ||
    report: &mut CheckReport,                                                                                        // | || [B.3] FIN_A3    ||
) -> ClosingAssessment {                                                                                             // | || [B.3] FIN_SIG   ||
    let open_cols = closing_open_ceiling(kind, rules);                                                               // | || [B.3] FIN_OC    ||
    let matched_ob = profile.is_open_border_doc && profile.detected_vault_cols == open_cols;                         // | || [B.3] FIN_MOB   ||
    let is_trans_140 = profile.has_140_frame && !matched_ob                                                          // | || [B.3] FIN_T0    ||
        && profile.detected_vault_cols != 0 && profile.detected_vault_cols != rules.vault_cols;                      // | || [B.3] FIN_T1    ||
    let has_leg = gaps.iter().any(|g| g.starts_with("legacy:"));                                                     // | || [B.3] FIN_HL    ||
    let has_non_min = gaps.iter().any(|g| !g.starts_with("minimal:"));                                               // | || [B.3] FIN_NM    ||
    let is_legacy = !profile.has_skeleton_marker && !profile.is_structured_json                                      // | || [B.3] FIN_LG0   ||
        && kind != MetadataFileKind::Generic                                                                         // | || [B.3] FIN_LG0B  ||
        && (profile.has_legacy_active_code || has_leg || (profile.has_140_frame && has_non_min));                    // | || [B.3] FIN_LG1   ||
    let tier = if !hard_errors.is_empty() {                                                                          // | || [B.3] FIN_H0    ||
        for (line_no, code, msg, action) in hard_errors {                                                            // | || [B.3] FIN_H1    ||
            let (room, z, rtier) = dar_room_and_tier_for_closing(code);                                              // | || [B.3] FIN_H1A   ||
            let ticket = DarRepairTicket::for_framework_room(                                                        // | || [B.3] FIN_H1B   ||
                code, 5, room, line_no, Some(z), rtier, action,                                                      // | || [B.3] FIN_H1B2  ||
            );                                                                                                       // | || [B.3] FIN_H1B3  ||
            report.push_dar_issue(path, line_no, Severity::Error, ticket, msg);                                      // | || [B.3] FIN_H2    ||
        }                                                                                                            // | || [B.3] FIN_H3    ||
        ClosingTier::Misaligned                                                                                      // | || [B.3] FIN_H4    ||
    } else if gaps.is_empty() {                                                                                      // | || [B.3] FIN_S     ||
        ClosingTier::Standard                                                                                        // | || [B.3] FIN_SR    ||
    } else if profile.is_structured_json {                                                                           // | || [B.3] FIN_JS    ||
        ClosingTier::Minimal                                                                                         // | || [B.3] FIN_JSR   ||
    } else if !rules.closing_allow_minimal_skeleton || is_trans_140 || is_legacy {                                   // | || [B.3] FIN_O0    ||
        ClosingTier::AlignedOutdated                                                                                 // | || [B.3] FIN_OR    ||
    } else {                                                                                                         // | || [B.3] FIN_M     ||
        ClosingTier::Minimal                                                                                         // | || [B.3] FIN_MR    ||
    };                                                                                                               // | || [B.3] FIN_TE    ||
    report.record_closing_tier(tier);                                                                                // | || [B.3] FIN_REC   ||
    ClosingAssessment { tier, profile, gaps }                                                                      // ==| || [B.3] FIN_RET   ||
}                                                                                                                    // | || [B.3] FN_FINE   ||
/**
 * Projects a [`ClosingAssessment`] into its quad-state [`ClosingVerifyStatus`].
 *
 * # Arguments
 * - `assessment`: Reference to a completed [`ClosingAssessment`].
 *
 * # Returns
 * [`ClosingVerifyStatus::Proceed`] (`+1`) for `Standard`, [`ClosingVerifyStatus::Await`] (`0`)
 * for `Minimal` or `AlignedOutdated`, or [`ClosingVerifyStatus::Rollback`] (`-1`) for `Misaligned`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation; pure total match over [`ClosingTier`].
 *
 * # Diagnostic & DAR Codes
 * - `ClosingTier::Standard` -> `Proceed` (`[Tryte5 246/0xF6 Proceed]`).
 * - `ClosingTier::Minimal` / `AlignedOutdated` -> `Await` (`[Tryte5 245/0xF5 Await]`).
 * - `ClosingTier::Misaligned` -> `Rollback` (`DIAG_CLOS_0501..0505`,
 *   `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]`).
 */                                                                                                                  // | || [B.3] DOC_EVV   ||
#[must_use]                                                                                                          // | || [B.3] MU_EVV    ||
pub fn eval_closing_verify_status(assessment: &ClosingAssessment) -> ClosingVerifyStatus {                           // | || [B.3] FN_EVV    ||
    match assessment.tier {                                                                                          // | || [B.3] EVV_MT    ||
        ClosingTier::Standard => ClosingVerifyStatus::Proceed,                                                     // ==| || [B.3] EVV_P     ||
        ClosingTier::Minimal | ClosingTier::AlignedOutdated => ClosingVerifyStatus::Await,                           // | || [B.3] EVV_A     ||
        ClosingTier::Misaligned => ClosingVerifyStatus::Rollback,                                                    // | || [B.3] EVV_R     ||
    }                                                                                                                // | || [B.3] EVV_MTE   ||
}                                                                                                                    // | || [B.3] FN_EVVE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Grades each file's Block 5 shipping dock cleanly and confirms safe-stop exits.         : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Emits localized `[B5:C.n]` `DarRepairTicket`s (`DIAG_CLOS_0501..0505`) across    : || [B.4] INTERMED  ||
// ||   :   all 16 file kinds while preserving 100% of Commit Law, 4-state witness & class/subclass contract checks.    : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-6E (`0x04`) verifier leaf strictly downward over `closing::{types, : || [B.4] ENGINE    ||
// ||   :   scan}`, `metadata`, `rules`, `core`, and `error` (`no_leak=true`) with zero external crates.                : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true | zero_unsafe=true : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT BLOCK | [V-SPACE] +1 VERITAS | BODY --> AUDIT | Closing Verifier Proof & Self-Audit | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Proofs: [A.0] Index | [A.1] VERIFY | [A.2] VALIDATE | [A.3] ASSERT | [A.4] EMERGE | [A.5] PROOF | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: AUDIT INDEX (class=rust_audit.lib | 4x4 Fractal DAR | BODY --> AUDIT) | Z=0 INDEX ]--------------------+ || [A.0] INDEX     ||
// || | - [class] rust_audit.lib  : Rung-6E (`0x04`) ABI calipers, localized DAR ticket self-audit & 16B Proof Sheet.   | || [A.0] CLASS     ||
// || | - [A.1] [VERIFY]   [MIN/REQ] Static Calipers  : 12B FlightCard, 16B ProofSheet, Rev 5, `0x04`, `types`+`scan`.  | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] [STD]     Self-Audit Probe : `closing_verify_self_audit` proving `[B5:C.n]` DAR tickets.     | || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   [STD]     Triad Gate & DAR : `closing_verify_triad_gate` + 4-row DAR fault routing table.    | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   [STD]     Inline 4-Sec Mod : `#[cfg(test)]` tests for Shell/JSON/JSONC/Generic + DAR codes.  | || [A.0] ITEM_4    ||
// || | - [A.5] [PROOF]    [STD]     16B Proof Sheet  : `closing_verify_proof_sheet` releasing leaf baton `0x04`.       | || [A.0] ITEM_5    ||
// || | - [A.6] [WHY]      [MIN/REQ] Audit Contract   : Tri-Audience WHY + `@audit_contract`.                           | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Compile-Time ABI & Downward Interlock Calipers | Z=0 STATIC ]---------------------------------+ || [A.1] STATIC    ||
// || | DOC: WHAT - Pins 12B FlightCard, 16B ProofSheet, Rev 5, `0x04`, `CLOSING_TYPES_SEALED` & `CLOSING_SCAN_SEALED`. | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures verifier cannot build out-of-order against lower Block 5 leaves (`0x01`, `0x02`).           | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - `const _: () = assert!(...)` plus `pub const fn closing_verify_static_proof() -> bool`.             | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Compile-Time Size & Downward Seal Calipers ([MIN/REQ]) ]------------------------------------------- | || [A.1.1] CALIPER ||
// || | - - [ Group A.1.1.a: POD Size, Rev 5, Baton `0x04` & `types`/`scan` Interlock ] - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(core::mem::size_of::<ClosingVerifyFlightCard>() == 12);                                        // | || [A.1] SZ_FC     ||
const _: () = assert!(core::mem::align_of::<ClosingVerifyFlightCard>() == 4);                                        // | || [A.1] AL_FC     ||
const _: () = assert!(core::mem::size_of::<ClosingVerifyProofSheet>() == 16);                                        // | || [A.1] SZ_PS     ||
const _: () = assert!(core::mem::align_of::<ClosingVerifyProofSheet>() == 4);                                        // | || [A.1] AL_PS     ||
const _: () = assert!(CLOSING_VERIFY_REV == 5 && CLOSING_VERIFY_BATON_BIT == 0x04);                                  // | || [A.1] PIN_REV   ||
const _: () = assert!(CLOSING_TYPES_SEALED == 1 && CLOSING_SCAN_SEALED == 1);                                        // | || [A.1] PIN_DWN   ||
const _: () = assert!(closing_types_static_proof() && closing_scan_static_proof());                                  // | || [A.1] PIN_SP    ||
/**
 * Compile-time `const` proof certifying Rung-6E (`0x04`) `closing::verify` ABI sizes and
 * downward interlock on `CLOSING_TYPES_SEALED` and `CLOSING_SCAN_SEALED`.
 *
 * # Arguments
 * Takes no arguments; evaluates compile-time POD and downward seal constants exclusively.
 *
 * # Returns
 * `true` when `ClosingVerifyFlightCard` (`12` B), `ClosingVerifyProofSheet` (`16` B),
 * `CLOSING_VERIFY_REV` (`5`), `CLOSING_VERIFY_BATON_BIT` (`0x04`), downward seals, and
 * `CLOSING_VERIFY_MODULE_ID` all hold.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap). Any mismatch trips Block 4 `A.1` static assertions.
 *
 * # Diagnostic & DAR Codes
 * - All pins verified -> `[Tryte5 246/0xF6 Proceed]`.
 * - Any pin broken -> `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn closing_verify_static_proof() -> bool {                                                                 // | || [A.1] FN_SP     ||
    core::mem::size_of::<ClosingVerifyFlightCard>() == 12                                                            // | || [A.1] SP_FC     ||
        && core::mem::size_of::<ClosingVerifyProofSheet>() == 16                                                     // | || [A.1] SP_PS     ||
        && CLOSING_VERIFY_REV == 5                                                                                   // | || [A.1] SP_REV    ||
        && CLOSING_VERIFY_BATON_BIT == 0x04                                                                          // | || [A.1] SP_BTN    ||
        && CLOSING_TYPES_SEALED == 1                                                                                 // | || [A.1] SP_TY     ||
        && CLOSING_SCAN_SEALED == 1                                                                                  // | || [A.1] SP_SC     ||
        && closing_types_static_proof()                                                                              // | || [A.1] SP_TSP    ||
        && closing_scan_static_proof()                                                                               // | || [A.1] SP_SSP    ||
        && !CLOSING_VERIFY_MODULE_ID.is_empty()                                                                    // ==| || [A.1] SP_ID     ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Live Localized-DAR Verifier Self-Audit Probe | Z=0 VALIDATE ]-------------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies clean skeleton grading and Commit Law / leakage localized `[B5:C.4]` DAR ticket emission.  | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves `CheckReport::push_dar_issue` emits structured `[B5:C.4]` tickets on Block 5 violations.     | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Runs in-memory clean + leak probes and checks `first_dar_ticket(DIAG_CLOS_LEAK_OR_COMMIT)`.         | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Runtime Verifier & DAR Ticket Self-Audit ([STD]) ]------------------------------------------------- | || [A.2.1] SELF    ||
// || | - - [ Group A.2.1.a: `closing_verify_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Runs a zero-I/O self-audit over `closing::verify` confirming clean `0:MINIMAL` grading and
 * localized `[B5:C.4]` `DIAG_CLOS_LEAK_OR_COMMIT` DAR tickets on Block 1..4 leakage.
 *
 * # Arguments
 * Takes no arguments; runs deterministic in-memory clean skeleton and Cargo leak probes.
 *
 * # Returns
 * `Ok(())` when static calipers, clean skeleton tier, and localized DAR emission all hold.
 *
 * # Errors
 * Returns `Err("E-CLOS-0506")` if static calipers, tier grading, or DAR ticket emission fails.
 *
 * # Panics & Invariants
 * Never panics; zero filesystem I/O and non-destructive across all in-memory probes.
 *
 * # Diagnostic & DAR Codes
 * - Self-audit green -> `[Tryte5 246/0xF6 Proceed]` (verifying
 *   `[E-CLOS-0504 | Tryte5 244/0xF4 Rollback]`).
 * - Self-audit fault -> `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn closing_verify_self_audit() -> Result<(), &'static str> {                                                     // | || [A.2] FN_SA     ||
    if !closing_verify_static_proof() { return Err("E-CLOS-0506"); }                                                 // | || [A.2] SA_SP     ||
    let rules = RuleSet::builtin_rev5();                                                                             // | || [A.2] SA_RUL    ||
    let skel = "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n";                                       // | || [A.2] SA_SK     ||
    let mut r_sk = CheckReport::default();                                                                           // | || [A.2] SA_RSK    ||
    let a_sk = audit_closing_with_rules(                                                                             // | || [A.2] SA_ASK    ||
        Path::new("s.toml"), skel, MetadataFileKind::Toml, &rules, &mut r_sk,                                        // | || [A.2] SA_ASK1   ||
    );                                                                                                               // | || [A.2] SA_ASK2   ||
    if a_sk.tier != ClosingTier::Minimal || r_sk.error_count() != 0 { return Err("E-CLOS-0506"); }                   // | || [A.2] SA_C0     ||
    let bad = concat!(                                                                                               // | || [A.2] SA_BD     ||
        "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n",                                                          // | || [A.2] SA_BD1    ||
        "# BLOCK 5:\n[dependencies]\nfoo = \"1\"\n",                                                                 // | || [A.2] SA_BD2    ||
    );                                                                                                               // | || [A.2] SA_BD3    ||
    let mut r_bad = CheckReport::default();                                                                          // | || [A.2] SA_RBD    ||
    let a_bad = audit_closing_with_rules(                                                                            // | || [A.2] SA_ABD    ||
        Path::new("Cargo.toml"), bad, MetadataFileKind::Toml, &rules, &mut r_bad,                                    // | || [A.2] SA_ABD1   ||
    );                                                                                                               // | || [A.2] SA_ABD2   ||
    if a_bad.tier != ClosingTier::Misaligned || r_bad.error_count() == 0                                             // | || [A.2] SA_B0     ||
        || r_bad.first_dar_ticket(DIAG_CLOS_LEAK_OR_COMMIT).is_none()                                                // | || [A.2] SA_B1     ||
    { return Err("E-CLOS-0506"); }                                                                                   // | || [A.2] SA_BE     ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Triad Gate & DAR Diagnostic Table | Z=0 ASSERT ]----------------------------------------------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Enforces `closing_verify_triad_gate` over an optional assessment and pins DAR fault routes.         | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives `closing::verify` O(1) proof-sheet triage before releasing leaf baton `0x04`.                 | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Checks static proof then routes `Some(a)` via `eval_closing_verify_status` (`None` -> `Proceed`).   | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Triad Gate & DAR Fault Routing Table ([STD]) ]----------------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `closing_verify_triad_gate` & 4-Row DAR Table ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// || | DAR_ROW_1 | +1:PROCEED  | Tryte5 246 (0xF6) | CLEAR       | `+1:STANDARD` Block 5 verified (0 errors, 0 gaps).  | || [A.3] DAR_1     ||
// || | DAR_ROW_2 |  0:AWAIT    | Tryte5 245 (0xF5) | CLEAR       | Clean `0:MINIMAL` or `-1:OUTDATED` resting calmly.  | || [A.3] DAR_2     ||
// || | DAR_ROW_3 | -1:ROLLBACK | Tryte5 244 (0xF4) | E-CLOS-0503 | `NULL:ERROR` localized via `[B5:C.n]` DAR tickets.  | || [A.3] DAR_3     ||
// || | DAR_ROW_4 | NULL:HALT   | Tryte5 243 (0xF3) | E-CLOS-0506 | Broken ABI pin or verifier self-audit halts leaf.   | || [A.3] DAR_4     ||
/**
 * Triad gate pairing [`closing_verify_static_proof`] with [`eval_closing_verify_status`].
 *
 * # Arguments
 * - `assessment`: Optional [`ClosingAssessment`] to classify (`None` evaluates standby readiness).
 *
 * # Returns
 * [`ClosingVerifyStatus::Halt`] on caliper failure, [`eval_closing_verify_status`] for
 * `Some(assessment)`, or [`ClosingVerifyStatus::Proceed`] when `None` and calipers hold.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation and deterministic across identical assessments.
 *
 * # Diagnostic & DAR Codes
 * - `Proceed` -> `[Tryte5 246/0xF6 Proceed]` | `Await` -> `[Tryte5 245/0xF5 Await]`.
 * - `Rollback` -> `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]` or
 *   `[E-CLOS-0504 | Tryte5 244/0xF4 Rollback]`.
 * - `Halt` -> `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn closing_verify_triad_gate(assessment: Option<&ClosingAssessment>) -> ClosingVerifyStatus {                    // | || [A.3] FN_TG     ||
    if !closing_verify_static_proof() { return ClosingVerifyStatus::Halt; }                                          // | || [A.3] TG_H      ||
    match assessment {                                                                                               // | || [A.3] TG_MT     ||
        Some(a) => eval_closing_verify_status(a),                                                                    // | || [A.3] TG_SM     ||
        None => ClosingVerifyStatus::Proceed,                                                                      // ==| || [A.3] TG_NN     ||
    }                                                                                                                // | || [A.3] TG_MTE    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Inline 4-Section Unit Tests | Z=0 EMERGE ]----------------------------------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Runs 4 inline tests covering JSON, JSONC, Shell DAR tickets, Generic & ProofSheet/FlightCard.       | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms localized `[B5:C.n]` DAR emission stays crisp across every Block 5 grain.                  | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test leakage into Block 3.                             | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline Unit Tests ([STD]) ]----------------------------------------------------------- | || [A.4.1] UNIT    ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    /**
     * Sec 1 (`always_pass`): confirms a complete `100`-col inside-root JSONC Block 5 Closing port
     * grades to [`ClosingTier::Standard`] with zero emitted errors.
     *
     * # Arguments
     * Takes no arguments (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` on assertion success.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if clean JSONC Block 5 verification drops below `+1:STANDARD`.
     *
     * # Diagnostic & DAR Codes
     * Verifies clean `[Tryte5 246/0xF6 Proceed]` path with zero `DIAG_CLOS_0501..0505` tickets.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_closing_verify_sec1_always_pass_jsonc_standard() {                                                       // | || [A.4] SEC1_PASS ||
        let rules = RuleSet::default();                                                                              // | || [A.4] T1_R      ||
        let jc = concat!(                                                                                            // | || [A.4] T1_JC0    ||
            "{\n  // ===[ BLOCK 5: CLOSING ]============================",                                           // | || [A.4] T1_JC1    ||
            "============ tag::block-5-closing[]\n",                                                                 // | || [A.4] T1_JC1B   ||
            "  // ---[ C.0..C.4: SWITCH & CONTRACT ]--------------------",                                           // | || [A.4] T1_JC2    ||
            "------------ tag::closing-port[]\n",                                                                    // | || [A.4] T1_JC2B   ||
            "  //   +1:PROCEED | 0:AWAIT | -1:ROLLBACK | NULL:HALT\n",                                               // | || [A.4] T1_JC3A   ||
            "  //   proof_sheet_ref: Block 4 A.5 | AUDIT --> CLOSING\n",                                             // | || [A.4] T1_JC3B   ||
            "  // ---[ C.5: WITNESSES ]---------------------------------",                                           // | || [A.4] T1_JC4    ||
            "------------ tag::closing-witness[]\n",                                                                 // | || [A.4] T1_JC4B   ||
            "  //   For Everyday Builders: a\n  //   For Intermediate Developers: b\n",                              // | || [A.4] T1_JC5    ||
            "  //   For Senior Engineers: c\n",                                                                      // | || [A.4] T1_JC6    ||
            "  //   witness_proceed | witness_await | witness_rollback | witness_halt\n",                            // | || [A.4] T1_JC7    ||
            "  //   @scripture_third_key Joel 2:21 (open:WEB)\n",                                                    // | || [A.4] T1_JC8    ||
            "  // @closing_contract class=jsonc_closing.config | ",                                                  // | || [A.4] T1_JC9    ||
            "t4_positions=4 | proof_bound=true |\n",                                                                 // | || [A.4] T1_JC9B   ||
            "  // @closing_contract+ witness_states=4 | third_key=true | ",                                          // | || [A.4] T1_JCA    ||
            "audience=tri | schema_tier=standard\n",                                                                 // | || [A.4] T1_JCAB   ||
            "  // =====================================================",                                            // | || [A.4] T1_JCB    ||
            "============= end::block-5-closing[]\n}\n"                                                              // | || [A.4] T1_JCB2   ||
        );                                                                                                           // | || [A.4] T1_JCE    ||
        let mut rep = CheckReport::default();                                                                        // | || [A.4] T1_RP     ||
        let a = audit_closing_with_rules(                                                                            // | || [A.4] T1_A      ||
            Path::new("cfg.jsonc"), jc, MetadataFileKind::Jsonc, &rules, &mut rep,                                   // | || [A.4] T1_A1     ||
        );                                                                                                           // | || [A.4] T1_A2     ||
        assert_eq!(a.tier, ClosingTier::Standard);                                                                   // | || [A.4] T1_ST     ||
        assert_eq!(rep.error_count(), 0);                                                                            // | || [A.4] T1_ERR    ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Sec 2 (`never_fail`): verifies an invalid Shell Block 5 subclass grades `Misaligned` and
     * emits a localized `[B5:C.5]` `DIAG_CLOS_CLASS_CONFLICT` DAR ticket.
     *
     * # Arguments
     * Takes no arguments (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` on assertion success.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `expect` if class conflict fails to localize to Block 5 `C.5`.
     *
     * # Diagnostic & DAR Codes
     * Verifies `[E-CLOS-0505 | Tryte5 244/0xF4 Rollback]` DAR ticket coordinate attribution.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_closing_verify_sec2_never_fail_emits_localized_dar_tickets() {                                           // | || [A.4] SEC2_FAIL ||
        let rules = RuleSet::default();                                                                              // | || [A.4] T2_R      ||
        let bad = "# BLOCK 5: CLOSING BLOCK\n# @closing_contract class=shell_closing.bogus\n";                       // | || [A.4] T2_BD     ||
        let mut rep = CheckReport::default();                                                                        // | || [A.4] T2_RP     ||
        let a = audit_closing_with_rules(                                                                            // | || [A.4] T2_A      ||
            Path::new("bad.sh"), bad, MetadataFileKind::Shell, &rules, &mut rep,                                     // | || [A.4] T2_A1     ||
        );                                                                                                           // | || [A.4] T2_A2     ||
        assert_eq!(a.tier, ClosingTier::Misaligned);                                                                 // | || [A.4] T2_MS     ||
        let tk = rep.first_dar_ticket(DIAG_CLOS_CLASS_CONFLICT)                                                      // | || [A.4] T2_TK     ||
            .expect("expected DIAG_CLOS_CLASS_CONFLICT");                                                            // | || [A.4] T2_TK1    ||
        assert_eq!(tk.coord.block, Some(5));                                                                         // | || [A.4] T2_BK     ||
        assert_eq!(tk.coord.room.as_deref(), Some("C.5"));                                                           // | || [A.4] T2_RM     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Sec 3 (`invariants`): confirms missing Block 5 banners emit `DIAG_CLOS_BANNER_MISSING` and
     * plain `Generic` Block 5 files grade non-blocking [`ClosingTier::Minimal`].
     *
     * # Arguments
     * Takes no arguments (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` on assertion success.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` if missing-banner rejection or Generic `Minimal` drifts.
     *
     * # Diagnostic & DAR Codes
     * Verifies `[E-CLOS-0501 | Tryte5 244/0xF4 Rollback]` and `[Tryte5 245/0xF5 Await]` routing.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_closing_verify_sec3_invariants_generic_and_missing_banner() {                                            // | || [A.4] SEC3_INV  ||
        let rules = RuleSet::default();                                                                              // | || [A.4] T3_R      ||
        let mut r_mis = CheckReport::default();                                                                      // | || [A.4] T3_RM     ||
        let a_mis = audit_closing_with_rules(                                                                        // | || [A.4] T3_A0     ||
            Path::new("no.rs"), "fn x() {}\n", MetadataFileKind::Rust, &rules,                                       // | || [A.4] T3_A0B    ||
            &mut r_mis);                                                                                             // | || [A.4] T3_A1     ||
        assert_eq!(a_mis.tier, ClosingTier::Misaligned);                                                             // | || [A.4] T3_MS     ||
        assert!(r_mis.first_dar_ticket(DIAG_CLOS_BANNER_MISSING).is_some());                                         // | || [A.4] T3_TK     ||
        let mut r_gen = CheckReport::default();                                                                      // | || [A.4] T3_RG     ||
        let a_gen = audit_closing_with_rules(                                                                        // | || [A.4] T3_G0     ||
            Path::new("notes.txt"), "# BLOCK 5: CLOSING BLOCK\nok\n",                                                // | || [A.4] T3_G0B    ||
            MetadataFileKind::Generic, &rules, &mut r_gen);                                                          // | || [A.4] T3_G1     ||
        assert_eq!(a_gen.tier, ClosingTier::Minimal);                                                                // | || [A.4] T3_GM     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Sec 4 (`emerge`): proves [`closing_verify_proof_sheet`], [`closing_verify_flight_card`], and
     * [`commit_closing_verify_baton`] synthesize and release leaf baton `0x04` end-to-end.
     *
     * # Arguments
     * Takes no arguments (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` on assertion success.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` if proof validity, soundness, or baton `0x04` drifts.
     *
     * # Diagnostic & DAR Codes
     * Verifies `1x` baton `0x04` release under `[Tryte5 246/0xF6 Proceed]` (`escalation_code = 0`).
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_closing_verify_sec4_emergence_proof_sheet_and_commit() {                                                 // | || [A.4] SEC4_EMER ||
        let ps = closing_verify_proof_sheet(None);                                                                   // | || [A.4] T4_PS     ||
        let card = closing_verify_flight_card(None);                                                                 // | || [A.4] T4_FC     ||
        assert!(closing_verify_self_audit().is_ok());                                                                // | || [A.4] T4_SA     ||
        assert_eq!(ps.validity, 1);                                                                                  // | || [A.4] T4_V      ||
        assert_eq!(ps.soundness, 1);                                                                                 // | || [A.4] T4_S      ||
        assert_eq!(ps.earned_baton >> 16, CLOSING_VERIFY_BATON_BIT);                                                 // | || [A.4] T4_BTN    ||
        assert_eq!(commit_closing_verify_baton(&card), Ok(CLOSING_VERIFY_BATON_BIT));                                // | || [A.4] T4_CMT    ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16B Closing Verifier Proof Sheet Synthesizer | Z=0 PROOF ]--------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `ClosingVerifyProofSheet` once (`1x`) releasing leaf baton `0x04`.                  | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Supplies `closing/mod.rs` O(1) earned-baton rollup for Rung-6E leaf 3 cleanly.                      | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Sec 1..4 meet-semilattice and packs `CLOSING_VERIFY_BATON_BIT` into high 16 bits.         | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `closing_verify_proof_sheet` & Baton `0x04` ] - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates Rung-6E (`0x04`) `closing::verify` calipers and localized DAR self-audit once (`1x`),
 * returning a fixed 16-byte [`ClosingVerifyProofSheet`] packing `CLOSING_VERIFY_BATON_BIT`
 * (`0x04`).
 *
 * # Arguments
 * - `assessment`: Optional [`ClosingAssessment`] evaluated by Section 3 triad gate.
 *
 * # Returns
 * A 16-byte [`ClosingVerifyProofSheet`] carrying section verdicts, validity/soundness, escalation
 * code (`0`, `503`, or `506`), and `earned_baton` (`0x04 << 16` when valid and `t4_verdict >= 0`).
 *
 * # Panics & Invariants
 * Never panics; runs `closing_verify_self_audit` strictly once (`1x`) with `reserved == 0`.
 *
 * # Diagnostic & DAR Codes
 * - Valid and clear -> `escalation_code = 0` (`[Tryte5 246/0xF6 Proceed]` or `245/0xF5 Await`).
 * - Assessment rollback -> `escalation_code = 503`
 *   (`[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]`).
 * - Caliper or self-audit halt -> `escalation_code = 506`
 *   (`[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`).
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn closing_verify_proof_sheet(                                                                                   // | || [A.5] FN_PS     ||
    assessment: Option<&ClosingAssessment>,                                                                          // | || [A.5] FN_PS1    ||
) -> ClosingVerifyProofSheet {                                                                                       // | || [A.5] FN_PS2    ||
    let sec1: i8 = if closing_verify_static_proof() { 1 } else { -2 };                                               // | || [A.5] PS_S1     ||
    let sec2: i8 = if closing_verify_self_audit().is_ok() { 1 } else { -2 };                                         // | || [A.5] PS_S2     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 {                                                                         // | || [A.5] PS_S3     ||
        closing_verify_triad_gate(assessment) as i8                                                                  // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3C    ||
    let sec4: i8 = if sec1 > 0 && sec2 > 0 && sec3 >= 0 { 1 } else { sec3 };                                         // | || [A.5] PS_S4     ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if sec1 >= 0 { mask |= 0x0001; }                                                                                 // | || [A.5] PS_M1     ||
    if sec2 >= 0 { mask |= 0x0002; }                                                                                 // | || [A.5] PS_M2     ||
    if sec3 >= 0 { mask |= 0x0004; }                                                                                 // | || [A.5] PS_M3     ||
    if sec4 >= 0 { mask |= 0x0008; }                                                                                 // | || [A.5] PS_M4     ||
    let t4 = sec1.min(sec2).min(sec3).min(sec4);                                                                     // | || [A.5] PS_T4     ||
    let validity: i8 = if mask == 0x000F && t4 >= 0 { 1 } else if mask == 0x000F { -2 } else { -1 };                 // | || [A.5] PS_VAL    ||
    let soundness: i8 = if validity == 1 && t4 == 1 { 1 }                                                            // | || [A.5] PS_SND    ||
        else if validity == 1 && t4 == 0 { 0 } else { -1 };                                                          // | || [A.5] PS_SNDB   ||
    let esc: u16 = if validity > 0 && t4 >= 0 { 0 } else if t4 == -1 { 503 } else { 506 };                           // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_B0     ||
        (CLOSING_VERIFY_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                               // | || [A.5] PS_B1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_BE     ||
    ClosingVerifyProofSheet {                                                                                        // | || [A.5] PS_LIT    ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_L1     ||
        sec1_verify: sec1, sec2_validate: sec2,                                                                      // | || [A.5] PS_L1B    ||
        sec3_triad: sec3, sec4_emerge: sec4, validity, soundness, t4_verdict: t4, reserved: 0,                       // | || [A.5] PS_L2     ||
    }                                                                                                              // ==| || [A.5] PS_RET    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms Block 5 grading catches leaks and produces clear room repair tickets.         : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pins 12B/16B PODs, verifies `DIAG_CLOS_LEAK_OR_COMMIT` & `CLASS_CONFLICT`        : || [A.6] INTERMED  ||
// ||   :   tickets via `first_dar_ticket`, and validates JSON, JSONC, Shell & Generic grading paths cleanly.           : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-6E (`0x04`) `rust_audit.lib` bench downward over          : || [A.6] ENGINE    ||
// ||   :   `closing::{types,scan}`, releasing leaf baton `0x04` cleanly into `closing/mod.rs`.                         : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.lib | archetype=rust_auditor_qa | domain=toolchain | verify=true             : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ t4_tripwires=true | four_sections=true | live_assertions=true | proof_sheet=true             : || [A.6] CONTR_2   ||
// ||   : @audit_contract+ dar_table=true | non_destructive=true | zero_heap=false | no_leak=true | audience=tri        : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ validate=true | schema_tier=standard | subsections=5 | groups=5                              : || [A.6] CONTR_4   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [PROTO] SYNTYNE | AUDIT --> CLOSING | Closing Verifier Leaf Port          | [Z:+1] CLOSING || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | AUDIT --> CLOSING) | Z=0 INDEX ]-------------------------------+ || [C.0] INDEX     ||
// || | - [class] rust_closing.lib : Rung-6E (`0x04`) Block 5 verifier closing port (PLAY..WITNESS).                    | || [C.0] CLASS     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Leaf Flight & Ready: `closing_verify_flight_card` & `is_closing_verify_ready`.      | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [STD]     Rail/Diag/Tryte5   : Zero-heap `const fn` projectors over `ClosingVerifyFlightCard`.| || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [MIN/REQ] Joint Baton Pin    : Compile-time `CLOSING_VERIFY_SEALED = 1` pin.                  | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Atomic Leaf Gate   : `can_commit_closing_verify` & `commit_closing_verify_baton`.   | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd Key : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.    | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Zero-Heap Flight Card & Readiness Probe | Z=0 EXEC ]-------------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Synthesizes 12B `ClosingVerifyFlightCard` from `closing_verify_proof_sheet` once (`1x`) & ready.    | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Feeds `closing/mod.rs` zero-heap tier/leak telemetry for Rung-6E (`0x04`) without duplicate runs.   | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Calls `closing_verify_proof_sheet(assessment)` once and packs error/gap/seal flags into 12B POD.    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Leaf Flight Card & Readiness Probe ([MIN/REQ]) ]---------------------------------------------- | || [C.1.1] PLAY_FN ||
// || | - - [ Group C.1.1.a: `closing_verify_flight_card` & `is_closing_verify_ready` ] - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes a 12-byte [`ClosingVerifyFlightCard`] from [`closing_verify_proof_sheet`]
 * once (`1x`).
 *
 * # Arguments
 * - `assessment`: Optional [`ClosingAssessment`] forwarded once to [`closing_verify_proof_sheet`]
 *   and summarized into error, gap, and block-leakage seal flags.
 *
 * # Returns
 * A fixed 12-byte [`ClosingVerifyFlightCard`] packing `error_count`, `gap_count`, `macro_cpi`,
 * `micro_si`, `sealed_ok` (`1` clean, `0` leaked), and `reserved = 0`.
 *
 * # Panics & Invariants
 * Never panics; invokes [`closing_verify_proof_sheet`] strictly once (`1x`) with `reserved == 0`.
 *
 * # Diagnostic & DAR Codes
 * - `+1:STANDARD` assessment -> `macro_cpi = +1`, `micro_si = +1` (`[Tryte5 246/0xF6 Proceed]`).
 * - Clean `0:MINIMAL` / `-1:OUTDATED` -> `micro_si = 0` (`[Tryte5 245/0xF5 Await]`).
 * - `NULL:ERROR` (`Misaligned`) -> `micro_si = -1`
 *   (`[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]` / `[E-CLOS-0504 | Tryte5 244/0xF4 Rollback]`).
 * - Self-audit or caliper failure -> `macro_cpi = -2`, `micro_si = -2`
 *   (`[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn closing_verify_flight_card(                                                                                   // | || [C.1] FN_FC     ||
    assessment: Option<&ClosingAssessment>,                                                                          // | || [C.1] FN_FC1    ||
) -> ClosingVerifyFlightCard {                                                                                       // | || [C.1] FN_FC2    ||
    let ps = closing_verify_proof_sheet(assessment);                                                                 // | || [C.1] FC_PS     ||
    let (errors, gaps, sealed_ok) = match assessment {                                                               // | || [C.1] FC_MT     ||
        Some(a) => (                                                                                                 // | || [C.1] FC_SM0    ||
            u32::from(a.tier == ClosingTier::Misaligned),                                                            // | || [C.1] FC_SM1    ||
            a.gaps.len() as u32,                                                                                     // | || [C.1] FC_SM2    ||
            u8::from(!a.profile.has_block_leakage),                                                                  // | || [C.1] FC_SM3    ||
        ),                                                                                                           // | || [C.1] FC_SME    ||
        None => (0, 0, 1),                                                                                           // | || [C.1] FC_NN     ||
    };                                                                                                               // | || [C.1] FC_MTE    ||
    ClosingVerifyFlightCard {                                                                                        // | || [C.1] FC_LIT    ||
        error_count: errors,                                                                                         // | || [C.1] FC_L1     ||
        gap_count: gaps,                                                                                             // | || [C.1] FC_L2     ||
        macro_cpi: if ps.sec1_verify > 0 && ps.sec2_validate > 0 { 1 } else { -2 },                                  // | || [C.1] FC_L3     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_L4     ||
        sealed_ok,                                                                                                   // | || [C.1] FC_L5     ||
        reserved: 0,                                                                                                 // | || [C.1] FC_L6     ||
    }                                                                                                              // ==| || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `closing::verify` passes its calipers and localized DAR self-audit.
 *
 * # Arguments
 * Takes no arguments; delegates directly to [`closing_verify_self_audit`].
 *
 * # Returns
 * `true` when [`closing_verify_self_audit`] yields `Ok(())`, else `false`.
 *
 * # Panics & Invariants
 * Never panics; zero filesystem I/O and non-destructive.
 *
 * # Diagnostic & DAR Codes
 * - `true` -> `[Tryte5 246/0xF6 Proceed]`.
 * - `false` -> `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_closing_verify_ready() -> bool { closing_verify_self_audit().is_ok() }                                   // ==| || [C.1] FN_RDY    ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for Rung-6E `closing::verify` leaf readiness telemetry.
 *
 * # Arguments
 * Takes no arguments; inspects [`is_closing_verify_ready`].
 *
 * # Returns
 * Static ASCII status label `"READY"` or `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation for the returned string slice.
 *
 * # Diagnostic & DAR Codes
 * - `"READY"` -> `[Tryte5 246/0xF6 Proceed]`.
 * - `"UNAVAILABLE"` -> `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn closing_verify_status() -> &'static str {                                                                     // | || [C.1] FN_STS    ||
    if is_closing_verify_ready() { "READY" } else { "UNAVAILABLE" }                                                // ==| || [C.1] STS_RET   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Zero-Heap Rail, Diag Tag & Tryte5 Projectors | Z=0 PROJECT ]---------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `ClosingVerifyFlightCard` onto Double-Rail label, DAR tag & Tryte5 sentinel byte.          | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Supplies O(1) zero-heap fault routing from `closing::verify` into `closing/mod.rs` & `framework/`.  | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const functions inspecting `macro_cpi`, `micro_si`, `error_count` & `sealed_ok`.                    | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live Projectors ([MIN/REQ]) ]----------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Zero-Heap Const Projectors ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( +1:STANDARD Block 5 verified; leaf baton 0x04 released )                            | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Clean 0:MINIMAL or -1:OUTDATED rests calmly at Tryte5 245 )                         | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Hard Block 5 error -> Closing <-- Audit via [B5:C.n] E-CLOS-0503/0504 )             | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken ABI pin or verifier self-audit E-CLOS-0506 locks leaf closed )               | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects [`ClosingVerifyFlightCard`] onto its CPI-SI Double-Rail closing label.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`ClosingVerifyFlightCard`].
 *
 * # Returns
 * Static Double-Rail label: `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or
 * `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); checks Halt precedence before Rollback, Await, Proceed.
 *
 * # Diagnostic & DAR Codes
 * - `"CLEAR:PROCEED"` -> `[Tryte5 246/0xF6 Proceed]`.
 * - `"CLEAR:AWAIT"` -> `[Tryte5 245/0xF5 Await]`.
 * - `"THROW:ROLLBACK"` -> `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]` or
 *   `[E-CLOS-0504 | Tryte5 244/0xF4 Rollback]`.
 * - `"TRIP:HALT"` -> `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_closing_verify_rail(card: &ClosingVerifyFlightCard) -> &'static str {                           // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { "TRIP:HALT" }                                                    // | || [C.2] PRL_H     ||
    else if card.micro_si == -1 { "THROW:ROLLBACK" }                                                                 // | || [C.2] PRL_R     ||
    else if card.micro_si == 0 { "CLEAR:AWAIT" }                                                                     // | || [C.2] PRL_A     ||
    else { "CLEAR:PROCEED" }                                                                                       // ==| || [C.2] PRL_P     ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects [`ClosingVerifyFlightCard`] onto its canonical static DAR diagnostic tag string.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`ClosingVerifyFlightCard`].
 *
 * # Returns
 * `"E-CLOS-0506"` on halt, `"E-CLOS-0504"` when `sealed_ok == 0`, `"E-CLOS-0503"` on rollback
 * or non-zero `error_count`, or `"CLEAR"`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); checks safe-stop Halt and leakage precedence first.
 *
 * # Diagnostic & DAR Codes
 * - `"CLEAR"` -> `[Tryte5 246/0xF6 Proceed]` or `[Tryte5 245/0xF5 Await]`.
 * - `"E-CLOS-0503"` -> `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]`.
 * - `"E-CLOS-0504"` -> `[E-CLOS-0504 | Tryte5 244/0xF4 Rollback]`.
 * - `"E-CLOS-0506"` -> `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.2] DOC_TAG   ||
#[must_use]                                                                                                          // | || [C.2] MU_TAG    ||
pub const fn project_closing_verify_diag_tag(card: &ClosingVerifyFlightCard) -> &'static str {                       // | || [C.2] FN_TAG    ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { "E-CLOS-0506" }                                                  // | || [C.2] TAG_1     ||
    else if card.sealed_ok == 0 { "E-CLOS-0504" }                                                                    // | || [C.2] TAG_2     ||
    else if card.micro_si == -1 || card.error_count > 0 { "E-CLOS-0503" }                                            // | || [C.2] TAG_3     ||
    else { "CLEAR" }                                                                                               // ==| || [C.2] TAG_OK    ||
}                                                                                                                    // | || [C.2] FN_TAGE   ||
/**
 * Projects [`ClosingVerifyFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`ClosingVerifyFlightCard`].
 *
 * # Returns
 * Raw Track 0 Tryte5 byte: `243` (`Halt`), `244` (`Rollback`), `245` (`Await`), or `246`
 * (`Proceed`).
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); return value is strictly bounded in `243..=246`.
 *
 * # Diagnostic & DAR Codes
 * - `246` (`0xF6`) -> `Proceed` | `245` (`0xF5`) -> `Await`.
 * - `244` (`0xF4`) -> `Rollback`.
 * - `243` (`0xF3`) -> `Halt` (`[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`).
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_closing_verify_tryte5(card: &ClosingVerifyFlightCard) -> u8 {                                   // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { crate::error::Tryte5Trunk::Halt.as_u8() }                        // | || [C.2] PT5_H     ||
    else if card.micro_si == -1 { crate::error::Tryte5Trunk::Rollback.as_u8() }                                      // | || [C.2] PT5_R     ||
    else if card.micro_si == 0 { crate::error::Tryte5Trunk::Await.as_u8() }                                          // | || [C.2] PT5_A     ||
    else { crate::error::Tryte5Trunk::Proceed.as_u8() }                                                            // ==| || [C.2] PT5_P     ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Compile-Time Joint Baton Seal | Z=0 RECORD ]--------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `CLOSING_VERIFY_SEALED = 1` proving Block 5 verifier closure at compile time.             | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Consumed in `const` assertions by `closing/mod.rs` before releasing Block 5 baton `0x10`.           | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Scalar `pub const u32 = 1` anchored alongside `CLOSING_VERIFY_MODULE_ID` from Block 2 `O.3`.        | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Compile-Time Leaf Seal Pin ([MIN/REQ]) ]----------------------------------------------------------- | || [C.3.1] REC_PIN ||
// || | - - [ Group C.3.1.a: `CLOSING_VERIFY_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/**
 * Earned compile-time joint baton certifying Rung-6E leaf 3 (`closing::verify`) closure (`1`).
 *
 * # Value & Invariants
 * Pinned strictly to `1`; asserted at compile time by `closing/mod.rs` before Rung-6E Block 5
 * capsule baton `0x10` compiles.
 *
 * # Diagnostic & DAR Codes
 * Any value other than `1` fails Commit Law under `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const CLOSING_VERIFY_SEALED: u32 = 1;                                                                          // ==| || [C.3] SEALED    ||
/**
 * Block 5 closing alias pinning `CLOSING_VERIFY_MODULE_ID` for `@closing_contract`
 * `module_id=true`.
 *
 * # Value & Invariants
 * Aliases [`CLOSING_VERIFY_MODULE_ID`]
 * (`"omnicode.track7.validator.omnicheck.auditors.framework.closing.verify"`) so Block 5 `[C.3]`
 * identity checks remain synchronized with Block 2 `[O.3]`.
 *
 * # Diagnostic & DAR Codes
 * Empty identifier fails Commit Law under `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_CID   ||
pub const CLOSING_VERIFY_CLOSING_ID: &str = CLOSING_VERIFY_MODULE_ID;                                              // ==| || [C.3] CLOSE_ID  ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Leaf Baton Commit Gate & @closing_contract | Z=0 COMMIT ]------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in `const fn` (`can_commit_closing_verify` & `commit_closing_verify_baton`).    | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases leaf baton `0x04` ONLY when `macro_cpi > 0`, `micro_si >= 0` & zero leaks hold.            | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` checks over `ClosingVerifyFlightCard` returning `Result<u32, &'static str>`.        | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Baton Releaser ([STD]) ]--------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: `can_commit_closing_verify` & `commit_closing_verify_baton` ] - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release leaf baton `0x04`.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`ClosingVerifyFlightCard`].
 *
 * # Returns
 * `true` strictly when `CLOSING_VERIFY_SEALED == 1`, `error_count == 0`, `sealed_ok == 1`,
 * `macro_cpi > 0`, `micro_si >= Await`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); enforces Commit Law refusal for `-1:ROLLBACK`, leaks,
 * and `NULL:HALT` cards.
 *
 * # Diagnostic & DAR Codes
 * - `true` -> baton `0x04` eligible under `[Tryte5 246/0xF6 Proceed]` or `245/0xF5 Await`.
 * - `false` -> rejected under `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]`,
 *   `[E-CLOS-0504 | Tryte5 244/0xF4 Rollback]`, or `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_closing_verify(card: &ClosingVerifyFlightCard) -> bool {                                     // | || [C.4] FN_CAN    ||
    CLOSING_VERIFY_SEALED == 1                                                                                       // | || [C.4] CAN_SLD   ||
        && !CLOSING_VERIFY_MODULE_ID.is_empty()                                                                      // | || [C.4] CAN_ID    ||
        && card.error_count == 0                                                                                     // | || [C.4] CAN_ERR   ||
        && card.sealed_ok == 1                                                                                       // | || [C.4] CAN_SF    ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (ClosingVerifyStatus::Await as i8)                                                       // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_closing_verify`] before releasing leaf baton `0x04`.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`ClosingVerifyFlightCard`].
 *
 * # Returns
 * `Ok(CLOSING_VERIFY_BATON_BIT)` (`0x04`) when [`can_commit_closing_verify`] holds.
 *
 * # Errors
 * Returns `Err("E-CLOS-0506")`, `Err("E-CLOS-0504")`, or `Err("E-CLOS-0503")` from
 * [`project_closing_verify_diag_tag`] whenever Commit Law refuses baton release.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); atomic pass-or-reject gate with no partial release.
 *
 * # Diagnostic & DAR Codes
 * - `Ok(0x04)` -> `[Tryte5 246/0xF6 Proceed]` or `[Tryte5 245/0xF5 Await]`.
 * - `Err("E-CLOS-0503")` -> `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]`.
 * - `Err("E-CLOS-0504")` -> `[E-CLOS-0504 | Tryte5 244/0xF4 Rollback]`.
 * - `Err("E-CLOS-0506")` -> `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_closing_verify_baton(                                                                            // | || [C.4] FN_CMT    ||
    card: &ClosingVerifyFlightCard,                                                                                  // | || [C.4] FN_CMT1   ||
) -> Result<u32, &'static str> {                                                                                     // | || [C.4] FN_CMT2   ||
    if !can_commit_closing_verify(card) { return Err(project_closing_verify_diag_tag(card)); }                       // | || [C.4] CMT_CHK   ||
    Ok(CLOSING_VERIFY_BATON_BIT)                                                                                   // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to Block 1 ruler.      | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.lib | archetype=operational | lifecycle=fn_exec | flight_card=true         | || [C.4] CONTRACT  ||
// || | @closing_contract+ readiness_probe=true | module_id=true | t4_state=+1:PROCEED | t4_positions=4                 | || [C.4] CONTRACT+ ||
// || | @closing_contract+ double_rail=true | triple_rail=true | proof_bound=true | commit_mode=pass_on                 | || [C.4] CONTR_3   ||
// || | @closing_contract+ witness_states=4 | third_key=true | zero_heap=true | no_leak=true | audience=tri             | || [C.4] CONTR_4   ||
// || | @closing_contract+ schema_tier=standard | subsections=4 | groups=4                                              | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms Block 5 verification grades honestly and traps leaks before shipping.         : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `closing_verify_flight_card`, `CLOSING_VERIFY_SEALED = 1` & `0x04`     : || [C.5] INTERMED  ||
// ||   :   commit gate closing localized `[B5:C.n]` `DarRepairTicket` verification cleanly for `closing/mod.rs`.       : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Rung-6E (`0x04`) closing port bridging 12B/16B C-ABI PODs     : || [C.5] ENGINE    ||
// ||   :   into `closing/mod.rs` with O(1) `CLOSING_VERIFY_SEALED == 1` & ALGO-02 V2 3rd key witness.                  : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : +1:STANDARD Block 5 verified; leaf baton 0x04 released.                    : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Clean 0:MINIMAL or -1:OUTDATED rests calmly at 0:AWAIT.                    : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Hard error localized via [B5:C.n] DAR tickets E-CLOS-0503/0504.            : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken ABI caliper or self-audit E-CLOS-0506 locks leaf closed.            : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Matthew 27:10 (open:WEB) [C99.90[0-0--]]                                                 : || [C.5] 3RD_KEY   ||
// ||   :   "and they gave them for the potter's field, as the Lord commanded me."                                      : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+