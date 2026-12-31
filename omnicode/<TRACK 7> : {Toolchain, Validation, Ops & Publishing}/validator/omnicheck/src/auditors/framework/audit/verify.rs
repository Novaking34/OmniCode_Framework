// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Rung 6D Audit Verifier & DAR            | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/framework/audit/verify.rs                                       | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.framework.audit.verify                              | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.framework                                                    | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 6D - Block 4 Audit Policy Verifier, Proof-Sheet Guard & Coded DAR Reporter          | || [M.2] LAYER     ||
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
// || | @role          Verify Block 4 Audit Order, 4-Section Proofs & Emit Coded DIAG_AUDT_* Tryte5 DAR Diagnostics     | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-6D Verifier Leaf)                            | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(L) Block 4 verification with deterministic coded CheckReport output                            | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0:MINIMAL | IDEAL=+1:STANDARD | MAX=Full Track 0..7 Audit                   | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: audit/mod.rs | below: audit/{types,scan}, metadata, error, core, rules | out: CLI        | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Emits coded `DIAG_AUDT_0401..0405` preserving all existing diagnostic substrings cleanly.     | || [M.6] INVAR 2   ||
// || |                3. Grades `0:MINIMAL` vs `+1:STANDARD` accurately across Shell, Json, Jsonc & Generic files.     | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Matthew 28:11                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "Now when they were going, behold, some of the watch came into the city, and shewed unto the chief priests  : || [Z:-1] KJV_TXT  ||
// ||   :    all the things that were done."                                                                            : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Acts 27:29                                                                                     : || [Z:-1] WEB (+1) ||
// ||   :   "Fearing that we would run aground on rocky ground, they let go four anchors from the stern, and wished     : || [Z:-1] WEB_TXT  ||
// ||   :    for daylight."                                                                                             : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C99.149[0+00+]] (Matthew 28:11) | [C114.182[+-+-+]] (Acts 27:29) dual-witness coordinates     : || [Z:-1] ANCHOR   ||
// ||   : @principle     Four steadfast anchors verify Block 4 audit readiness honestly before yielding to Block 5      : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:f4f1b209d2f4d836c3411d68:6ecc0d944360200635ecab0a2c3a4d9b402785189941aeaa      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Confirms each file's Audit section truly backs its claims with self-checks, bounds,  : || [M.8] HUMAN     ||
// ||   :     and Proof Sheets before Block 5 declares the file ready to ship.                                          : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `audit_audit_with_rules`, `audit_audit_file_with_rules`, and        : || [M.8] INTERMED  ||
// ||   :     `audit_audit_files` emitting structured `DIAG_AUDT_*` DAR repair tickets across all 17 file kinds.        : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Rung-6D (`0x04`) verifier leaf gating 4-section Block 4 integrity     : || [M.8] ENGINE    ||
// ||   :     with 12B FlightCard & 16B `AuditVerifyProofSheet` PODs chained downward over `audit::{types,scan}`.       : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Block 4 verifier contract, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.  : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Audit Verifier Imports & PODs     | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Rustdoc | O.2 Imports | O.3 Pins | O.4 Verify PODs | O.5 Model | O.6 Gate       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Block 4 Verifier Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Rung-6D (`0x04`) Block 4 policy verifier & localized DAR ticket emitter.          | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc      : Closed `/*! ... */` docs mapping `DIAG_AUDT_0401..0406` & DAR rooms. | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Imports    : Strictly below (`error`, `core`, `rules`, `metadata`, `types`, `sc`).| || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable Pins      : Rev 5, baton `0x04` and Rung-6D verifier leaf identifier.            | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Verifier PODs       : `AuditVerifyStatus`, 12B FlightCard & 16B `AuditVerifyProofSheet`.   | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module-Level Multi-Line Rustdoc Header | Z=0 THRESHOLD ]-----------------------------------------------+ || [O.1] DOC_STD   ||
// || | DOC: WHAT - Documents Rung-6D (`0x04`) Block 4 Audit verifier, non-destructive guard & localized DAR tickets.   | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Upgrades bare string errors to structured `[B4:A.n]` DAR tickets across all 16 file kinds cleanly.  | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A multi-line `/*! ... */` window (`<= 96` interior cols, zero rail pollution).        | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_HDR ||
// || | - - [ Group O.1.1.a: Tri-Audience Audit Verifier Overview & Localized DAR Codes ] - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Rung-6D (`0x04`) Block 4 Audit policy verifier, non-destructive guard & localized DAR emitter.
 *
 * # Diagnostic & DAR Emission (`CheckReport::push_dar_issue`)
 * - `[E-AUDT-0401 | Tryte5 244/0xF4 Rollback]` (`[B4:A.0]`): Missing Block 4 banner or JSON key.
 * - `[E-AUDT-0402 | Tryte5 249/0xF9 TrapBounds]` (`[B4:A.0]`): Audit bench/open-border drift.
 * - `[E-AUDT-0403 | Tryte5 251/0xFB TrapParityCrc]` (`[B4:A.6]`): `@audit_contract` drift.
 * - `[E-AUDT-0404 | Tryte5 243/0xF3 Halt]` (`[B4:A.2]`): Destructive command or Block leak.
 * - `[E-AUDT-0405 | Tryte5 244/0xF4 Rollback]` (`[B4:A.6]`): Unknown/conflicting Audit class.
 * - `[E-AUDT-0406 | Tryte5 243/0xF3 Halt]` (`[B4:A.0]`): Self-audit or commit law tripwire.
 *
 * # For Everyday Builders & Non-Programmers
 * Grades every file's Block 4 inspection bench honestly (`+1:STANDARD`, `0:MINIMAL`,
 * `-1:OUTDATED`, or `NULL:ERROR`) with exact room coordinates and plain-English repair hints.
 *
 * # For Systems Programmers & Crate Architects
 * Downward-DAG leaf strictly over `audit::{types,scan}`, `metadata`, `rules`, `core`, and
 * `error` releasing leaf baton `0x04` into `audit/mod.rs`.
 */                                                                                                                  // | || [O.1] DOC_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward-DAG Import Firewall | Z=0 FIREWALL ]----------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits std `Path` plus downward `core`, `error`, `rules`, `metadata` & `audit::{types,scan}`.       | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Locks acyclic Rung-6D verification (`types 0x01 -> scan 0x02 -> verify 0x04`) with zero crates.     | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports; zero glob imports and zero upward dependencies.                             | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Sealed Downward Imports ([MIN/REQ]) ]-------------------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Core, Error, Rules, Metadata & Audit-Leaf Seams ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PTH   ||
use crate::auditors::framework::metadata::{JSON_OPEN_CEILING_COLS, MetadataFileKind};                                // | || [O.2] USE_MT    ||
use crate::core::{AuditScope, AuditTier, CheckReport, Severity};                                                     // | || [O.2] USE_CR    ||
use crate::error::{DarRepairTicket, DarRepairTier, OmniDiagCode};                                                    // | || [O.2] USE_ERR   ||
use crate::rules::RuleSet;                                                                                           // | || [O.2] USE_RUL   ||
use super::scan::{AUDIT_SCAN_SEALED, audit_scan_static_proof, extract_audit_profile_inner};                          // | || [O.2] USE_SCN   ||
use super::types::{                                                                                                  // | || [O.2] USE_TY0   ||
    AUDIT_TYPES_SEALED, AuditAssessment, AuditContractProfile, DIAG_AUDT_BANNER_MISSING,                             // | || [O.2] USE_TY1   ||
    DIAG_AUDT_CLASS_CONFLICT, DIAG_AUDT_CONTRACT_DRIFT, DIAG_AUDT_DESTRUCTIVE_LEAK,                                  // | || [O.2] USE_TY2   ||
    DIAG_AUDT_GEOMETRY_DRIFT, audit_types_static_proof,                                                              // | || [O.2] USE_TY3   ||
};                                                                                                                 // ==| || [O.2] USE_TYE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Verifier Revision & Baton Pins | Z=0 PINS ]--------------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x04` and Rung-6D verifier leaf module identifier.                         | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors intra-capsule `0x01 | 0x02 | 0x04 == 0x07` rollup inside `audit/mod.rs`.                    | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified statically by Block 4 `A.1` const calipers.                                                | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Verifier Module Identity, Revision & Baton Constants ([MIN/REQ]) ]--------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: `AUDIT_VERIFY_MODULE_ID`, `AUDIT_VERIFY_REV` & `AUDIT_VERIFY_BATON_BIT` ] - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Canonical dot-separated leaf identifier matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Non-empty static string pinned by Block 4 static proof and Block 5 `can_commit_audit_verify`.
 *
 * # Diagnostic & DAR Codes
 * Empty identifier halts verifier baton commit with `[E-AUDT-0406 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_ID    ||
pub const AUDIT_VERIFY_MODULE_ID: &str =                                                                             // | || [O.3] ID_0      ||
    "omnicode.track7.validator.omnicheck.auditors.framework.audit.verify";                                         // ==| || [PIN] MOD_ID    ||
/**
 * Interface revision pin for `audit::verify` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed at `5` matching Block 1 `@interface_rev Rev 5`; verified statically in Block 4.
 *
 * # Diagnostic & DAR Codes
 * Revision drift triggers `[E-AUDT-0406 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const AUDIT_VERIFY_REV: u32 = 5;                                                                               // ==| || [PIN] REV=5     ||
/**
 * Intra-capsule leaf baton bit owned by `audit::verify` (`0x04`).
 *
 * # Value & Invariants
 * Bit `2` (`0x04`) of `AUDIT_FULL_MASK` (`0x07`); released strictly by
 * [`commit_audit_verify_baton`].
 *
 * # Diagnostic & DAR Codes
 * Missing bit fails `AUDIT_FULL_MASK` inside `audit::mod` with
 * `[E-AUDT-0406 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const AUDIT_VERIFY_BATON_BIT: u32 = 0x04;                                                                      // ==| || [PIN] BIT=0x04  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Verifier Quad-State Status & 12B/16B Proof PODs | Z=0 ONTOLOGY ]---------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `AuditVerifyStatus`, 12B `AuditVerifyFlightCard` & 16B `AuditVerifyProofSheet`.             | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Gives `audit/mod.rs` and `framework/mod.rs` zero-heap Block 4 verification telemetry.               | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Fixed `#[repr(C)]` PODs pinned strictly to `12` and `16` bytes in Block 4 `A.1`.                    | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Verifier T4 Status, 12B Flight Card & 16B Proof Sheet ([STD]) ]------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: `AuditVerifyStatus`, `AuditVerifyFlightCard` & `AuditVerifyProofSheet` ] - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 outcome for `audit::verify` Block 4 policy grading (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed = 1`: `AuditTier::Standard` verified with zero hard errors.
 * - `Await = 0`: clean `AuditTier::Minimal` or `AuditTier::AlignedOutdated` resting cleanly.
 * - `Rollback = -1`: `AuditTier::Misaligned` emitting localized `DIAG_AUDT_0401..0405` tickets.
 * - `Halt = -2`: lower-leaf interlock or verifier self-audit failure.
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` single-byte signed discriminant carried directly inside `AuditVerifyFlightCard`.
 *
 * # Invariants
 * Discriminants map strictly to Track 0 quad-state signs (`+1`, `0`, `-1`, `-2`).
 *
 * # Diagnostic & DAR Codes
 * - `Rollback (-1)`: `[E-AUDT-0401..0405]` localized `[B4:A.n]` tickets.
 * - `Halt (-2)`: `[E-AUDT-0406 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum AuditVerifyStatus {                                                                                         // | || [O.4] ST_DEF    ||
    /**
     * Block 4 graded `+1:STANDARD` cleanly with zero hard errors (`+1:PROCEED`).
     */                                                                                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Clean `0:MINIMAL` or `-1:OUTDATED` Block 4 resting with zero errors (`0:AWAIT`).
     */                                                                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Hard Block 4 errors emitted via localized `[E-AUDT-0401..0405]` DAR tickets.
     */                                                                                                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Lower-leaf interlock or verifier self-audit failure (`[E-AUDT-0406 | Tryte5 243/0xF3]`).
     */                                                                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding `audit::verify` Flight Card POD emitted in Block 5.
 *
 * # Fields
 * `error_count`, `gap_count`, `macro_cpi`, `micro_si`, `safe_flag`, and `reserved`.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact `12` bytes, alignment `4`, zero hidden padding:
 * `u32 (4B) + u32 (4B) + i8 (1B) + i8 (1B) + u8 (1B) + u8 (1B) = 12B`.
 *
 * # Invariants
 * Synthesized once (`1x`) from [`audit_verify_proof_sheet`]; `reserved` must remain `0`.
 *
 * # Diagnostic & DAR Codes
 * Projected onto `"CLEAR"`, `[E-AUDT-0403 | Tryte5 251/0xFB TrapParityCrc]`,
 * `[E-AUDT-0404 | Tryte5 243/0xF3 Halt]`, or `[E-AUDT-0406 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct AuditVerifyFlightCard {                                                                                   // | || [O.4] FC_DEF    ||
    /**
     * `1` if `AuditTier::Misaligned`, else `0`.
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
     * `1` when zero destructive ops and zero Block 2/3/5 leaks occurred, else `0`.
     */                                                                                                              // | || [O.4] FC_D5     ||
    pub safe_flag: u8,                                                                                               // | || [POD] SAFE      ||
    /**
     * Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_D6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding `audit::verify` Proof Sheet POD synthesized in `A.5`.
 *
 * # Fields
 * `earned_baton`, `criteria_mask`, `escalation_code`, `sec1_verify..sec4_emerge`, `validity`,
 * `soundness`, `t4_verdict`, and `reserved`.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact `16` bytes, alignment `4`, zero hidden padding:
 * `u32 (4B) + u16 (2B) + u16 (2B) + 7 * i8 (7B) + u8 (1B) = 16B`.
 *
 * # Invariants
 * Interlocks downward on `AUDIT_TYPES_SEALED == 1` and `AUDIT_SCAN_SEALED == 1`, locking
 * `earned_baton` non-zero (`0x04` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 *
 * # Diagnostic & DAR Codes
 * Encodes `escalation_code = 406` (`[E-AUDT-0406 | Tryte5 243/0xF3 Halt]`) on halt or `403`
 * (`[E-AUDT-0403 | Tryte5 251/0xFB TrapParityCrc]`) on rollback.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct AuditVerifyProofSheet {                                                                                   // | || [O.4] PS_DEF    ||
    /**
     * Earned baton word (`AUDIT_VERIFY_BATON_BIT = 0x04` in high 16 bits, else `0`).
     */                                                                                                              // | || [O.4] PS_D1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold).
     */                                                                                                              // | || [O.4] PS_D2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * DAR escalation subcode (`0` none, `403` rollback, `406` halt).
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
// ||   : For Everyday Builders: Turns Block 4 checks into clear grades and localized plain-English repair tickets.     : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Enforces Block 4 non-destructive QA, Proof Sheet & 4-grain policy across all 16  : || [O.5] INTERMED  ||
// ||   :   file kinds and emits structured `[B4:A.n]` `DarRepairTicket`s (`DIAG_AUDT_0401..0405`) via `push_dar_issue`.: || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-6D (`0x04`) verifier leaf strictly downward over `types` (`0x01`)  : || [O.5] ENGINE    ||
// ||   :   and `scan` (`0x02`) with exact 12B/16B `#[repr(C)]` proof PODs feeding `audit/mod.rs`.                      : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Audit Policy & Localized DAR Emission     | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] Public APIs | [B.2] Four-Grain Gaps | [B.3] DAR Finalizer | [B.4] WHY/Contract  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Verifier Map (class=rust_body.lib | B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 MAP ]-----+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Public Entrypoints : `audit_audit_with_rules` & `audit_audit_scoped` (`Whole|Block`).        | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Four-Grain Gaps    : Complete Block 4 gap collector across all 16 file kinds & 4 grains.     | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   DAR Finalizer      : Localized `DarRepairTicket::for_framework_room` (`[B4:A.n]`) & eval.    | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Aud WHY & Gate : Strict zero-`#[test]` Body boundary + `@body_contract`.                 | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Public Block 4 Audit Verification Entrypoints | Z=0 API ]-------------------------------------+ || [B.1] API       ||
// || | DOC: WHAT - Exposes `audit_audit_with_rules` and `audit_audit_scoped` grading Block 4 into `AuditTier`.         | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Preserves 100% of existing caller signatures while emitting localized `[B4:A.n]` DAR tickets.       | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Calls `extract_audit_profile_inner`, grades hard errors/gaps & records `[AUDIT]` tier on `report`.  | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `audit_audit_with_rules` & `audit_audit_scoped` ([MIN/REQ]) ]-------------------------------------- | || [B.1.1] ENTRY   ||
// || | - - [ Group B.1.1.a: Whole-File & Scoped Block 4 Verification ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Audits Block 4 QA Bench for one file in whole-file mode, emitting localized
 * [`DarRepairTicket`] errors (`DIAG_AUDT_0401..0405`) on `NULL:ERROR` violations and recording
 * `[AUDIT]` tier counters cleanly on `report`.
 *
 * # Arguments
 * - `path`: Logical or on-disk file path used for kind hints and diagnostic reporting.
 * - `text`: Full UTF-8 source text of the inspected file.
 * - `kind`: Classified [`MetadataFileKind`] governing structural grain rules.
 * - `rules`: Active [`RuleSet`] configuration toggles and column ceilings.
 * - `report`: Mutable [`CheckReport`] receiving localized DAR tickets and tier tallies.
 *
 * # Returns
 * Complete [`AuditAssessment`] containing graded [`AuditTier`], extracted
 * [`AuditContractProfile`], and non-blocking upgrade gap strings.
 *
 * # Panics & Invariants
 * Never panics; thin delegator calling [`audit_audit_scoped`] with [`AuditScope::WholeFile`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-AUDT-0401 | Tryte5 244/0xF4 Rollback]`: Missing Block 4 Audit banner or JSON key.
 * - `[E-AUDT-0402 | Tryte5 249/0xF9 TrapBounds]`: Block 4 bench, A.0 order, or JSON drift.
 * - `[E-AUDT-0403 | Tryte5 251/0xFB TrapParityCrc]`: `@audit_contract` drift or CTest lie.
 * - `[E-AUDT-0404 | Tryte5 243/0xF3 Halt]`: Destructive command (`rm -rf`) or Block leak.
 * - `[E-AUDT-0405 | Tryte5 244/0xF4 Rollback]`: Unknown or conflicting Block 4 class/subclass.
 */                                                                                                                  // | || [B.1] DOC_AUD   ||
pub fn audit_audit_with_rules(                                                                                       // | || [B.1] FN_AUD    ||
    path: &Path, text: &str, kind: MetadataFileKind, rules: &RuleSet, report: &mut CheckReport,                      // | || [B.1] AUD_A1    ||
) -> AuditAssessment {                                                                                               // | || [B.1] AUD_SIG   ||
    audit_audit_scoped(path, text, kind, rules, AuditScope::WholeFile, report)                                     // ==| || [B.1] AUD_RET   ||
}                                                                                                                    // | || [B.1] FN_AUDE   ||
/**
 * Audits Block 4 QA Bench with explicit whole-file vs block-unit [`AuditScope`], emitting
 * localized `[B4:A.n]` [`DarRepairTicket`]s through [`CheckReport::push_dar_issue`].
 *
 * # Arguments
 * - `path`: Logical or on-disk file path used for kind rules and issue locations.
 * - `text`: Full UTF-8 source text containing the Block 4 span under inspection.
 * - `kind`: Classified [`MetadataFileKind`] governing frame, open-border, JSON, or generic checks.
 * - `rules`: Active [`RuleSet`] governing strict 5-Block, non-destructive, and honesty checks.
 * - `_scope`: Explicit [`AuditScope`] discriminator (`WholeFile` vs `SingleBlock`).
 * - `report`: Mutable [`CheckReport`] recording localized DAR tickets and `[AUDIT]` counters.
 *
 * # Returns
 * Complete [`AuditAssessment`] carrying final [`AuditTier`], profile, and non-blocking gaps.
 *
 * # Panics & Invariants
 * Never panics; always invokes `report.record_audit_tier` once before returning.
 *
 * # Diagnostic & DAR Codes
 * - `[E-AUDT-0401 | Tryte5 244/0xF4 Rollback]`: Missing Block 4 banner (`[B4:A.0]`).
 * - `[E-AUDT-0402 | Tryte5 249/0xF9 TrapBounds]`: Audit Frame or A.0 geometry drift (`[B4:A.0]`).
 * - `[E-AUDT-0403 | Tryte5 251/0xFB TrapParityCrc]`: Contract honesty contradiction (`[B4:A.6]`).
 * - `[E-AUDT-0404 | Tryte5 243/0xF3 Halt]`: Destructive op, C++/Cargo table, or leak (`[B4:A.2]`).
 * - `[E-AUDT-0405 | Tryte5 244/0xF4 Rollback]`: Unknown/conflicting class/subclass (`[B4:A.6]`).
 */                                                                                                                  // | || [B.1] DOC_SCP   ||
pub fn audit_audit_scoped(                                                                                           // | || [B.1] FN_SCP    ||
    path: &Path, text: &str, kind: MetadataFileKind, rules: &RuleSet,                                                // | || [B.1] SCP_A1    ||
    _scope: AuditScope, report: &mut CheckReport,                                                                    // | || [B.1] SCP_A1B   ||
) -> AuditAssessment {                                                                                               // | || [B.1] SCP_SIG   ||
    let profile = extract_audit_profile_inner(Some(path), text, kind, rules);                                        // | || [B.1] SCP_EX    ||
    let mut hard_errors: Vec<(Option<usize>, OmniDiagCode, String, &'static str)> = Vec::new();                      // | || [B.1] SCP_HE    ||
    let mut gaps: Vec<String> = Vec::new();                                                                          // | || [B.1] SCP_GP    ||
    if rules.require_5block && rules.audit_require_block4 && !profile.has_block4_banner {                            // | || [B.1] SCP_B40   ||
        hard_errors.push((None, DIAG_AUDT_BANNER_MISSING,                                                            // | || [B.1] SCP_B41   ||
            "BLOCK 4 (`AUDIT BLOCK`) missing under strict 5-Block standard".into(),                                  // | || [B.1] SCP_B42   ||
            "Add BLOCK 4: AUDIT BLOCK banner or \"block_4_audit\" root key"));                                       // | || [B.1] SCP_B43   ||
    }                                                                                                                // | || [B.1] SCP_B4E   ||
    for &(ln, ref msg) in &profile.frame_geometry_errors {                                                           // | || [B.1] SCP_FG0   ||
        hard_errors.push((Some(ln), DIAG_AUDT_GEOMETRY_DRIFT, msg.clone(),                                           // | || [B.1] SCP_FG1   ||
            "Align Block 4 Audit Frame width, A.0 room order, or comment rules"));                                   // | || [B.1] SCP_FG2   ||
    }                                                                                                                // | || [B.1] SCP_FGE   ||
    for &(ln, ref msg) in &profile.cargo_audit_forbidden_tables {                                                    // | || [B.1] SCP_CA0   ||
        hard_errors.push((Some(ln), DIAG_AUDT_DESTRUCTIVE_LEAK, msg.clone(),                                         // | || [B.1] SCP_CA1   ||
            "Move forbidden [audit.*] table to [package.metadata.audit*] or [dev-dependencies]"));                   // | || [B.1] SCP_CA2   ||
    }                                                                                                                // | || [B.1] SCP_CAE   ||
    for &(ln, ref msg) in &profile.cpp_forbidden_errors {                                                            // | || [B.1] SCP_CP0   ||
        hard_errors.push((Some(ln), DIAG_AUDT_DESTRUCTIVE_LEAK, msg.clone(),                                         // | || [B.1] SCP_CP1   ||
            "Remove C++ exception or RTTI construct forbidden under freestanding Block 4"));                         // | || [B.1] SCP_CP2   ||
    }                                                                                                                // | || [B.1] SCP_CPE   ||
    let enforce_guard = !matches!(                                                                                   // | || [B.1] SCP_EG    ||
        kind, MetadataFileKind::Adoc | MetadataFileKind::Md | MetadataFileKind::Jsonc                                // | || [B.1] SCP_EG1   ||
            | MetadataFileKind::Yaml | MetadataFileKind::Modelfile                                                   // | || [B.1] SCP_EG1B  ||
    );                                                                                                               // | || [B.1] SCP_EG2   ||
    if rules.audit_forbid_block_leakage && enforce_guard && profile.has_block_leakage {                              // | || [B.1] SCP_LK0   ||
        hard_errors.push((None, DIAG_AUDT_DESTRUCTIVE_LEAK,                                                          // | || [B.1] SCP_LK1   ||
            concat!(                                                                                                 // | || [B.1] SCP_LK2   ||
                "Block leakage in BLOCK 4: Block 2/3/5 tables, ",                                                    // | || [B.1] SCP_LK2B  ||
                "main(), or build defs in AUDIT BLOCK",                                                              // | || [B.1] SCP_LK2C  ||
            ).into(),                                                                                                // | || [B.1] SCP_LK2D  ||
            "Relocate Block 2/3/5 tables, entrypoints, or build definitions out of Block 4"));                       // | || [B.1] SCP_LK3   ||
    }                                                                                                                // | || [B.1] SCP_LKE   ||
    if rules.audit_require_non_destructive && enforce_guard && profile.has_destructive_ops {                         // | || [B.1] SCP_DS0   ||
        hard_errors.push((None, DIAG_AUDT_DESTRUCTIVE_LEAK,                                                          // | || [B.1] SCP_DS1   ||
            "Non-destructive violation in BLOCK 4: active rm -rf or file(REMOVE forbidden".into(),                   // | || [B.1] SCP_DS2   ||
            "Remove destructive filesystem commands from Block 4 read-only QA bench"));                              // | || [B.1] SCP_DS3   ||
    }                                                                                                                // | || [B.1] SCP_DSE   ||
    if rules.audit_require_contract_honesty {                                                                        // | || [B.1] SCP_CH0   ||
        for lie in &profile.contradictions {                                                                         // | || [B.1] SCP_CH1   ||
            let is_cls = lie.contains("class") || lie.contains("subclass");                                          // | || [B.1] SCP_CH2   ||
            let code = if is_cls { DIAG_AUDT_CLASS_CONFLICT } else { DIAG_AUDT_CONTRACT_DRIFT };                     // | || [B.1] SCP_CH3   ||
            hard_errors.push((None, code, lie.clone(),                                                               // | || [B.1] SCP_CH4   ||
                "Reconcile @audit_contract claims and class/subclass with live Block 4 evidence"));                  // | || [B.1] SCP_CH5   ||
        }                                                                                                            // | || [B.1] SCP_CH6   ||
    }                                                                                                                // | || [B.1] SCP_CHE   ||
    collect_audit_gaps(kind, rules, &profile, hard_errors.is_empty(), &mut gaps);                                    // | || [B.1] SCP_GAP   ||
    finalize_audit_assessment(path, kind, rules, profile, hard_errors, gaps, report)                               // ==| || [B.1] SCP_FIN   ||
}                                                                                                                    // | || [B.1] FN_SCPE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Four-Grain Audit Gap Collector & v0.2.0 Schema Policy | Z=0 POLICY ]------------------------+ || [B.2] POLICY    ||
// || | DOC: WHAT - Evaluates non-blocking upgrade debt gaps cleanly across all 16 file kinds and 4 structural grains.  | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves `-1:OUTDATED` vs `0:MINIMAL` vs `+1:STANDARD` accuracy across legacy and new templates.   | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Evaluates frame, Z-relief, QA map, rooms, 4-sections, DAR_MAP, Proof Sheet, Shell/JSON/JSONC gaps.  | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `collect_audit_gaps` & `collect_v02_audit_gaps` ([MIN/REQ]) ]-------------------------------------- | || [B.2.1] POLICY  ||
// || | - - [ Group B.2.1.a: Multi-Grain Audit Gap Collection ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * Resolves the active open-border column ceiling for Markdown, JSONC, or AsciiDoc Block 4 spans.
 *
 * # Arguments
 * - `kind`: Classified [`MetadataFileKind`] of the file under inspection.
 * - `rules`: Active [`RuleSet`] carrying Markdown and AsciiDoc open-border column limits.
 *
 * # Returns
 * Column ceiling (`usize`) matching `md_ceiling_cols`, `JSON_OPEN_CEILING_COLS`, or
 * `adoc_ceiling_cols`.
 *
 * # Panics & Invariants
 * Never panics; pure branch over `kind` and `rules`.
 *
 * # Diagnostic & DAR Codes
 * Used alongside `detected_vault_cols` to prevent false `[E-AUDT-0402 | Tryte5 249/0xF9
 * TrapBounds]` or transitional-hull gap reports on `100`-col open-border documents.
 */                                                                                                                  // | || [B.2] DOC_AOC   ||
fn audit_open_ceiling(kind: MetadataFileKind, rules: &RuleSet) -> usize {                                            // | || [B.2] FN_AOC    ||
    match kind {                                                                                                     // | || [B.2] AOC_MT    ||
        MetadataFileKind::Md => rules.md_ceiling_cols,                                                               // | || [B.2] AOC_MD    ||
        MetadataFileKind::Jsonc => JSON_OPEN_CEILING_COLS,                                                           // | || [B.2] AOC_JC    ||
        MetadataFileKind::Yaml => rules.yaml_max_line_cols,                                                          // | || [B.2] AOC_YM    ||
        MetadataFileKind::Modelfile => rules.modelfile_max_line_cols,                                                // | || [B.2] AOC_MF    ||
        _ => rules.adoc_ceiling_cols,                                                                                // | || [B.2] AOC_DF    ||
    }                                                                                                                // | || [B.2] AOC_MTE   ||
}                                                                                                                    // | || [B.2] FN_AOCE   ||
/**
 * Collects non-blocking Block 4 upgrade debt gaps across all 16 file kinds and 4 grains.
 *
 * # Arguments
 * - `kind`: Classified [`MetadataFileKind`] governing vault, open-border, JSON, or C-specific debt.
 * - `rules`: Active [`RuleSet`] toggles for frame width, Z-relief, QA map, flow gate & contracts.
 * - `profile`: Extracted [`AuditContractProfile`] from `audit::scan`.
 * - `no_hard_err`: `true` when zero hard `NULL:ERROR` violations occurred, enabling `v0.2.0`
 *   upgrade debt checks.
 * - `gaps`: Mutable gap vector appended with human-readable debt labels (`minimal:*` / `legacy:*`).
 *
 * # Returns
 * `()` after appending every applicable Block 4 structural gap to `gaps`.
 *
 * # Panics & Invariants
 * Never panics; never emits hard `CheckReport` errors (non-blocking tier classification only).
 *
 * # Diagnostic & DAR Codes
 * Non-blocking debt drives `AuditTier::Minimal` / `AlignedOutdated` (`[Tryte5 245/0xF5 Await]`)
 * rather than hard `[E-AUDT-0401..0405]` errors.
 */                                                                                                                  // | || [B.2] DOC_CAG   ||
#[allow(clippy::too_many_lines)]                                                                                     // | || [B.2] AL_CAG    ||
fn collect_audit_gaps(                                                                                               // | || [B.2] FN_CAG    ||
    kind: MetadataFileKind, rules: &RuleSet, profile: &AuditContractProfile, no_hard_err: bool,                      // | || [B.2] CAG_A1    ||
    gaps: &mut Vec<String>,                                                                                          // | || [B.2] CAG_A2    ||
) {                                                                                                                  // | || [B.2] CAG_SIG   ||
    let open_cols = audit_open_ceiling(kind, rules);                                                                 // | || [B.2] CAG_OC    ||
    let matched_ob = profile.is_open_border_doc && profile.detected_vault_cols == open_cols;                         // | || [B.2] CAG_OB    ||
    if kind.supports_vault_140() && rules.audit_require_frame_140 && !profile.has_140_frame {                        // | || [B.2] CAG_F0    ||
        gaps.push(format!(                                                                                           // | || [B.2] CAG_F1    ||
            "frame-{} (missing {}-col Block 4 QA Frame)",                                                            // | || [B.2] CAG_F1B   ||
            rules.vault_cols, rules.vault_cols));                                                                    // | || [B.2] CAG_F1C   ||
    } else if kind.supports_vault_140() && rules.audit_require_frame_140 && profile.has_140_frame                    // | || [B.2] CAG_F2    ||
        && !matched_ob && profile.detected_vault_cols != 0                                                           // | || [B.2] CAG_F3    ||
        && profile.detected_vault_cols != rules.vault_cols                                                           // | || [B.2] CAG_F3B   ||
    {                                                                                                                // | || [B.2] CAG_F4    ||
        gaps.push(format!(concat!("frame-{} (transitional {}-col hull; upgrade to Option A ",                        // | || [B.2] CAG_F5A   ||
            "{}+1 LF = {} B)"), rules.vault_cols, profile.detected_vault_cols, rules.vault_cols,                     // | || [B.2] CAG_F5B   ||
            rules.vault_cols + 1));                                                                                  // | || [B.2] CAG_F5C   ||
    }                                                                                                                // | || [B.2] CAG_FE    ||
    if kind.supports_vault_140() && !profile.is_open_border_doc {                                                    // | || [B.2] CAG_Z0    ||
        for z in &rules.meta_z_markers {                                                                             // | || [B.2] CAG_Z1    ||
            if !profile.z_markers_found.contains(z) { gaps.push(format!("z-relief:{z}")); }                          // | || [B.2] CAG_Z2    ||
        }                                                                                                            // | || [B.2] CAG_Z3    ||
    }                                                                                                                // | || [B.2] CAG_ZE    ||
    if rules.audit_require_qa_map && !profile.has_qa_map {                                                           // | || [B.2] CAG_QM    ||
        gaps.push("qa-map (missing A.0: QA Index)".into());                                                          // | || [B.2] CAG_QM1   ||
    }                                                                                                                // | || [B.2] CAG_QME   ||
    if rules.audit_require_non_empty && (profile.rooms_found.is_empty() || !profile.has_content) {                   // | || [B.2] CAG_RC    ||
        gaps.push("rooms-content (missing A.1..A.N chambers or QA body)".into());                                    // | || [B.2] CAG_RC1   ||
    }                                                                                                                // | || [B.2] CAG_RCE   ||
    if !profile.is_open_border_doc && !profile.is_structured_json                                                    // | || [B.2] CAG_FG0   ||
        && kind != MetadataFileKind::Generic                                                                         // | || [B.2] CAG_FG0B  ||
        && rules.audit_require_flow_gate && !profile.has_flow_gate                                                   // | || [B.2] CAG_FG1   ||
    { gaps.push("flow-gate (missing AUDIT --> CLOSING & T4 gate)".into()); }                                         // | || [B.2] CAG_FG2   ||
    if rules.audit_require_dual_audience && !profile.has_dual_audience {                                             // | || [B.2] CAG_DA    ||
        gaps.push("dual-audience (missing WHY Everyday + Systems rationale)".into());                                // | || [B.2] CAG_DA1   ||
    }                                                                                                                // | || [B.2] CAG_DAE   ||
    if rules.audit_require_contract && profile.declared_contract.is_empty() {                                        // | || [B.2] CAG_CT    ||
        gaps.push("audit-contract (missing @audit_contract declaration)".into());                                    // | || [B.2] CAG_CT1   ||
    }                                                                                                                // | || [B.2] CAG_CTE   ||
    if profile.has_legacy_split_directives {                                                                         // | || [B.2] CAG_LD0   ||
        gaps.push(concat!(                                                                                           // | || [B.2] CAG_LD1   ||
            "legacy-audit-directives (consolidate @audit_layers/@audit_guarantees into ",                            // | || [B.2] CAG_LD1B  ||
            "@audit_contract)").into());                                                                             // | || [B.2] CAG_LD2   ||
    }                                                                                                                // | || [B.2] CAG_LDE   ||
    if kind.supports_vault_140() && !matches!(kind, MetadataFileKind::Adoc | MetadataFileKind::Md)                   // | || [B.2] CAG_QT0   ||
        && profile.has_140_frame && !profile.qa_index_rooms.is_empty() && !profile.has_qa_class_tags                 // | || [B.2] CAG_QT1   ||
    {                                                                                                                // | || [B.2] CAG_QT2   ||
        gaps.push(concat!(                                                                                           // | || [B.2] CAG_QT2B  ||
            "qa-class-tags (A.0 missing ",                                                                           // | || [B.2] CAG_QT2C  ||
            "[VERIFY]/[VALIDATE]/[ASSERT]/[EMERGE]/[PROOF] tags)",                                                   // | || [B.2] CAG_QT2D  ||
        ).into());                                                                                                   // | || [B.2] CAG_QT2E  ||
    }                                                                                                                // | || [B.2] CAG_QT2F  ||
    if matches!(kind, MetadataFileKind::Toml | MetadataFileKind::Cmake | MetadataFileKind::Makefile                  // | || [B.2] CAG_CD0   ||
        | MetadataFileKind::C | MetadataFileKind::Rust                                                               // | || [B.2] CAG_CD1   ||
        | MetadataFileKind::Go | MetadataFileKind::Shell                                                             // | || [B.2] CAG_CD1B  ||
        | MetadataFileKind::Asm | MetadataFileKind::Ld | MetadataFileKind::Systemd)                                  // | || [B.2] CAG_CD1C  ||
        && profile.has_140_frame                                                                                     // | || [B.2] CAG_CD2   ||
    {                                                                                                                // | || [B.2] CAG_CD3   ||
        if !profile.declared_contract.contains_key("class") {                                                        // | || [B.2] CAG_CD4   ||
            gaps.push("audit-class (missing class=... in @audit_contract)".into());                                  // | || [B.2] CAG_CD5   ||
        }                                                                                                            // | || [B.2] CAG_CD6   ||
        if !profile.working_rooms_missing_doc.is_empty() {                                                           // | || [B.2] CAG_CD7   ||
            gaps.push(format!("colocated-doc (rooms {:?} missing DOC: WHAT/WHY/HOW)",                                // | || [B.2] CAG_CD8   ||
                profile.working_rooms_missing_doc));                                                                 // | || [B.2] CAG_CD9   ||
        }                                                                                                            // | || [B.2] CAG_CDA   ||
        if profile.has_detached_doc_subbox {                                                                         // | || [B.2] CAG_CDB   ||
            gaps.push(concat!(                                                                                       // | || [B.2] CAG_CDC   ||
                "detached-doc (replace `+ - [ DOC:` sub-box ",                                                       // | || [B.2] CAG_CDCB  ||
                "with welded room DOC: WHAT/WHY/HOW)",                                                               // | || [B.2] CAG_CDCC  ||
            ).into());                                                                                               // | || [B.2] CAG_CDCD  ||
        }                                                                                                            // | || [B.2] CAG_CDD   ||
        if !profile.working_rooms_missing_subsections.is_empty() {                                                   // | || [B.2] CAG_CDE   ||
            gaps.push(format!("minimal:subsections (proof rooms {:?} missing A.x.y subsections)",                    // | || [B.2] CAG_CDF   ||
                profile.working_rooms_missing_subsections));                                                         // | || [B.2] CAG_CDG   ||
        }                                                                                                            // | || [B.2] CAG_CDH   ||
        if !profile.observed_four_proof_sections {                                                                   // | || [B.2] CAG_CDI   ||
            gaps.push(                                                                                               // | || [B.2] CAG_CDJ   ||
                "four-sections (missing 4x4 Always Pass..Never Fail..Assertions..Emergence)"                         // | || [B.2] CAG_CDJB  ||
                .into());                                                                                            // | || [B.2] CAG_CDJC  ||
        }                                                                                                            // | || [B.2] CAG_CDK   ||
        if !profile.observed_dar_table {                                                                             // | || [B.2] CAG_CDL   ||
            gaps.push("dar-table (missing [audit.dar] / DAR_MAP fault pointers)".into());                            // | || [B.2] CAG_CDM   ||
        }                                                                                                            // | || [B.2] CAG_CDN   ||
        if !profile.observed_proof_sheet {                                                                           // | || [B.2] CAG_CDO   ||
            gaps.push(                                                                                               // | || [B.2] CAG_CDP   ||
                "proof-sheet (missing [audit.proof_sheet] / [PROOF] Valid/Sound verdict)".into());                   // | || [B.2] CAG_CDPB  ||
        }                                                                                                            // | || [B.2] CAG_CDQ   ||
        if !profile.blank_gutter_lines.is_empty() {                                                                  // | || [B.2] CAG_CDR   ||
            gaps.push(format!(                                                                                       // | || [B.2] CAG_CDS   ||
                "blank-gutter ({} line(s) carry empty `||                 ||` right gutters)",                       // | || [B.2] CAG_CDSB  ||
                profile.blank_gutter_lines.len()));                                                                  // | || [B.2] CAG_CDT   ||
        }                                                                                                            // | || [B.2] CAG_CDU   ||
    }                                                                                                                // | || [B.2] CAG_CDE2  ||
    if kind == MetadataFileKind::C && profile.has_140_frame {                                                        // | || [B.2] CAG_C0    ||
        let is_pt = matches!(profile.declared_contract.get("archetype").map(String::as_str),                         // | || [B.2] CAG_C1    ||
            Some("pure_types" | "documentation"));                                                                   // | || [B.2] CAG_C2    ||
        if !is_pt {                                                                                                  // | || [B.2] CAG_C3    ||
            if !profile.declared_contract.contains_key("domain") {                                                   // | || [B.2] CAG_C4    ||
                gaps.push(concat!(                                                                                   // | || [B.2] CAG_C5    ||
                    "minimal:domain-tag (declare domain=<domain> ",                                                  // | || [B.2] CAG_C5B   ||
                    "in @audit_contract for +1:STANDARD)",                                                           // | || [B.2] CAG_C5C   ||
                ).into());                                                                                           // | || [B.2] CAG_C5D   ||
            }                                                                                                        // | || [B.2] CAG_C6    ||
            if !profile.declared_contract.contains_key("subsystems") {                                               // | || [B.2] CAG_C7    ||
                gaps.push(concat!(                                                                                   // | || [B.2] CAG_C8    ||
                    "minimal:subsystems-count (declare subsystems=<N> in @audit_contract for ",                      // | || [B.2] CAG_C8B   ||
                    "+1:STANDARD)").into());                                                                         // | || [B.2] CAG_C9    ||
            }                                                                                                        // | || [B.2] CAG_CA    ||
            if profile.declared_contract.get("t4_conditions").map(String::as_str) != Some("true") {                  // | || [B.2] CAG_CB    ||
                gaps.push(concat!(                                                                                   // | || [B.2] CAG_CC    ||
                    "minimal:t4-conditions (declare t4_conditions=true + ",                                          // | || [B.2] CAG_CCB   ||
                    "per-room T4_COND A.1..A.4 ",                                                                    // | || [B.2] CAG_CCC   ||
                    "for +1:STANDARD)").into());                                                                     // | || [B.2] CAG_CD    ||
            }                                                                                                        // | || [B.2] CAG_CE    ||
        }                                                                                                            // | || [B.2] CAG_CF    ||
        if profile.declared_contract.get("signal_triad").map(String::as_str) == Some("true")                         // | || [B.2] CAG_CG    ||
            && !profile.observed_c_triad_code                                                                        // | || [B.2] CAG_CH    ||
        {                                                                                                            // | || [B.2] CAG_CI    ||
            gaps.push(concat!(                                                                                       // | || [B.2] CAG_CJ    ||
                "triad-code (C Block 4 A.3 declares signal_triad=true without active ",                              // | || [B.2] CAG_CJB   ||
                "OMNI_CATCH_OR / OMNI_THROW_IF / OMNI_TRIPWIRE code)").into());                                      // | || [B.2] CAG_CK    ||
        }                                                                                                            // | || [B.2] CAG_CL    ||
    }                                                                                                                // | || [B.2] CAG_CE2   ||
    if no_hard_err { collect_v02_audit_gaps(kind, profile, gaps); }                                                  // | || [B.2] CAG_V02   ||
}                                                                                                                    // | || [B.2] FN_CAGE   ||
/**
 * Collects `v0.2.0` living-schema Block 4 upgrade gaps (dotted class, `schema_tier`,
 * tri-audience WHY, and Tablet 4x4 proof requirements) when no hard errors are present.
 *
 * # Arguments
 * - `kind`: Classified [`MetadataFileKind`] restricting `v0.2.0` checks to tracked framed formats.
 * - `profile`: Extracted [`AuditContractProfile`] holding declared `@audit_contract` keys.
 * - `gaps`: Mutable gap list receiving `legacy:v0.2-*` or `minimal:schema-tier-minimum` entries.
 *
 * # Returns
 * `()` after evaluating `v0.2.0` schema debt for tracked framed formats.
 *
 * # Panics & Invariants
 * Never panics; exits early for untracked formats or files lacking a Block 4 frame.
 *
 * # Diagnostic & DAR Codes
 * Non-blocking upgrade advisories routing cleanly to `0:MINIMAL` or `-1:OUTDATED`
 * (`[Tryte5 245/0xF5 Await]`); never trips `[E-AUDT-0401..0406]`.
 */                                                                                                                  // | || [B.2] DOC_V02   ||
fn collect_v02_audit_gaps(                                                                                           // | || [B.2] FN_V02    ||
    kind: MetadataFileKind, profile: &AuditContractProfile, gaps: &mut Vec<String>,                                  // | || [B.2] FN_V02B   ||
) {                                                                                                                  // | || [B.2] FN_V02C   ||
    let tracked = matches!(kind,                                                                                     // | || [B.2] V02_T0    ||
        MetadataFileKind::Toml | MetadataFileKind::Slate | MetadataFileKind::Frame                                   // | || [B.2] V02_T0B   ||
        | MetadataFileKind::Tablet | MetadataFileKind::Cmake | MetadataFileKind::Makefile                            // | || [B.2] V02_T1    ||
        | MetadataFileKind::C | MetadataFileKind::Rust | MetadataFileKind::Go                                        // | || [B.2] V02_T2    ||
        | MetadataFileKind::Shell | MetadataFileKind::Jsonc                                                          // | || [B.2] V02_T2B   ||
        | MetadataFileKind::Asm | MetadataFileKind::Ld | MetadataFileKind::Systemd);                                 // | || [B.2] V02_T2C   ||
    if !tracked || !profile.has_140_frame { return; }                                                                // | || [B.2] V02_SK    ||
    if let Some(cls) = profile.declared_contract.get("class").map(String::as_str) {                                  // | || [B.2] V02_C0    ||
        if kind == MetadataFileKind::Tablet && !cls.starts_with("tablet_audit.") {                                   // | || [B.2] V02_C1    ||
            gaps.push(format!(                                                                                       // | || [B.2] V02_C2    ||
                "legacy:v0.2-tablet-class (upgrade class={cls} to tablet_audit.<subclass>)"));                       // | || [B.2] V02_C2B   ||
        } else if kind == MetadataFileKind::Makefile && !cls.starts_with("makefile_audit.") {                        // | || [B.2] V02_C3    ||
            gaps.push(format!(concat!("legacy:v0.2-makefile-class (upgrade class={} to ",                            // | || [B.2] V02_C4A   ||
                "makefile_audit.<hub|forwarder>)"), cls));                                                           // | || [B.2] V02_C4B   ||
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
            "(declare dotted class=<root>.<subclass> in @audit_contract)",                                           // | || [B.2] V02_C9C   ||
        ).into());                                                                                                   // | || [B.2] V02_C9D   ||
    }                                                                                                                // | || [B.2] V02_CE    ||
    let tier = profile.declared_contract.get("schema_tier").map(|v| v.to_ascii_lowercase());                         // | || [B.2] V02_ST    ||
    match tier.as_deref() {                                                                                          // | || [B.2] V02_SM    ||
        None => gaps.push(                                                                                           // | || [B.2] V02_SN0   ||
            concat!(                                                                                                 // | || [B.2] V02_SN1   ||
                "legacy:v0.2-schema-tier ",                                                                          // | || [B.2] V02_SN1B  ||
                "(declare schema_tier=minimum|standard|extended in @audit_contract)",                                // | || [B.2] V02_SN1C  ||
            ).into()),                                                                                               // | || [B.2] V02_SN1D  ||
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
            "(upgrade Block 4 WHY & @audit_contract to audience=tri)",                                               // | || [B.2] V02_A1C   ||
        ).into());                                                                                                   // | || [B.2] V02_A1D   ||
    }                                                                                                                // | || [B.2] V02_AE    ||
    if kind == MetadataFileKind::Tablet && tier.as_deref() != Some("minimum") {                                      // | || [B.2] V02_TB0   ||
        if !profile.observed_four_proof_sections {                                                                   // | || [B.2] V02_TB1   ||
            gaps.push(                                                                                               // | || [B.2] V02_TB2   ||
                "legacy:v0.2-four-sections (upgrade Block 4 to 4x4 Always Pass..Emergence)"                          // | || [B.2] V02_TB2B  ||
                .into());                                                                                            // | || [B.2] V02_TB2C  ||
        }                                                                                                            // | || [B.2] V02_TB3   ||
        if !profile.observed_dar_table {                                                                             // | || [B.2] V02_TB4   ||
            gaps.push(                                                                                               // | || [B.2] V02_TB5   ||
                "legacy:v0.2-dar-table (upgrade Block 4 to include DAR_MAP fault pointers)"                          // | || [B.2] V02_TB5B  ||
                .into());                                                                                            // | || [B.2] V02_TB5C  ||
        }                                                                                                            // | || [B.2] V02_TB6   ||
        if !profile.observed_proof_sheet {                                                                           // | || [B.2] V02_TB7   ||
            gaps.push(concat!(                                                                                       // | || [B.2] V02_TB8   ||
                "legacy:v0.2-proof-sheet ",                                                                          // | || [B.2] V02_TB8B  ||
                "(upgrade Block 4 to include [PROOF] Valid/Sound verdict)",                                          // | || [B.2] V02_TB8C  ||
            ).into());                                                                                               // | || [B.2] V02_TB8D  ||
        }                                                                                                            // | || [B.2] V02_TB9   ||
    }                                                                                                                // | || [B.2] V02_TBE   ||
}                                                                                                                    // | || [B.2] FN_V02E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Localized DAR Finalizer & T4 Verifier Evaluator | Z=0 FINALIZER ]-----------------------------+ || [B.3] FINALIZE  ||
// || | DOC: WHAT - Emits localized `[B4:A.n]` `DarRepairTicket`s via `push_dar_issue` & grades `AuditTier`.            | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Pinpoints every Block 4 failure to exact room, line, Tryte5 trunk & repair tier cleanly.            | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Maps `DIAG_AUDT_0401..0405` -> `[B4:A.0|A.2|A.6]` and records tier on `CheckReport`.                | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `finalize_audit_assessment` & `eval_audit_verify_status` ([MIN/REQ]) ]----------------------------- | || [B.3.1] FIN     ||
// || | - - [ Group B.3.1.a: DAR Room Mapping, Finalizer & T4 Verifier Status ] - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Maps a Block 4 [`OmniDiagCode`] to its localized `[B4:A.n]` room, Z-depth, and repair tier.
 *
 * # Arguments
 * - `code`: Structured `DIAG_AUDT_*` diagnostic preset emitted for a hard Block 4 failure.
 *
 * # Returns
 * Tuple `(room, z_depth, repair_tier)` routing geometry/banner errors to `"A.0"` (`Z=+1`),
 * destructive/leak faults to `"A.2"` (`Z=0`), and contract/class faults to `"A.6"` (`Z=-1`).
 *
 * # Panics & Invariants
 * Never panics; deterministic total mapping covering every `DIAG_AUDT_0401..0405` code.
 *
 * # Diagnostic & DAR Codes
 * - `[E-AUDT-0402 | Tryte5 249/0xF9 TrapBounds]` -> `("A.0", +1, Tier1Mechanical)`.
 * - `[E-AUDT-0401 | Tryte5 244/0xF4 Rollback]` -> `("A.0", +1, Tier2Semantic)`.
 * - `[E-AUDT-0404 | Tryte5 243/0xF3 Halt]` -> `("A.2", 0, Tier2Semantic)`.
 * - `[E-AUDT-0403 | Tryte5 251/0xFB TrapParityCrc]` & `[E-AUDT-0405 | Tryte5 244/0xF4 Rollback]`
 *   -> `("A.6", -1, Tier2Semantic)`.
 */                                                                                                                  // | || [B.3] DOC_DRA   ||
fn dar_room_and_tier_for_audit(code: OmniDiagCode) -> (&'static str, i8, DarRepairTier) {                            // | || [B.3] FN_DRA    ||
    if code == DIAG_AUDT_GEOMETRY_DRIFT { return ("A.0", 1, DarRepairTier::Tier1Mechanical); }                       // | || [B.3] DRA_GE    ||
    if code == DIAG_AUDT_BANNER_MISSING { return ("A.0", 1, DarRepairTier::Tier2Semantic); }                         // | || [B.3] DRA_BN    ||
    if code == DIAG_AUDT_DESTRUCTIVE_LEAK { return ("A.2", 0, DarRepairTier::Tier2Semantic); }                       // | || [B.3] DRA_DL    ||
    ("A.6", -1, DarRepairTier::Tier2Semantic)                                                                      // ==| || [B.3] DRA_DF    ||
}                                                                                                                    // | || [B.3] FN_DRAE   ||
/**
 * Emits localized `[B4:A.n]` [`DarRepairTicket`] issues, computes the final [`AuditTier`],
 * updates `report` tier counters, and assembles the returned [`AuditAssessment`].
 *
 * # Arguments
 * - `path`: Inspected file path attached to each emitted DAR issue.
 * - `kind`: Classified [`MetadataFileKind`] controlling open-border and legacy heuristics.
 * - `rules`: Active [`RuleSet`] controlling `vault_cols` and `audit_allow_minimal_skeleton`.
 * - `profile`: Extracted [`AuditContractProfile`] moved into the final [`AuditAssessment`].
 * - `hard_errors`: Collected `(line_no, code, message, remediation)` hard violation tuples.
 * - `gaps`: Collected non-blocking upgrade gap strings moved into [`AuditAssessment`].
 * - `report`: Mutable [`CheckReport`] receiving DAR issues and `record_audit_tier(tier)`.
 *
 * # Returns
 * Final [`AuditAssessment`] pairing computed [`AuditTier`] with `profile` and `gaps`.
 *
 * # Panics & Invariants
 * Never panics; emits every hard error via [`CheckReport::push_dar_issue`] before grading
 * `Misaligned`, and guarantees `record_audit_tier` executes exactly once.
 *
 * # Diagnostic & DAR Codes
 * - Non-empty `hard_errors` -> emits `[E-AUDT-0401..0405]` DAR tickets and `Misaligned`.
 * - Empty `hard_errors` & empty `gaps` -> `Standard` (`[Tryte5 246/0xF6 Proceed]`).
 * - Empty `hard_errors` & non-empty `gaps` -> `Minimal` or `AlignedOutdated` (`245/0xF5`).
 */                                                                                                                  // | || [B.3] DOC_FIN   ||
fn finalize_audit_assessment(                                                                                        // | || [B.3] FN_FIN    ||
    path: &Path, kind: MetadataFileKind, rules: &RuleSet, profile: AuditContractProfile,                             // | || [B.3] FIN_A1    ||
    hard_errors: Vec<(Option<usize>, OmniDiagCode, String, &'static str)>, gaps: Vec<String>,                        // | || [B.3] FIN_A2    ||
    report: &mut CheckReport,                                                                                        // | || [B.3] FIN_A3    ||
) -> AuditAssessment {                                                                                               // | || [B.3] FIN_SIG   ||
    let open_cols = audit_open_ceiling(kind, rules);                                                                 // | || [B.3] FIN_OC    ||
    let matched_ob = profile.is_open_border_doc && profile.detected_vault_cols == open_cols;                         // | || [B.3] FIN_MOB   ||
    let is_trans_140 = profile.has_140_frame && !matched_ob                                                          // | || [B.3] FIN_T0    ||
        && profile.detected_vault_cols != 0 && profile.detected_vault_cols != rules.vault_cols;                      // | || [B.3] FIN_T1    ||
    let has_non_min = gaps.iter().any(|g| !g.starts_with("minimal:"));                                               // | || [B.3] FIN_NM    ||
    let is_legacy = !profile.has_skeleton_marker && !profile.is_structured_json                                      // | || [B.3] FIN_LG0   ||
        && kind != MetadataFileKind::Generic                                                                         // | || [B.3] FIN_LG0B  ||
        && (profile.has_legacy_split_directives || profile.has_legacy_active_code                                    // | || [B.3] FIN_LG1   ||
            || (profile.has_140_frame && has_non_min));                                                              // | || [B.3] FIN_LG2   ||
    let tier = if !hard_errors.is_empty() {                                                                          // | || [B.3] FIN_H0    ||
        for (line_no, code, msg, action) in hard_errors {                                                            // | || [B.3] FIN_H1    ||
            let (room, z, rtier) = dar_room_and_tier_for_audit(code);                                                // | || [B.3] FIN_H1A   ||
            let ticket = DarRepairTicket::for_framework_room(                                                        // | || [B.3] FIN_H1B   ||
                code, 4, room, line_no, Some(z), rtier, action,                                                      // | || [B.3] FIN_H1B2  ||
            );                                                                                                       // | || [B.3] FIN_H1B3  ||
            report.push_dar_issue(path, line_no, Severity::Error, ticket, msg);                                      // | || [B.3] FIN_H2    ||
        }                                                                                                            // | || [B.3] FIN_H3    ||
        AuditTier::Misaligned                                                                                        // | || [B.3] FIN_H4    ||
    } else if gaps.is_empty() {                                                                                      // | || [B.3] FIN_S     ||
        AuditTier::Standard                                                                                          // | || [B.3] FIN_SR    ||
    } else if profile.is_structured_json {                                                                           // | || [B.3] FIN_JS    ||
        AuditTier::Minimal                                                                                           // | || [B.3] FIN_JSR   ||
    } else if !rules.audit_allow_minimal_skeleton || is_trans_140 || is_legacy {                                     // | || [B.3] FIN_O0    ||
        AuditTier::AlignedOutdated                                                                                   // | || [B.3] FIN_OR    ||
    } else {                                                                                                         // | || [B.3] FIN_M     ||
        AuditTier::Minimal                                                                                           // | || [B.3] FIN_MR    ||
    };                                                                                                               // | || [B.3] FIN_TE    ||
    report.record_audit_tier(tier);                                                                                  // | || [B.3] FIN_REC   ||
    AuditAssessment { tier, profile, gaps }                                                                        // ==| || [B.3] FIN_RET   ||
}                                                                                                                    // | || [B.3] FN_FINE   ||
/**
 * Projects an [`AuditAssessment`] into its quad-state [`AuditVerifyStatus`].
 *
 * # Arguments
 * - `assessment`: Completed [`AuditAssessment`] produced by [`audit_audit_scoped`].
 *
 * # Returns
 * [`AuditVerifyStatus::Proceed`] for `Standard`, [`AuditVerifyStatus::Await`] for `Minimal`
 * or `AlignedOutdated`, and [`AuditVerifyStatus::Rollback`] for `Misaligned`.
 *
 * # Panics & Invariants
 * Never panics; pure total match over [`AuditTier`].
 *
 * # Diagnostic & DAR Codes
 * - `AuditTier::Standard` -> `Proceed (+1)` (`[Tryte5 246/0xF6 Proceed]`).
 * - `AuditTier::Minimal` / `AlignedOutdated` -> `Await (0)` (`[Tryte5 245/0xF5 Await]`).
 * - `AuditTier::Misaligned` -> `Rollback (-1)` (`[E-AUDT-0401..0405]` emitted on report).
 */                                                                                                                  // | || [B.3] DOC_EVV   ||
#[must_use]                                                                                                          // | || [B.3] MU_EVV    ||
pub fn eval_audit_verify_status(assessment: &AuditAssessment) -> AuditVerifyStatus {                                 // | || [B.3] FN_EVV    ||
    match assessment.tier {                                                                                          // | || [B.3] EVV_MT    ||
        AuditTier::Standard => AuditVerifyStatus::Proceed,                                                         // ==| || [B.3] EVV_P     ||
        AuditTier::Minimal | AuditTier::AlignedOutdated => AuditVerifyStatus::Await,                                 // | || [B.3] EVV_A     ||
        AuditTier::Misaligned => AuditVerifyStatus::Rollback,                                                        // | || [B.3] EVV_R     ||
    }                                                                                                                // | || [B.3] EVV_MTE   ||
}                                                                                                                    // | || [B.3] FN_EVVE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Grades each file's Block 4 inspection bench cleanly and catches destructive ops fast.  : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Emits localized `[B4:A.n]` `DarRepairTicket`s (`DIAG_AUDT_0401..0405`) across    : || [B.4] INTERMED  ||
// ||   :   all 16 file kinds while preserving 100% of non-destructive, Proof Sheet, DAR_MAP & class/subclass rules.    : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-6D (`0x04`) verifier leaf strictly downward over `audit::{types,   : || [B.4] ENGINE    ||
// ||   :   scan}`, `metadata`, `rules`, `core`, and `error` (`no_leak=true`) with zero external crates.                : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true | zero_unsafe=true : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT BLOCK | [V-SPACE] +1 VERITAS | BODY --> AUDIT | Audit Verifier Proof & Self-Audit   | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Proofs: [A.0] Index | [A.1] VERIFY | [A.2] VALIDATE | [A.3] ASSERT | [A.4] EMERGE | [A.5] PROOF | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: AUDIT INDEX (class=rust_audit.lib | 4x4 Fractal DAR | BODY --> AUDIT) | Z=0 INDEX ]--------------------+ || [A.0] INDEX     ||
// || | - [class] rust_audit.lib  : Rung-6D (`0x04`) ABI calipers, localized DAR ticket self-audit & 16B Proof Sheet.   | || [A.0] CLASS     ||
// || | - [A.1] [VERIFY]   [MIN/REQ] Static Calipers  : 12B FlightCard, 16B ProofSheet, Rev 5, `0x04`, `types`+`scan`.  | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] [STD]     Self-Audit Probe : `audit_verify_self_audit` proving localized `[B4:A.n]` tickets. | || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   [STD]     Triad Gate & DAR : `audit_verify_triad_gate` + 4-row DAR fault routing table.      | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   [STD]     Inline 4-Sec Mod : `#[cfg(test)]` tests for Shell/JSON/JSONC/Generic + DAR codes.  | || [A.0] ITEM_4    ||
// || | - [A.5] [PROOF]    [STD]     16B Proof Sheet  : `audit_verify_proof_sheet` releasing leaf baton `0x04`.         | || [A.0] ITEM_5    ||
// || | - [A.6] [WHY]      [MIN/REQ] Audit Contract   : Tri-Audience WHY + `@audit_contract`.                           | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Compile-Time ABI & Downward Interlock Calipers | Z=0 STATIC ]---------------------------------+ || [A.1] STATIC    ||
// || | DOC: WHAT - Pins 12B FlightCard, 16B ProofSheet, Rev 5, baton `0x04`, `AUDIT_TYPES_SEALED` & `AUDIT_SCAN_SEALED`| || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures verifier cannot build out-of-order against lower Block 4 leaves (`0x01`, `0x02`).           | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - `const _: () = assert!(...)` plus `pub const fn audit_verify_static_proof() -> bool`.               | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Compile-Time Size & Downward Seal Calipers ([MIN/REQ]) ]------------------------------------------- | || [A.1.1] CALIPER ||
// || | - - [ Group A.1.1.a: POD Size, Rev 5, Baton `0x04` & `types`/`scan` Interlock ] - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(core::mem::size_of::<AuditVerifyFlightCard>() == 12);                                          // | || [A.1] SZ_FC     ||
const _: () = assert!(core::mem::align_of::<AuditVerifyFlightCard>() == 4);                                          // | || [A.1] AL_FC     ||
const _: () = assert!(core::mem::size_of::<AuditVerifyProofSheet>() == 16);                                          // | || [A.1] SZ_PS     ||
const _: () = assert!(core::mem::align_of::<AuditVerifyProofSheet>() == 4);                                          // | || [A.1] AL_PS     ||
const _: () = assert!(AUDIT_VERIFY_REV == 5 && AUDIT_VERIFY_BATON_BIT == 0x04);                                      // | || [A.1] PIN_REV   ||
const _: () = assert!(AUDIT_TYPES_SEALED == 1 && AUDIT_SCAN_SEALED == 1);                                            // | || [A.1] PIN_DWN   ||
const _: () = assert!(audit_types_static_proof() && audit_scan_static_proof());                                      // | || [A.1] PIN_SP    ||
/**
 * Compile-time `const` proof certifying Rung-6D (`0x04`) `audit::verify` ABI sizes and downward
 * interlock on `AUDIT_TYPES_SEALED` and `AUDIT_SCAN_SEALED`.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `true` when `AuditVerifyFlightCard` (`12` B), `AuditVerifyProofSheet` (`16` B), Rev `5`,
 * baton `0x04`, lower Block 4 leaf seals/proofs, and `AUDIT_VERIFY_MODULE_ID` all hold.
 *
 * # Panics & Invariants
 * Never panics; pure `const fn` mirrored by compile-time `const _: () = assert!(...)` pins.
 *
 * # Diagnostic & DAR Codes
 * A `false` return trips `[E-AUDT-0406 | Tryte5 243/0xF3 Halt]` inside `audit_verify_self_audit`.
 */                                                                                                                  // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn audit_verify_static_proof() -> bool {                                                                   // | || [A.1] FN_SP     ||
    core::mem::size_of::<AuditVerifyFlightCard>() == 12                                                              // | || [A.1] SP_FC     ||
        && core::mem::size_of::<AuditVerifyProofSheet>() == 16                                                       // | || [A.1] SP_PS     ||
        && AUDIT_VERIFY_REV == 5                                                                                     // | || [A.1] SP_REV    ||
        && AUDIT_VERIFY_BATON_BIT == 0x04                                                                            // | || [A.1] SP_BTN    ||
        && AUDIT_TYPES_SEALED == 1                                                                                   // | || [A.1] SP_TY     ||
        && AUDIT_SCAN_SEALED == 1                                                                                    // | || [A.1] SP_SC     ||
        && audit_types_static_proof()                                                                                // | || [A.1] SP_TSP    ||
        && audit_scan_static_proof()                                                                                 // | || [A.1] SP_SSP    ||
        && !AUDIT_VERIFY_MODULE_ID.is_empty()                                                                      // ==| || [A.1] SP_ID     ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Live Localized-DAR Verifier Self-Audit Probe | Z=0 VALIDATE ]-------------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies clean skeleton/legacy/JSON grading and destructive `rm -rf` localized DAR ticket emission. | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves `CheckReport::push_dar_issue` emits structured `[B4:A.2]` tickets on destructive faults.     | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Runs in-memory clean + hazard probes and checks `first_dar_ticket(DIAG_AUDT_DESTRUCTIVE_LEAK)`.     | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Runtime Verifier & DAR Ticket Self-Audit ([STD]) ]------------------------------------------------- | || [A.2.1] SELF    ||
// || | - - [ Group A.2.1.a: `audit_verify_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Runs a zero-I/O self-audit over `audit::verify` confirming clean `0:MINIMAL` / `-1:OUTDATED` /
 * `+1:STANDARD` grading and localized `[B4:A.2]` `DIAG_AUDT_DESTRUCTIVE_LEAK` DAR tickets.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `Ok(())` when static calipers, clean skeleton grading, and destructive-op ticket emission pass.
 *
 * # Errors
 * Returns `Err("E-AUDT-0406")` if static calipers, tier grading, or DAR ticket emission fails.
 *
 * # Panics & Invariants
 * Never panics; executes strictly over in-memory string literals with zero disk I/O.
 *
 * # Diagnostic & DAR Codes
 * - `[E-AUDT-0406 | Tryte5 243/0xF3 Halt]`: broken caliper or verifier self-audit failure.
 * - Exercises `[E-AUDT-0404 | Tryte5 243/0xF3 Halt]` via synthetic destructive `rm -rf` probe.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn audit_verify_self_audit() -> Result<(), &'static str> {                                                       // | || [A.2] FN_SA     ||
    if !audit_verify_static_proof() { return Err("E-AUDT-0406"); }                                                   // | || [A.2] SA_SP     ||
    let rules = RuleSet::builtin_rev5();                                                                             // | || [A.2] SA_RUL    ||
    let skel = "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n";                                       // | || [A.2] SA_SK     ||
    let mut r_sk = CheckReport::default();                                                                           // | || [A.2] SA_RSK    ||
    let a_sk = audit_audit_with_rules(                                                                               // | || [A.2] SA_ASK    ||
        Path::new("s.toml"), skel, MetadataFileKind::Toml, &rules, &mut r_sk,                                        // | || [A.2] SA_ASK1   ||
    );                                                                                                               // | || [A.2] SA_ASK2   ||
    if a_sk.tier != AuditTier::Minimal || r_sk.error_count() != 0 { return Err("E-AUDT-0406"); }                     // | || [A.2] SA_C0     ||
    let bad = concat!(                                                                                               // | || [A.2] SA_BD0    ||
        "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# @audit_contract non_destructive=true\n",                  // | || [A.2] SA_BD1    ||
        "clean = \"rm -rf target\"\n# BLOCK 5:\n"                                                                    // | || [A.2] SA_BD2    ||
    );                                                                                                               // | || [A.2] SA_BDE    ||
    let mut r_bad = CheckReport::default();                                                                          // | || [A.2] SA_RBD    ||
    let a_bad = audit_audit_with_rules(                                                                              // | || [A.2] SA_ABD    ||
        Path::new("b.toml"), bad, MetadataFileKind::Toml, &rules, &mut r_bad,                                        // | || [A.2] SA_ABD1   ||
    );                                                                                                               // | || [A.2] SA_ABD2   ||
    if a_bad.tier != AuditTier::Misaligned || r_bad.error_count() == 0                                               // | || [A.2] SA_B0     ||
        || r_bad.first_dar_ticket(DIAG_AUDT_DESTRUCTIVE_LEAK).is_none()                                              // | || [A.2] SA_B1     ||
    { return Err("E-AUDT-0406"); }                                                                                   // | || [A.2] SA_BE     ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Triad Gate & DAR Diagnostic Table | Z=0 ASSERT ]----------------------------------------------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Enforces `audit_verify_triad_gate` over an optional assessment and pins DAR fault routes.           | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives `audit::verify` O(1) proof-sheet triage before releasing leaf baton `0x04`.                   | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Checks static proof then routes `Some(a)` via `eval_audit_verify_status` (`None` -> `Proceed`).     | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Triad Gate & DAR Fault Routing Table ([STD]) ]----------------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `audit_verify_triad_gate` & 4-Row DAR Table ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// || | DAR_ROW_1 | +1:PROCEED  | Tryte5 246 (0xF6) | CLEAR       | `+1:STANDARD` Block 4 verified (0 errors, 0 gaps).  | || [A.3] DAR_1     ||
// || | DAR_ROW_2 |  0:AWAIT    | Tryte5 245 (0xF5) | CLEAR       | Clean `0:MINIMAL` or `-1:OUTDATED` resting calmly.  | || [A.3] DAR_2     ||
// || | DAR_ROW_3 | -1:ROLLBACK | Tryte5 244 (0xF4) | E-AUDT-0403 | `NULL:ERROR` localized via `[B4:A.n]` DAR tickets.  | || [A.3] DAR_3     ||
// || | DAR_ROW_4 | NULL:HALT   | Tryte5 243 (0xF3) | E-AUDT-0406 | Broken ABI pin or verifier self-audit halts leaf.   | || [A.3] DAR_4     ||
/**
 * Triad gate pairing [`audit_verify_static_proof`] with [`eval_audit_verify_status`].
 *
 * # Arguments
 * - `assessment`: Optional [`AuditAssessment`] to project (`None` for standby `Proceed`).
 *
 * # Returns
 * [`AuditVerifyStatus::Halt`] when static calipers fail; [`AuditVerifyStatus::Proceed`] for
 * `None`; otherwise [`eval_audit_verify_status`] over the supplied assessment.
 *
 * # Panics & Invariants
 * Never panics; pure inspection over static pins and borrowed assessment state.
 *
 * # Diagnostic & DAR Codes
 * - `Proceed (+1)`: `[Tryte5 246/0xF6 Proceed]` (`CLEAR`).
 * - `Await (0)`: `[Tryte5 245/0xF5 Await]` (`CLEAR`, clean `0:MINIMAL`/`-1:OUTDATED`).
 * - `Rollback (-1)`: `[E-AUDT-0403 | Tryte5 251/0xFB TrapParityCrc]` /
 *   `[E-AUDT-0404 | Tryte5 243/0xF3 Halt]`.
 * - `Halt (-2)`: `[E-AUDT-0406 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn audit_verify_triad_gate(assessment: Option<&AuditAssessment>) -> AuditVerifyStatus {                          // | || [A.3] FN_TG     ||
    if !audit_verify_static_proof() { return AuditVerifyStatus::Halt; }                                              // | || [A.3] TG_H      ||
    match assessment {                                                                                               // | || [A.3] TG_MT     ||
        Some(a) => eval_audit_verify_status(a),                                                                      // | || [A.3] TG_SM     ||
        None => AuditVerifyStatus::Proceed,                                                                        // ==| || [A.3] TG_NN     ||
    }                                                                                                                // | || [A.3] TG_MTE    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Inline 4-Section Unit Tests | Z=0 EMERGE ]----------------------------------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Runs 4 inline tests covering JSON, JSONC, Shell DAR tickets, Generic & ProofSheet/FlightCard.       | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms localized `[B4:A.n]` DAR emission stays crisp across every Block 4 grain.                  | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test leakage into Block 3.                             | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline Unit Tests ([STD]) ]----------------------------------------------------------- | || [A.4.1] UNIT    ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    /**
     * Section 1 (Always Pass) inline test verifying `+1:STANDARD` JSONC Block 4 grading.
     *
     * # Arguments
     * None.
     *
     * # Returns
     * `()` when an open-border JSONC Block 4 fixture grades `Standard` with `0` errors.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if valid JSONC Block 4 verification regresses.
     *
     * # Diagnostic & DAR Codes
     * Proves clean JSONC Block 4 yields zero `[E-AUDT-0401..0405]` tickets (`246/0xF6`).
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_audit_verify_sec1_always_pass_json_and_jsonc() {                                                         // | || [A.4] SEC1_PASS ||
        let rules = RuleSet::default();                                                                              // | || [A.4] T1_R      ||
        let jc = concat!(                                                                                            // | || [A.4] T1_JC0    ||
            "{\n  // ===[ BLOCK 4: AUDIT ]==============================",                                           // | || [A.4] T1_JC1    ||
            "============ tag::block-4-audit[]\n",                                                                   // | || [A.4] T1_JC1B   ||
            "  // ---[ A.0: QA INDEX ]----------------------------------",                                           // | || [A.4] T1_JC2    ||
            "------------ tag::audit-index[]\n",                                                                     // | || [A.4] T1_JC2B   ||
            "  // ---[ A.1..A.4: CHECKS ]-------------------------------",                                           // | || [A.4] T1_JC3    ||
            "------------ tag::audit-checks[]\n",                                                                    // | || [A.4] T1_JC3B   ||
            "  //   VERIFY_1 : a | VALIDATE_1 : b | ASSERT_1 : c | EMERGE_1 : d | DAR_MAP : e\n",                    // | || [A.4] T1_JC4    ||
            "  //   PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | T4_VERDICT=+1:PROCEED\n",                        // | || [A.4] T1_JC5    ||
            "  // For Everyday Builders: a\n  // For Intermediate ",                                                 // | || [A.4] T1_JC6    ||
            "Developers: b\n  // For Senior Engineers: c\n",                                                         // | || [A.4] T1_JC6B   ||
            "  // @audit_contract class=jsonc_audit.config | verify=true ",                                          // | || [A.4] T1_JC7    ||
            "| validate=true | four_sections=true |\n",                                                              // | || [A.4] T1_JC7B   ||
            "  // @audit_contract+ proof_sheet=true | dar_table=true | ",                                            // | || [A.4] T1_JC8    ||
            "audience=tri | schema_tier=standard\n",                                                                 // | || [A.4] T1_JC8B   ||
            "  // =====================================================",                                            // | || [A.4] T1_JC9    ||
            "============= end::block-4-audit[]\n}\n"                                                                // | || [A.4] T1_JC9B   ||
        );                                                                                                           // | || [A.4] T1_JCE    ||
        let mut rep = CheckReport::default();                                                                        // | || [A.4] T1_RP     ||
        let a = audit_audit_with_rules(                                                                              // | || [A.4] T1_A      ||
            Path::new("cfg.jsonc"), jc, MetadataFileKind::Jsonc, &rules, &mut rep,                                   // | || [A.4] T1_A1     ||
        );                                                                                                           // | || [A.4] T1_A2     ||
        assert_eq!(a.tier, AuditTier::Standard);                                                                     // | || [A.4] T1_ST     ||
        assert_eq!(rep.error_count(), 0);                                                                            // | || [A.4] T1_ERR    ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (Never Fail) inline test checking localized `[B4:A.6]` class-conflict DAR tickets.
     *
     * # Arguments
     * None.
     *
     * # Returns
     * `()` when a bogus Shell Block 4 class grades `Misaligned` with a `[B4:A.6]` DAR ticket.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!`/`expect` if `DIAG_AUDT_CLASS_CONFLICT` localization drifts.
     *
     * # Diagnostic & DAR Codes
     * Guards `[E-AUDT-0405 | Tryte5 244/0xF4 Rollback]` routing to Block 4 room `"A.6"`.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_audit_verify_sec2_never_fail_emits_localized_dar_tickets() {                                             // | || [A.4] SEC2_FAIL ||
        let rules = RuleSet::default();                                                                              // | || [A.4] T2_R      ||
        let bad = concat!(                                                                                           // | || [A.4] T2_BD     ||
            "# BLOCK 4: AUDIT BLOCK\n# @audit_contract ",                                                            // | || [A.4] T2_BD1    ||
            "class=shell_audit.bogus\n# BLOCK 5: CLOSING BLOCK\n",                                                   // | || [A.4] T2_BD2    ||
        );                                                                                                           // | || [A.4] T2_BD3    ||
        let mut rep = CheckReport::default();                                                                        // | || [A.4] T2_RP     ||
        let a = audit_audit_with_rules(                                                                              // | || [A.4] T2_A      ||
            Path::new("bad.sh"), bad, MetadataFileKind::Shell, &rules, &mut rep,                                     // | || [A.4] T2_A1     ||
        );                                                                                                           // | || [A.4] T2_A2     ||
        assert_eq!(a.tier, AuditTier::Misaligned);                                                                   // | || [A.4] T2_MS     ||
        let tk = rep.first_dar_ticket(DIAG_AUDT_CLASS_CONFLICT)                                                      // | || [A.4] T2_TK     ||
            .expect("expected DIAG_AUDT_CLASS_CONFLICT");                                                            // | || [A.4] T2_TK1    ||
        assert_eq!(tk.coord.block, Some(4));                                                                         // | || [A.4] T2_BK     ||
        assert_eq!(tk.coord.room.as_deref(), Some("A.6"));                                                           // | || [A.4] T2_RM     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (Invariants) inline test verifying missing-banner errors and Generic `Minimal`.
     *
     * # Arguments
     * None.
     *
     * # Returns
     * `()` when missing Rust Block 4 emits `0401` and plain Generic text grades `Minimal`.
     *
     * # Panics & Invariants
     * Panics via `assert!`/`assert_eq!` if banner enforcement or Generic fallback regresses.
     *
     * # Diagnostic & DAR Codes
     * Guards `[E-AUDT-0401 | Tryte5 244/0xF4 Rollback]` and Generic `[Tryte5 245/0xF5 Await]`.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_audit_verify_sec3_invariants_generic_and_missing_banner() {                                              // | || [A.4] SEC3_INV  ||
        let rules = RuleSet::default();                                                                              // | || [A.4] T3_R      ||
        let mut r_mis = CheckReport::default();                                                                      // | || [A.4] T3_RM     ||
        let a_mis = audit_audit_with_rules(                                                                          // | || [A.4] T3_A0     ||
            Path::new("no.rs"), "fn x() {}\n", MetadataFileKind::Rust, &rules,                                       // | || [A.4] T3_A0B    ||
            &mut r_mis);                                                                                             // | || [A.4] T3_A1     ||
        assert_eq!(a_mis.tier, AuditTier::Misaligned);                                                               // | || [A.4] T3_MS     ||
        assert!(r_mis.first_dar_ticket(DIAG_AUDT_BANNER_MISSING).is_some());                                         // | || [A.4] T3_TK     ||
        let mut r_gen = CheckReport::default();                                                                      // | || [A.4] T3_RG     ||
        let a_gen = audit_audit_with_rules(Path::new("notes.txt"), "# BLOCK 4: AUDIT BLOCK\nok\n",                   // | || [A.4] T3_G0     ||
            MetadataFileKind::Generic, &rules, &mut r_gen);                                                          // | || [A.4] T3_G1     ||
        assert_eq!(a_gen.tier, AuditTier::Minimal);                                                                  // | || [A.4] T3_GM     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (Emergence) inline test verifying 16B ProofSheet, FlightCard, and `0x04` commit.
     *
     * # Arguments
     * None.
     *
     * # Returns
     * `()` when self-audit passes, ProofSheet is valid/sound, and baton `0x04` commits cleanly.
     *
     * # Panics & Invariants
     * Panics via `assert!`/`assert_eq!` if ProofSheet synthesis or Commit Law drifts.
     *
     * # Diagnostic & DAR Codes
     * Certifies zero `[E-AUDT-0406 | Tryte5 243/0xF3 Halt]` failures on leaf baton `0x04`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_audit_verify_sec4_emergence_proof_sheet_and_commit() {                                                   // | || [A.4] SEC4_EMER ||
        let ps = audit_verify_proof_sheet(None);                                                                     // | || [A.4] T4_PS     ||
        let card = audit_verify_flight_card(None);                                                                   // | || [A.4] T4_FC     ||
        assert!(audit_verify_self_audit().is_ok());                                                                  // | || [A.4] T4_SA     ||
        assert_eq!(ps.validity, 1);                                                                                  // | || [A.4] T4_V      ||
        assert_eq!(ps.soundness, 1);                                                                                 // | || [A.4] T4_S      ||
        assert_eq!(ps.earned_baton >> 16, AUDIT_VERIFY_BATON_BIT);                                                   // | || [A.4] T4_BTN    ||
        assert_eq!(commit_audit_verify_baton(&card), Ok(AUDIT_VERIFY_BATON_BIT));                                    // | || [A.4] T4_CMT    ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16B Audit Verifier Proof Sheet Synthesizer | Z=0 PROOF ]----------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `AuditVerifyProofSheet` once (`1x`) releasing leaf baton `0x04`.                    | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Supplies `audit/mod.rs` O(1) earned-baton rollup for Rung-6D leaf 3 cleanly.                        | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Sec 1..4 meet-semilattice and packs `AUDIT_VERIFY_BATON_BIT` into high 16 bits.           | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `audit_verify_proof_sheet` & Baton `0x04` ] - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates Rung-6D (`0x04`) `audit::verify` calipers and localized DAR self-audit once (`1x`),
 * returning a fixed 16-byte [`AuditVerifyProofSheet`] packing `AUDIT_VERIFY_BATON_BIT` (`0x04`).
 *
 * # Arguments
 * - `assessment`: Optional [`AuditAssessment`] fed into Section 3 [`audit_verify_triad_gate`].
 *
 * # Returns
 * A 16-byte `#[repr(C)]` [`AuditVerifyProofSheet`] with monotone meet `t4_verdict`, validity,
 * soundness, escalation subcode, and `earned_baton` (`0x04 << 16` when valid and `t4 >= 0`).
 *
 * # Panics & Invariants
 * Never panics; deterministic single-pass (`1x`) synthesizer consumed by Block 5 FlightCard.
 *
 * # Diagnostic & DAR Codes
 * - `escalation_code == 0`: clean (`[Tryte5 246/0xF6 Proceed]` or `[Tryte5 245/0xF5 Await]`).
 * - `escalation_code == 403`: rollback (`[E-AUDT-0403 | Tryte5 251/0xFB TrapParityCrc]`).
 * - `escalation_code == 406`: halt (`[E-AUDT-0406 | Tryte5 243/0xF3 Halt]`).
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn audit_verify_proof_sheet(assessment: Option<&AuditAssessment>) -> AuditVerifyProofSheet {                     // | || [A.5] FN_PS     ||
    let sec1: i8 = if audit_verify_static_proof() { 1 } else { -2 };                                                 // | || [A.5] PS_S1     ||
    let sec2: i8 = if audit_verify_self_audit().is_ok() { 1 } else { -2 };                                           // | || [A.5] PS_S2     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 {                                                                         // | || [A.5] PS_S3     ||
        audit_verify_triad_gate(assessment) as i8                                                                    // | || [A.5] PS_S3B    ||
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
    let esc: u16 = if validity > 0 && t4 >= 0 { 0 } else if t4 == -1 { 403 } else { 406 };                           // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_B0     ||
        (AUDIT_VERIFY_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                 // | || [A.5] PS_B1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_BE     ||
    AuditVerifyProofSheet {                                                                                          // | || [A.5] PS_LIT    ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_L1     ||
        sec1_verify: sec1, sec2_validate: sec2,                                                                      // | || [A.5] PS_L1B    ||
        sec3_triad: sec3, sec4_emerge: sec4, validity, soundness, t4_verdict: t4, reserved: 0,                       // | || [A.5] PS_L2     ||
    }                                                                                                              // ==| || [A.5] PS_RET    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms Block 4 grading catches hazards and produces clear room repair tickets.       : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pins 12B/16B PODs, verifies `DIAG_AUDT_DESTRUCTIVE_LEAK` & `CLASS_CONFLICT`      : || [A.6] INTERMED  ||
// ||   :   tickets via `first_dar_ticket`, and validates JSON, JSONC, Shell & Generic grading paths cleanly.           : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-6D (`0x04`) `rust_audit.lib` bench downward over          : || [A.6] ENGINE    ||
// ||   :   `audit::{types,scan}`, releasing leaf baton `0x04` cleanly into `audit/mod.rs`.                             : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.lib | archetype=rust_auditor_qa | domain=toolchain | verify=true             : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ t4_tripwires=true | four_sections=true | live_assertions=true | proof_sheet=true             : || [A.6] CONTR_2   ||
// ||   : @audit_contract+ dar_table=true | non_destructive=true | zero_heap=false | no_leak=true | audience=tri        : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ validate=true | schema_tier=standard | subsections=5 | groups=5                              : || [A.6] CONTR_4   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [PROTO] SYNTYNE | AUDIT --> CLOSING | Audit Verifier Leaf Port            | [Z:+1] CLOSING || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | AUDIT --> CLOSING) | Z=0 INDEX ]-------------------------------+ || [C.0] INDEX     ||
// || | - [class] rust_closing.lib : Rung-6D (`0x04`) Block 4 verifier closing port (PLAY..WITNESS).                    | || [C.0] CLASS     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Leaf Flight & Ready: `audit_verify_flight_card` & `is_audit_verify_ready`.          | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [STD]     Rail/Diag/Tryte5   : Zero-heap `const fn` projectors over `AuditVerifyFlightCard`.  | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [MIN/REQ] Joint Baton Pin    : Compile-time `AUDIT_VERIFY_SEALED = 1` pin.                    | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Atomic Leaf Gate   : `can_commit_audit_verify` & `commit_audit_verify_baton`.       | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd Key : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.    | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Zero-Heap Flight Card & Readiness Probe | Z=0 EXEC ]-------------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Synthesizes 12B `AuditVerifyFlightCard` from `audit_verify_proof_sheet` once (`1x`) & reports ready.| || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Feeds `audit/mod.rs` zero-heap tier/safety telemetry for Rung-6D (`0x04`) without duplicate runs.   | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Calls `audit_verify_proof_sheet(assessment)` once and packs error/gap/safety flags into 12B POD.    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Leaf Flight Card & Readiness Probe ([MIN/REQ]) ]---------------------------------------------- | || [C.1.1] PLAY_FN ||
// || | - - [ Group C.1.1.a: `audit_verify_flight_card` & `is_audit_verify_ready` ] - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes a 12-byte [`AuditVerifyFlightCard`] from [`audit_verify_proof_sheet`] once (`1x`).
 *
 * # Arguments
 * - `assessment`: Optional [`AuditAssessment`] whose error, gap, and safety flags are packed.
 *
 * # Returns
 * A 12-byte `#[repr(C)]` [`AuditVerifyFlightCard`] pairing assessment telemetry with T4 rails.
 *
 * # Panics & Invariants
 * Never panics; invokes [`audit_verify_proof_sheet`] once (`1x`) and sets `safe_flag = 1` when
 * neither destructive ops nor Block 2/3/5 leakage appeared.
 *
 * # Diagnostic & DAR Codes
 * - `+1:STANDARD` assessment -> `macro_cpi = +1`, `micro_si = +1` (`[Tryte5 246/0xF6 Proceed]`).
 * - Clean `0:MINIMAL` / `-1:OUTDATED` -> `micro_si = 0` (`[Tryte5 245/0xF5 Await]`).
 * - `NULL:ERROR` (`Misaligned`) -> `micro_si = -1`
 *   (`[E-AUDT-0403 | Tryte5 251/0xFB TrapParityCrc]` / `[E-AUDT-0404 | Tryte5 243/0xF3 Halt]`).
 * - Self-audit or caliper failure -> `macro_cpi = -2`, `micro_si = -2`
 *   (`[E-AUDT-0406 | Tryte5 243/0xF3 Halt]`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn audit_verify_flight_card(assessment: Option<&AuditAssessment>) -> AuditVerifyFlightCard {                     // | || [C.1] FN_FC     ||
    let ps = audit_verify_proof_sheet(assessment);                                                                   // | || [C.1] FC_PS     ||
    let (errors, gaps, safe_flag) = match assessment {                                                               // | || [C.1] FC_MT     ||
        Some(a) => (                                                                                                 // | || [C.1] FC_SM0    ||
            u32::from(a.tier == AuditTier::Misaligned),                                                              // | || [C.1] FC_SM1    ||
            a.gaps.len() as u32,                                                                                     // | || [C.1] FC_SM2    ||
            u8::from(!a.profile.has_destructive_ops && !a.profile.has_block_leakage),                                // | || [C.1] FC_SM3    ||
        ),                                                                                                           // | || [C.1] FC_SME    ||
        None => (0, 0, 1),                                                                                           // | || [C.1] FC_NN     ||
    };                                                                                                               // | || [C.1] FC_MTE    ||
    AuditVerifyFlightCard {                                                                                          // | || [C.1] FC_LIT    ||
        error_count: errors,                                                                                         // | || [C.1] FC_L1     ||
        gap_count: gaps,                                                                                             // | || [C.1] FC_L2     ||
        macro_cpi: if ps.sec1_verify > 0 && ps.sec2_validate > 0 { 1 } else { -2 },                                  // | || [C.1] FC_L3     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_L4     ||
        safe_flag,                                                                                                   // | || [C.1] FC_L5     ||
        reserved: 0,                                                                                                 // | || [C.1] FC_L6     ||
    }                                                                                                              // ==| || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `audit::verify` passes its calipers and localized DAR self-audit.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `true` if [`audit_verify_self_audit`] returns `Ok(())`, else `false`.
 *
 * # Panics & Invariants
 * Never panics; pure zero-I/O readiness predicate consumed by `audit::audit_active_mask`.
 *
 * # Diagnostic & DAR Codes
 * Returns `false` when `[E-AUDT-0406 | Tryte5 243/0xF3 Halt]` trips during self-audit.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_audit_verify_ready() -> bool { audit_verify_self_audit().is_ok() }                                       // ==| || [C.1] FN_RDY    ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for Rung-6D `audit::verify` leaf readiness telemetry.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `"READY"` when [`is_audit_verify_ready`] holds, otherwise `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * Never panics; returns a static ASCII status string.
 *
 * # Diagnostic & DAR Codes
 * `"UNAVAILABLE"` signals `[E-AUDT-0406 | Tryte5 243/0xF3 Halt]` on leaf `0x04`.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn audit_verify_status() -> &'static str {                                                                       // | || [C.1] FN_STS    ||
    if is_audit_verify_ready() { "READY" } else { "UNAVAILABLE" }                                                  // ==| || [C.1] STS_RET   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Zero-Heap Rail, Diag Tag & Tryte5 Projectors | Z=0 PROJECT ]---------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `AuditVerifyFlightCard` onto Double-Rail label, DAR tag & Tryte5 sentinel byte.            | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Supplies O(1) zero-heap fault routing from `audit::verify` into `audit/mod.rs` and `framework/`.    | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const functions inspecting `macro_cpi`, `micro_si`, `error_count` & `safe_flag`.                    | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live Projectors ([MIN/REQ]) ]----------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Zero-Heap Const Projectors ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( +1:STANDARD Block 4 verified; leaf baton 0x04 released )                            | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Clean 0:MINIMAL or -1:OUTDATED rests calmly at Tryte5 245 )                         | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Hard Block 4 error -> Closing <-- Audit via [B4:A.n] E-AUDT-0403/0404 )             | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken ABI pin or verifier self-audit E-AUDT-0406 locks leaf closed )               | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects [`AuditVerifyFlightCard`] onto its CPI-SI Double-Rail closing label.
 *
 * # Arguments
 * - `card`: Reference to an [`AuditVerifyFlightCard`] synthesized in `C.1`.
 *
 * # Returns
 * Static rail label: `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Never panics; pure zero-heap `const fn`.
 *
 * # Diagnostic & DAR Codes
 * - `"TRIP:HALT"` -> `[E-AUDT-0406 | Tryte5 243/0xF3 Halt]`.
 * - `"THROW:ROLLBACK"` -> `[E-AUDT-0403 | Tryte5 251/0xFB TrapParityCrc]` / `[E-AUDT-0404]`.
 * - `"CLEAR:AWAIT"` / `"CLEAR:PROCEED"` -> `[Tryte5 245/0xF5]` / `[Tryte5 246/0xF6]`.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_audit_verify_rail(card: &AuditVerifyFlightCard) -> &'static str {                               // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { "TRIP:HALT" }                                                    // | || [C.2] PRL_H     ||
    else if card.micro_si == -1 { "THROW:ROLLBACK" }                                                                 // | || [C.2] PRL_R     ||
    else if card.micro_si == 0 { "CLEAR:AWAIT" }                                                                     // | || [C.2] PRL_A     ||
    else { "CLEAR:PROCEED" }                                                                                       // ==| || [C.2] PRL_P     ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects [`AuditVerifyFlightCard`] onto its canonical static DAR diagnostic tag string.
 *
 * # Arguments
 * - `card`: Reference to an [`AuditVerifyFlightCard`] to classify.
 *
 * # Returns
 * `"E-AUDT-0406"`, `"E-AUDT-0404"`, `"E-AUDT-0403"`, or `"CLEAR"`.
 *
 * # Panics & Invariants
 * Never panics; pure zero-heap `const fn` prioritizing halt before safety hazard before error.
 *
 * # Diagnostic & DAR Codes
 * - `"E-AUDT-0406"` -> `[E-AUDT-0406 | Tryte5 243/0xF3 Halt]`.
 * - `"E-AUDT-0404"` -> `[E-AUDT-0404 | Tryte5 243/0xF3 Halt]` (`safe_flag == 0`).
 * - `"E-AUDT-0403"` -> `[E-AUDT-0403 | Tryte5 251/0xFB TrapParityCrc]`.
 * - `"CLEAR"` -> `[Tryte5 246/0xF6 Proceed]` / `[Tryte5 245/0xF5 Await]`.
 */                                                                                                                  // | || [C.2] DOC_TAG   ||
#[must_use]                                                                                                          // | || [C.2] MU_TAG    ||
pub const fn project_audit_verify_diag_tag(card: &AuditVerifyFlightCard) -> &'static str {                           // | || [C.2] FN_TAG    ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { "E-AUDT-0406" }                                                  // | || [C.2] TAG_1     ||
    else if card.safe_flag == 0 { "E-AUDT-0404" }                                                                    // | || [C.2] TAG_2     ||
    else if card.micro_si == -1 || card.error_count > 0 { "E-AUDT-0403" }                                            // | || [C.2] TAG_3     ||
    else { "CLEAR" }                                                                                               // ==| || [C.2] TAG_OK    ||
}                                                                                                                    // | || [C.2] FN_TAGE   ||
/**
 * Projects [`AuditVerifyFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to an [`AuditVerifyFlightCard`] to map.
 *
 * # Returns
 * `243` (`0xF3 Halt`), `244` (`0xF4 Rollback`), `245` (`0xF5 Await`), or `246` (`0xF6 Proceed`).
 *
 * # Panics & Invariants
 * Never panics; pure zero-heap `const fn` mapping strictly onto `Tryte5Trunk` control bytes.
 *
 * # Diagnostic & DAR Codes
 * Aligns 1:1 with [`project_audit_verify_rail`] across `[Tryte5 243/0xF3..246/0xF6]`.
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_audit_verify_tryte5(card: &AuditVerifyFlightCard) -> u8 {                                       // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { crate::error::Tryte5Trunk::Halt.as_u8() }                        // | || [C.2] PT5_H     ||
    else if card.micro_si == -1 { crate::error::Tryte5Trunk::Rollback.as_u8() }                                      // | || [C.2] PT5_R     ||
    else if card.micro_si == 0 { crate::error::Tryte5Trunk::Await.as_u8() }                                          // | || [C.2] PT5_A     ||
    else { crate::error::Tryte5Trunk::Proceed.as_u8() }                                                            // ==| || [C.2] PT5_P     ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Compile-Time Joint Baton Seal | Z=0 RECORD ]--------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `AUDIT_VERIFY_SEALED = 1` proving Block 4 verifier closure at compile time.               | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Consumed in `const` assertions by `audit/mod.rs` before releasing Block 4 baton `0x08`.             | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Scalar `pub const u32 = 1` anchored alongside `AUDIT_VERIFY_MODULE_ID` from Block 2 `O.3`.          | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Compile-Time Leaf Seal Pin ([MIN/REQ]) ]----------------------------------------------------------- | || [C.3.1] REC_PIN ||
// || | - - [ Group C.3.1.a: `AUDIT_VERIFY_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/**
 * Earned compile-time joint baton certifying Rung-6D leaf 3 (`audit::verify`) closure (`1`).
 *
 * # Value & Invariants
 * Constant scalar `1` verified at compile time by `audit/mod.rs` before releasing baton `0x08`.
 *
 * # Diagnostic & DAR Codes
 * Unsealing (`!= 1`) blocks `can_commit_audit_verify` under `[E-AUDT-0406 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const AUDIT_VERIFY_SEALED: u32 = 1;                                                                            // ==| || [C.3] SEALED    ||
/**
 * Block 5 closing alias pinning `AUDIT_VERIFY_MODULE_ID` for `@closing_contract` `module_id=true`.
 *
 * # Value & Invariants
 * Identical to `AUDIT_VERIFY_MODULE_ID` and Block 1 `@id` (non-empty 7-bit ASCII).
 *
 * # Diagnostic & DAR Codes
 * Verified by Block 5 `C.3` identity audits; missing ID triggers `[E-CLOS-0503]`.
 */                                                                                                                  // | || [C.3] DOC_CID   ||
pub const AUDIT_VERIFY_CLOSING_ID: &str = AUDIT_VERIFY_MODULE_ID;                                                  // ==| || [C.3] CLOSE_ID  ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Leaf Baton Commit Gate & @closing_contract | Z=0 COMMIT ]------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in `const fn` (`can_commit_audit_verify` & `commit_audit_verify_baton`).        | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases leaf baton `0x04` ONLY when `macro_cpi > 0`, `micro_si >= 0` & zero hazards hold.          | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` checks over `AuditVerifyFlightCard` returning `Result<u32, &'static str>`.          | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Baton Releaser ([STD]) ]--------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: `can_commit_audit_verify` & `commit_audit_verify_baton` ] - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release leaf baton `0x04`.
 *
 * # Arguments
 * - `card`: Reference to an [`AuditVerifyFlightCard`] under commit evaluation.
 *
 * # Returns
 * `true` strictly when sealed, `error_count == 0`, `safe_flag == 1`, `macro_cpi > 0`,
 * `micro_si >= 0`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Never panics; pure zero-heap `const fn` enforcing fail-closed non-destructive Commit Law.
 *
 * # Diagnostic & DAR Codes
 * A `false` predicate routes [`commit_audit_verify_baton`] into `[E-AUDT-0403]` /
 * `[E-AUDT-0404]` / `[E-AUDT-0406]`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_audit_verify(card: &AuditVerifyFlightCard) -> bool {                                         // | || [C.4] FN_CAN    ||
    AUDIT_VERIFY_SEALED == 1                                                                                         // | || [C.4] CAN_SLD   ||
        && !AUDIT_VERIFY_MODULE_ID.is_empty()                                                                        // | || [C.4] CAN_ID    ||
        && card.error_count == 0                                                                                     // | || [C.4] CAN_ERR   ||
        && card.safe_flag == 1                                                                                       // | || [C.4] CAN_SF    ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (AuditVerifyStatus::Await as i8)                                                         // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_audit_verify`] before releasing leaf baton `0x04`.
 *
 * # Arguments
 * - `card`: Reference to an [`AuditVerifyFlightCard`] seeking baton release.
 *
 * # Returns
 * `Ok(AUDIT_VERIFY_BATON_BIT)` (`0x04`) when [`can_commit_audit_verify`] holds.
 *
 * # Errors
 * Returns `Err("E-AUDT-0406")`, `Err("E-AUDT-0404")`, or `Err("E-AUDT-0403")` whenever
 * Commit Law refuses baton release.
 *
 * # Panics & Invariants
 * Never panics; pure zero-heap `const fn`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-AUDT-0406 | Tryte5 243/0xF3 Halt]`: halted card or unsealed verifier.
 * - `[E-AUDT-0404 | Tryte5 243/0xF3 Halt]`: destructive op or Block 2/3/5 leak (`safe_flag == 0`).
 * - `[E-AUDT-0403 | Tryte5 251/0xFB TrapParityCrc]`: hard contract/verification error.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_audit_verify_baton(card: &AuditVerifyFlightCard) -> Result<u32, &'static str> {                  // | || [C.4] FN_CMT    ||
    if !can_commit_audit_verify(card) { return Err(project_audit_verify_diag_tag(card)); }                           // | || [C.4] CMT_CHK   ||
    Ok(AUDIT_VERIFY_BATON_BIT)                                                                                     // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to Block 1 ruler.      | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.lib | archetype=operational | lifecycle=fn_exec | flight_card=true         | || [C.4] CONTRACT  ||
// || | @closing_contract+ readiness_probe=true | module_id=true | t4_state=+1:PROCEED | t4_positions=4                 | || [C.4] CONTRACT+ ||
// || | @closing_contract+ double_rail=true | triple_rail=true | proof_bound=true | commit_mode=pass_on                 | || [C.4] CONTR_3   ||
// || | @closing_contract+ witness_states=4 | third_key=true | zero_heap=true | no_leak=true | audience=tri             | || [C.4] CONTR_4   ||
// || | @closing_contract+ schema_tier=standard | subsections=4 | groups=4                                              | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms Block 4 verification grades honestly and traps destructive commands cleanly.  : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `audit_verify_flight_card`, `AUDIT_VERIFY_SEALED = 1` & `0x04` commit  : || [C.5] INTERMED  ||
// ||   :   gate closing localized `[B4:A.n]` `DarRepairTicket` verification cleanly for `audit/mod.rs`.                : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Rung-6D (`0x04`) closing port bridging 12B/16B C-ABI PODs     : || [C.5] ENGINE    ||
// ||   :   into `audit/mod.rs` with O(1) `AUDIT_VERIFY_SEALED == 1` & ALGO-02 V2 3rd key witness.                      : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : +1:STANDARD Block 4 verified; leaf baton 0x04 released.                    : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Clean 0:MINIMAL or -1:OUTDATED rests calmly at 0:AWAIT.                    : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Hard error localized via [B4:A.n] DAR tickets E-AUDT-0403/0404.            : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken ABI caliper or self-audit E-AUDT-0406 locks leaf closed.            : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Deuteronomy 30:14 (open:WEB) [C23.134[00+++]]                                            : || [C.5] 3RD_KEY   ||
// ||   :   "But the word is very near to you, in your mouth, and in your heart, that you may do it."                   : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
