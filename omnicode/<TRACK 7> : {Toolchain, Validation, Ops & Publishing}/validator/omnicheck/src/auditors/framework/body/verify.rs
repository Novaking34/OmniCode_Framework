// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Rung 6C Body Verifier & DAR             | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/framework/body/verify.rs                                        | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.framework.body.verify                               | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.framework                                                    | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 6C - Block 3 Body Policy Verifier, Test-Leak Guard & Coded DAR Reporter             | || [M.2] LAYER     ||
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
// || | @role          Verify Block 3 Body Order, Test-Leak Prohibition & Emit Coded DIAG_BODY_* Tryte5 DAR Diagnostics | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-6C Verifier Leaf)                            | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(L) Block 3 verification with deterministic coded CheckReport output                            | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0:MINIMAL | IDEAL=+1:STANDARD | MAX=Full Track 0..7 Audit                   | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: body/mod.rs | below: body/{types,scan}, metadata, error, core, rules | out: CLI          | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Emits coded `DIAG_BODY_0301..0306` preserving all existing diagnostic substrings cleanly.     | || [M.6] INVAR 2   ||
// || |                3. Grades `0:MINIMAL` vs `+1:STANDARD` accurately across Shell, Json, Jsonc & Generic files.     | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Ezra 5:8                                                                                       : || [Z:-1] KJV (0)  ||
// ||   :   "Be it known unto the king, that we went into the province of Judea, to the house of the great God, which   : || [Z:-1] KJV_TXT  ||
// ||   :    is builded with great stones, and timber is laid in the walls..."                                          : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web 2 Kings 12:12                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "and to the masons and the stone cutters, and for buying timber and hewn stone to repair the breaches..."   : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C49.235[+++-0]] (Ezra 5:8) | [C40.142[0+-+0]] (2 Kings 12:12) dual-witness coordinates        : || [Z:-1] ANCHOR   ||
// ||   : @principle     Diligent verification inspects every laid timber and repairs Block 3 breaches promptly         : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:9914223c818dd36fa59008e3:f035fc91ef3506650bdd28c18bdf2f2e130883ffe951bdc5      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Confirms each file's main Body holds real implementation work cleanly separated from : || [M.8] HUMAN     ||
// ||   :     setup and test suites, grading honest maturity across every file type.                                    : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `audit_body_with_rules`, `audit_body_file_with_rules`, and          : || [M.8] INTERMED  ||
// ||   :     `audit_body_files` emitting structured `DIAG_BODY_*` DAR repair tickets across all 17 file kinds.         : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Rung-6C (`0x04`) verifier leaf enforcing Y-Space Syntyne body laws    : || [M.8] ENGINE    ||
// ||   :     with 12B FlightCard & 16B `BodyVerifyProofSheet` PODs chained downward over `body::{types,scan}`.         : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Block 3 verifier contract, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.  : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Body Verifier Imports & PODs      | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Rustdoc | O.2 Imports | O.3 Pins | O.4 Verify PODs | O.5 Model | O.6 Gate       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Block 3 Verifier Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Rung-6C (`0x04`) Block 3 policy verifier & localized DAR ticket emitter.          | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc      : Closed `/*! ... */` docs mapping `DIAG_BODY_0301..0306` & DAR rooms. | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Imports    : Strictly below (`error`, `core`, `rules`, `metadata`, `types`, `sc`).| || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable Pins      : Rev 5, baton `0x04` and Rung-6C verifier leaf identifier.            | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Verifier PODs       : `BodyVerifyStatus`, 12B FlightCard & 16B `BodyVerifyProofSheet`.     | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module-Level Multi-Line Rustdoc Header | Z=0 THRESHOLD ]-----------------------------------------------+ || [O.1] DOC_STD   ||
// || | DOC: WHAT - Documents Rung-6C (`0x04`) Block 3 Body verifier, test-leak guard & localized `DarRepairTicket`s.   | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Upgrades bare string errors to structured `[B3:B.n]` DAR tickets across all 16 file kinds cleanly.  | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A multi-line `/*! ... */` window (`<= 96` interior cols, zero rail pollution).        | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_HDR ||
// || | - - [ Group O.1.1.a: Tri-Audience Body Verifier Overview & Localized DAR Codes ] - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Rung-6C (`0x04`) Block 3 Body policy verifier, leakage guard & localized DAR reporter.
 *
 * # Diagnostic & DAR Emission (`CheckReport::push_dar_issue`)
 * - `[E-BODY-0301 | Tryte5 244/0xF4 Rollback]` (`[B3:B.0]`): Missing Block 3 banner or JSON key.
 * - `[E-BODY-0302 | Tryte5 249/0xF9 TrapBounds]` (`[B3:B.0]`): Body frame/open-border drift.
 * - `[E-BODY-0303 | Tryte5 251/0xFB TrapParityCrc]` (`[B3:B.4]`): `@body_contract` drift / DAG.
 * - `[E-BODY-0304 | Tryte5 244/0xF4 Rollback]` (`[B3:B.1]`): Block 2/4/5 or test leakage.
 * - `[E-BODY-0305 | Tryte5 244/0xF4 Rollback]` (`[B3:B.1]`): Class conflict / incomplete hull.
 * - `[E-BODY-0306 | Tryte5 243/0xF3 Halt]` (`[B3:B.0]`): Self-audit or commit law tripwire.
 *
 * # For Everyday Builders & Non-Programmers
 * Grades every file's Block 3 Body honestly (`+1:STANDARD`, `0:MINIMAL`, `-1:OUTDATED`, or
 * `NULL:ERROR`) with exact room coordinates and plain-English recovery hints.
 *
 * # For Systems Programmers & Crate Architects
 * Downward-DAG leaf strictly over `body::{types,scan}`, `metadata`, `rules`, `core`, and `error`
 * releasing leaf baton `0x04` into `body/mod.rs`.
 */                                                                                                                  // | || [O.1] DOC_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward-DAG Import Firewall | Z=0 FIREWALL ]----------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits std `Path` plus downward `core`, `error`, `rules`, `metadata` & `body::{types,scan}`.        | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Locks acyclic Rung-6C verification (`types 0x01 -> scan 0x02 -> verify 0x04`) with zero crates.     | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports; zero glob imports and zero upward dependencies.                             | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Sealed Downward Imports ([MIN/REQ]) ]-------------------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Core, Error, Rules, Metadata & Body-Leaf Seams ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PTH   ||
use crate::auditors::framework::metadata::{JSON_OPEN_CEILING_COLS, MetadataFileKind};                                // | || [O.2] USE_MT    ||
use crate::core::{AuditScope, BodyTier, CheckReport, Severity};                                                      // | || [O.2] USE_CR    ||
use crate::error::{DarRepairTicket, DarRepairTier, OmniDiagCode};                                                    // | || [O.2] USE_ERR   ||
use crate::rules::RuleSet;                                                                                           // | || [O.2] USE_RUL   ||
use super::scan::{BODY_SCAN_SEALED, body_scan_static_proof, extract_body_profile_inner};                             // | || [O.2] USE_SCN   ||
use super::types::{                                                                                                  // | || [O.2] USE_TY0   ||
    BODY_TYPES_SEALED, BodyAssessment, BodyContractProfile, DIAG_BODY_BANNER_MISSING,                                // | || [O.2] USE_TY1   ||
    DIAG_BODY_CONTRACT_DRIFT, DIAG_BODY_GEOMETRY_DRIFT, DIAG_BODY_CLASS_CONFLICT,                                    // | || [O.2] USE_TY2   ||
    DIAG_BODY_TEST_LEAK, body_types_static_proof,                                                                    // | || [O.2] USE_TY3   ||
};                                                                                                                 // ==| || [O.2] USE_TYE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Verifier Revision & Baton Pins | Z=0 PINS ]--------------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x04` and Rung-6C verifier leaf module identifier.                         | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors intra-capsule `0x01 | 0x02 | 0x04 == 0x07` rollup inside `body/mod.rs`.                     | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified statically by Block 4 `A.1` const calipers.                                                | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Verifier Module Identity, Revision & Baton Constants ([MIN/REQ]) ]--------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: `BODY_VERIFY_MODULE_ID`, `BODY_VERIFY_REV` & `BODY_VERIFY_BATON_BIT` ] - - - - - - - - -   | || [GRP] O.3.1.a   ||
/**
 * Canonical dot-separated leaf identifier matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Non-empty static string pinned by Block 4 static proof and Block 5 `can_commit_body_verify`.
 *
 * # Diagnostic & DAR Codes
 * Empty identifier halts verifier baton commit with `[E-BODY-0306 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_ID    ||
pub const BODY_VERIFY_MODULE_ID: &str =                                                                              // | || [O.3] ID_0      ||
    "omnicode.track7.validator.omnicheck.auditors.framework.body.verify";                                          // ==| || [PIN] MOD_ID    ||
/**
 * Interface revision pin for `body::verify` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed at `5` matching Block 1 `@interface_rev Rev 5`; verified statically in Block 4.
 *
 * # Diagnostic & DAR Codes
 * Revision drift triggers `[E-BODY-0306 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const BODY_VERIFY_REV: u32 = 5;                                                                                // ==| || [PIN] REV=5     ||
/**
 * Intra-capsule leaf baton bit owned by `body::verify` (`0x04`).
 *
 * # Value & Invariants
 * Bit `2` (`0x04`) of `BODY_FULL_MASK` (`0x07`); released strictly by
 * [`commit_body_verify_baton`].
 *
 * # Diagnostic & DAR Codes
 * Missing bit fails `BODY_FULL_MASK` inside `body::mod` with
 * `[E-BODY-0306 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const BODY_VERIFY_BATON_BIT: u32 = 0x04;                                                                       // ==| || [PIN] BIT=0x04  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Verifier Quad-State Status & 12B/16B Proof PODs | Z=0 ONTOLOGY ]---------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `BodyVerifyStatus`, 12B `BodyVerifyFlightCard` & 16B `BodyVerifyProofSheet`.                | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Gives `body/mod.rs` and `framework/mod.rs` zero-heap Block 3 verification telemetry.                | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Fixed `#[repr(C)]` PODs pinned strictly to `12` and `16` bytes in Block 4 `A.1`.                    | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Verifier T4 Status, 12B Flight Card & 16B Proof Sheet ([STD]) ]------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: `BodyVerifyStatus`, `BodyVerifyFlightCard` & `BodyVerifyProofSheet` ] - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 outcome for `body::verify` Block 3 policy grading (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed = 1`: `BodyTier::Standard` verified with zero hard errors.
 * - `Await = 0`: clean `BodyTier::Minimal` or `BodyTier::AlignedOutdated` resting cleanly.
 * - `Rollback = -1`: `BodyTier::Misaligned` emitting localized `DIAG_BODY_0301..0305` tickets.
 * - `Halt = -2`: lower-leaf interlock or verifier self-audit failure.
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` single-byte signed discriminant carried directly inside `BodyVerifyFlightCard`.
 *
 * # Invariants
 * Discriminants map strictly to Track 0 quad-state signs (`+1`, `0`, `-1`, `-2`).
 *
 * # Diagnostic & DAR Codes
 * - `Rollback (-1)`: `[E-BODY-0301..0305]` localized `[B3:B.n]` tickets.
 * - `Halt (-2)`: `[E-BODY-0306 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum BodyVerifyStatus {                                                                                          // | || [O.4] ST_DEF    ||
    /**
     * Block 3 graded `+1:STANDARD` cleanly with zero hard errors (`+1:PROCEED`).
     */                                                                                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Clean `0:MINIMAL` or `-1:OUTDATED` Block 3 resting with zero errors (`0:AWAIT`).
     */                                                                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Hard Block 3 errors emitted via localized `[E-BODY-0301..0305]` DAR tickets.
     */                                                                                                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Lower-leaf interlock or verifier self-audit failure (`[E-BODY-0306 | Tryte5 243/0xF3]`).
     */                                                                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding `body::verify` Flight Card POD emitted in Block 5.
 *
 * # Fields
 * `error_count`, `gap_count`, `macro_cpi`, `micro_si`, `leak_free`, and `reserved`.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact `12` bytes, alignment `4`, zero hidden padding:
 * `u32 (4B) + u32 (4B) + i8 (1B) + i8 (1B) + u8 (1B) + u8 (1B) = 12B`.
 *
 * # Invariants
 * Synthesized once (`1x`) from [`body_verify_proof_sheet`]; `reserved` must remain `0`.
 *
 * # Diagnostic & DAR Codes
 * Projected onto `"CLEAR"`, `[E-BODY-0303 | Tryte5 251/0xFB TrapParityCrc]`, or
 * `[E-BODY-0306 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct BodyVerifyFlightCard {                                                                                    // | || [O.4] FC_DEF    ||
    /**
     * `1` if `BodyTier::Misaligned`, else `0`.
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
     * `1` when zero Block 2/4/5 or unit-test leakages occurred, else `0`.
     */                                                                                                              // | || [O.4] FC_D5     ||
    pub leak_free: u8,                                                                                               // | || [POD] NO_LEAK   ||
    /**
     * Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_D6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding `body::verify` Proof Sheet POD synthesized in `A.5`.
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
 * Interlocks downward on `BODY_TYPES_SEALED == 1` and `BODY_SCAN_SEALED == 1`, locking
 * `earned_baton` non-zero (`0x04` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 *
 * # Diagnostic & DAR Codes
 * Encodes `escalation_code = 306` (`[E-BODY-0306 | Tryte5 243/0xF3 Halt]`) on halt or `303`
 * (`[E-BODY-0303 | Tryte5 251/0xFB TrapParityCrc]`) on rollback.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct BodyVerifyProofSheet {                                                                                    // | || [O.4] PS_DEF    ||
    /**
     * Earned baton word (`BODY_VERIFY_BATON_BIT = 0x04` in high 16 bits, else `0`).
     */                                                                                                              // | || [O.4] PS_D1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold).
     */                                                                                                              // | || [O.4] PS_D2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * DAR escalation subcode (`0` none, `303` rollback, `306` halt).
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
// ||   : For Everyday Builders: Turns Block 3 checks into clear grades and localized plain-English repair tickets.     : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Enforces Block 3 class, DAG, no_leak & 4-grain policy across all 16 kinds and    : || [O.5] INTERMED  ||
// ||   :   emits structured `[B3:B.n]` `DarRepairTicket`s (`DIAG_BODY_0301..0305`) via `push_dar_issue`.               : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-6C (`0x04`) verifier leaf strictly downward over `types` (`0x01`)  : || [O.5] ENGINE    ||
// ||   :   and `scan` (`0x02`) with exact 12B/16B `#[repr(C)]` proof PODs feeding `body/mod.rs`.                       : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Body Policy & Localized DAR Emission      | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] Public APIs | [B.2] Four-Grain Gaps | [B.3] DAR Finalizer | [B.4] WHY/Contract  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Verifier Map (class=rust_body.lib | B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 MAP ]-----+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Public Entrypoints : `audit_body_with_rules` & `audit_body_scoped` (`Whole|Block`).          | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Four-Grain Gaps    : Complete Block 3 gap collector across all 16 file kinds & 4 grains.     | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   DAR Finalizer      : Localized `DarRepairTicket::for_framework_room` (`[B3:B.n]`) & eval.    | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Aud WHY & Gate : Strict zero-`#[test]` Body boundary + `@body_contract`.                 | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Public Block 3 Body Verification Entrypoints | Z=0 API ]--------------------------------------+ || [B.1] API       ||
// || | DOC: WHAT - Exposes `audit_body_with_rules` and `audit_body_scoped` grading Block 3 into `BodyTier`.            | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Preserves 100% of existing caller signatures while emitting localized `[B3:B.n]` DAR tickets.       | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Calls `extract_body_profile_inner`, grades hard errors/gaps & records `[BODY]` tier on `report`.    | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `audit_body_with_rules` & `audit_body_scoped` ([MIN/REQ]) ]---------------------------------------- | || [B.1.1] ENTRY   ||
// || | - - [ Group B.1.1.a: Whole-File & Scoped Block 3 Verification ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Audits Block 3 Body metabolism for one file in whole-file mode, emitting localized
 * [`DarRepairTicket`] errors (`DIAG_BODY_0301..0305`) on `NULL:ERROR` violations and recording
 * `[BODY]` tier counters cleanly on `report`.
 *
 * # Arguments
 * - `path`: Source file path attached to emitted [`CheckReport`] diagnostics.
 * - `text`: Full UTF-8 source buffer to inspect.
 * - `kind`: Detected [`MetadataFileKind`] steering 4-grain Block 3 policy.
 * - `rules`: Active [`RuleSet`] governing framing, contracts, and leak guards.
 * - `report`: Mutable [`CheckReport`] receiving DAR issues and `[BODY]` tier counters.
 *
 * # Returns
 * Complete [`BodyAssessment`] holding graded [`BodyTier`], extracted [`BodyContractProfile`],
 * and itemized upgrade debt `gaps`.
 *
 * # Panics & Invariants
 * Delegates directly to [`audit_body_scoped`] with `AuditScope::WholeFile`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-BODY-0301 | Tryte5 244/0xF4 Rollback]`: Missing Block 3 Body banner or JSON key.
 * - `[E-BODY-0302 | Tryte5 249/0xF9 TrapBounds]`: Body frame, org-chart, or JSON comment error.
 * - `[E-BODY-0303 | Tryte5 251/0xFB TrapParityCrc]`: `@body_contract` drift or upward DAG.
 * - `[E-BODY-0304 | Tryte5 244/0xF4 Rollback]`: Block 2/4/5 or unit-test leakage inside Body.
 * - `[E-BODY-0305 | Tryte5 244/0xF4 Rollback]`: Class conflict or incomplete framed Body hull.
 */                                                                                                                  // | || [B.1] DOC_AUD   ||
pub fn audit_body_with_rules(                                                                                        // | || [B.1] FN_AUD    ||
    path: &Path, text: &str, kind: MetadataFileKind, rules: &RuleSet, report: &mut CheckReport,                      // | || [B.1] AUD_A1    ||
) -> BodyAssessment {                                                                                                // | || [B.1] AUD_SIG   ||
    audit_body_scoped(path, text, kind, rules, AuditScope::WholeFile, report)                                      // ==| || [B.1] AUD_RET   ||
}                                                                                                                    // | || [B.1] FN_AUDE   ||
/**
 * Audits Block 3 Body metabolism with explicit whole-file vs block-unit [`AuditScope`],
 * emitting localized `[B3:B.n]` [`DarRepairTicket`]s through [`CheckReport::push_dar_issue`].
 *
 * # Arguments
 * - `path`: Source file path attached to emitted [`CheckReport`] diagnostics.
 * - `text`: Full UTF-8 source buffer to inspect.
 * - `kind`: Detected [`MetadataFileKind`] steering 4-grain Block 3 policy.
 * - `rules`: Active [`RuleSet`] governing framing, leakage, and honesty checks.
 * - `scope`: [`AuditScope`] selecting whole-file vs single-block-unit scanning.
 * - `report`: Mutable [`CheckReport`] receiving DAR tickets and `[BODY]` tier counts.
 *
 * # Returns
 * Complete [`BodyAssessment`] pairing graded [`BodyTier`], [`BodyContractProfile`], and `gaps`.
 *
 * # Panics & Invariants
 * Single-pass extraction followed by deterministic gap collection and DAR finalization; never
 * panics.
 *
 * # Diagnostic & DAR Codes
 * Emits `[E-BODY-0301..0305]` (`Tryte5 244/0xF4 Rollback`, `249/0xF9 TrapBounds`,
 * `251/0xFB TrapParityCrc`) mapped onto `[B3:B.0]`, `[B3:B.1]`, and `[B3:B.4]`.
 */                                                                                                                  // | || [B.1] DOC_SCP   ||
pub fn audit_body_scoped(                                                                                            // | || [B.1] FN_SCP    ||
    path: &Path, text: &str, kind: MetadataFileKind, rules: &RuleSet,                                                // | || [B.1] SCP_A1    ||
    scope: AuditScope, report: &mut CheckReport,                                                                     // | || [B.1] SCP_A1B   ||
) -> BodyAssessment {                                                                                                // | || [B.1] SCP_SIG   ||
    let profile = extract_body_profile_inner(Some(path), text, kind, rules, scope);                                  // | || [B.1] SCP_EX    ||
    let mut hard_errors: Vec<(Option<usize>, OmniDiagCode, String, &'static str)> = Vec::new();                      // | || [B.1] SCP_HE    ||
    let mut gaps: Vec<String> = Vec::new();                                                                          // | || [B.1] SCP_GP    ||
    if rules.require_5block && rules.body_require_block3 && !profile.has_block3_banner {                             // | || [B.1] SCP_B30   ||
        hard_errors.push((None, DIAG_BODY_BANNER_MISSING,                                                            // | || [B.1] SCP_B31   ||
            "Missing BLOCK 3: BODY BLOCK envelope banner".into(),                                                    // | || [B.1] SCP_B31B  ||
            "Add BLOCK 3: BODY BLOCK banner or \"block_3_body\" root key"));                                         // | || [B.1] SCP_B32   ||
    }                                                                                                                // | || [B.1] SCP_B3E   ||
    for (line_no, msg) in &profile.frame_geometry_errors {                                                           // | || [B.1] SCP_FG0   ||
        hard_errors.push((Some(*line_no), DIAG_BODY_GEOMETRY_DRIFT, msg.clone(),                                     // | || [B.1] SCP_FG1   ||
            "Align Block 3 framing width, B.0 room order, or comment rules"));                                       // | || [B.1] SCP_FG2   ||
    }                                                                                                                // | || [B.1] SCP_FGE   ||
    for (line_no, msg) in &profile.cargo_body_forbidden_tables {                                                     // | || [B.1] SCP_CB0   ||
        hard_errors.push((Some(*line_no), DIAG_BODY_TEST_LEAK, msg.clone(),                                          // | || [B.1] SCP_CB1   ||
            "Keep only valid Cargo tables inside Cargo-strict Block 3"));                                            // | || [B.1] SCP_CB2   ||
    }                                                                                                                // | || [B.1] SCP_CBE   ||
    let enforce_leak = profile.has_140_frame                                                                         // | || [B.1] SCP_EL0   ||
        || profile.declared_contract.get("no_leak").map(String::as_str) == Some("true");                             // | || [B.1] SCP_EL1   ||
    if rules.body_forbid_block_leakage && enforce_leak {                                                             // | || [B.1] SCP_LK0   ||
        for (line_no, msg) in &profile.leakage_violations {                                                          // | || [B.1] SCP_LK1   ||
            hard_errors.push((Some(*line_no), DIAG_BODY_TEST_LEAK, msg.clone(),                                      // | || [B.1] SCP_LK2   ||
                "Relocate Block 2/4/5 sections, tests, or entrypoints out of Block 3"));                             // | || [B.1] SCP_LK3   ||
        }                                                                                                            // | || [B.1] SCP_LK4   ||
    }                                                                                                                // | || [B.1] SCP_LKE   ||
    if rules.body_require_contract_honesty {                                                                         // | || [B.1] SCP_CH0   ||
        for c in &profile.contradictions {                                                                           // | || [B.1] SCP_CH1   ||
            hard_errors.push((None, DIAG_BODY_CONTRACT_DRIFT, c.clone(),                                             // | || [B.1] SCP_CH2   ||
                "Reconcile @body_contract claims with live Block 3 code"));                                          // | || [B.1] SCP_CH3   ||
        }                                                                                                            // | || [B.1] SCP_CH4   ||
    }                                                                                                                // | || [B.1] SCP_CHE   ||
    collect_body_gaps(kind, rules, &profile, &mut hard_errors, &mut gaps);                                           // | || [B.1] SCP_GAP   ||
    finalize_body_assessment(path, kind, rules, profile, hard_errors, gaps, report)                                // ==| || [B.1] SCP_FIN   ||
}                                                                                                                    // | || [B.1] FN_SCPE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Four-Grain Body Gap Collector & v0.2.0 Schema Policy | Z=0 POLICY ]-------------------------+ || [B.2] POLICY    ||
// || | DOC: WHAT - Collects Block 3 upgrade debt gaps across Code, Shell, Pure JSON, JSONC, Docs & Generic files.      | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves every existing Rev-5/v0.2.0 Body rule while grading Shell, JSON, JSONC & Generic cleanly. | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Dispatches JSON/Generic early, checks Vault/Open-Border hulls & v0.2.0 subclass/audience debt.      | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `collect_body_gaps` & `collect_v02_body_gaps` ([MIN/REQ]) ]---------------------------------------- | || [B.2.1] POLICY  ||
// || | - - [ Group B.2.1.a: Multi-Grain Gap Sweeper & v0.2.0 Schema Debt Classifier ] - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Collects Block 3 upgrade debt gaps and incomplete-hull hard errors across all 4 grains.
 *
 * # Arguments
 * - `kind`: Detected [`MetadataFileKind`] dispatching Json, Generic, Vault, or Open-Border.
 * - `rules`: Active [`RuleSet`] thresholds (`vault_cols`, org-chart, dual-audience, contracts).
 * - `profile`: Extracted [`BodyContractProfile`] under policy evaluation.
 * - `hard_errors`: Mutable buffer receiving incomplete framed Body Image errors.
 * - `gaps`: Mutable buffer receiving itemized upgrade debt strings.
 *
 * # Returns
 * `()` after appending all applicable hard errors and upgrade debt entries in deterministic
 * order.
 *
 * # Panics & Invariants
 * Delegates framed zero-hard-error files into `collect_v02_body_gaps`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Escalates incomplete framed non-Shell/non-JSONC hulls to
 * `[E-BODY-0305 | Tryte5 244/0xF4 Rollback]` (`DIAG_BODY_CLASS_CONFLICT`).
 */                                                                                                                  // | || [B.2] DOC_CBG   ||
fn collect_body_gaps(                                                                                                // | || [B.2] FN_CBG    ||
    kind: MetadataFileKind, rules: &RuleSet, profile: &BodyContractProfile,                                          // | || [B.2] CBG_A1    ||
    hard_errors: &mut Vec<(Option<usize>, OmniDiagCode, String, &'static str)>,                                      // | || [B.2] CBG_A2    ||
    gaps: &mut Vec<String>,                                                                                          // | || [B.2] CBG_A2B   ||
) {                                                                                                                  // | || [B.2] CBG_SIG   ||
    if kind == MetadataFileKind::Json {                                                                              // | || [B.2] CBG_JS0   ||
        if !profile.has_org_chart { gaps.push("json-std:b0_order_map".into()); }                                     // | || [B.2] CBG_JS1   ||
        if profile.declared_contract.is_empty() { gaps.push("json-std:body_contract".into()); }                      // | || [B.2] CBG_JS2   ||
        if !profile.has_tri_audience { gaps.push("json-std:tri_audience".into()); }                                  // | || [B.2] CBG_JS3   ||
        return;                                                                                                      // | || [B.2] CBG_JSR   ||
    }                                                                                                                // | || [B.2] CBG_JSE   ||
    if kind == MetadataFileKind::Generic {                                                                           // | || [B.2] CBG_GN0   ||
        if profile.declared_contract.is_empty() {                                                                    // | || [B.2] CBG_GN1   ||
            gaps.push("body-contract (@body_contract declaration)".into());                                          // | || [B.2] CBG_GN2   ||
        }                                                                                                            // | || [B.2] CBG_GN3   ||
        if !profile.has_tri_audience { gaps.push("generic-std:tri-audience".into()); }                               // | || [B.2] CBG_GN4   ||
        return;                                                                                                      // | || [B.2] CBG_GNR   ||
    }                                                                                                                // | || [B.2] CBG_GNE   ||
    if !kind.supports_vault_140() {                                                                                  // | || [B.2] CBG_NV0   ||
        if rules.body_require_contract && profile.declared_contract.is_empty() {                                     // | || [B.2] CBG_NV1   ||
            gaps.push("body-contract (@body_contract declaration)".into());                                          // | || [B.2] CBG_NV2   ||
        }                                                                                                            // | || [B.2] CBG_NV3   ||
        return;                                                                                                      // | || [B.2] CBG_NVR   ||
    }                                                                                                                // | || [B.2] CBG_NVE   ||
    if rules.body_require_frame_140 && !profile.has_140_frame {                                                      // | || [B.2] CBG_FR0   ||
        gaps.push(format!(                                                                                           // | || [B.2] CBG_FR1   ||
            "frame-{} (missing Option A {}-col Block 3 Card)",                                                       // | || [B.2] CBG_FR1B  ||
            rules.vault_cols, rules.vault_cols));                                                                    // | || [B.2] CBG_FR1C  ||
    }                                                                                                                // | || [B.2] CBG_FRE   ||
    if rules.body_require_org_chart && !profile.has_org_chart {                                                      // | || [B.2] CBG_OC0   ||
        gaps.push("org-chart-b0 (missing B.0 navigation map)".into());                                               // | || [B.2] CBG_OC1   ||
    }                                                                                                                // | || [B.2] CBG_OCE   ||
    if rules.body_require_non_empty && (profile.rooms_found.is_empty() || !profile.has_content) {                    // | || [B.2] CBG_RM0   ||
        gaps.push("rooms-b1-bn (missing monotonic B.1..B.N cogs)".into());                                           // | || [B.2] CBG_RM1   ||
    }                                                                                                                // | || [B.2] CBG_RME   ||
    if !profile.is_open_border_doc {                                                                                 // | || [B.2] CBG_Z0    ||
        for z in &rules.meta_z_markers {                                                                             // | || [B.2] CBG_Z1    ||
            if !profile.z_markers_found.contains(z) { gaps.push(format!("z-relief:{z}")); }                          // | || [B.2] CBG_Z2    ||
        }                                                                                                            // | || [B.2] CBG_Z3    ||
        if rules.body_require_flow_gate && !profile.has_flow_gate {                                                  // | || [B.2] CBG_FG0   ||
            gaps.push("flow-gate (PROTO / BODY --> AUDIT)".into());                                                  // | || [B.2] CBG_FG1   ||
        }                                                                                                            // | || [B.2] CBG_FGE   ||
    }                                                                                                                // | || [B.2] CBG_ZE    ||
    if rules.body_require_dual_audience && !profile.has_dual_audience {                                              // | || [B.2] CBG_DA0   ||
        gaps.push("dual-audience-body (Everyday + Systems WHY)".into());                                             // | || [B.2] CBG_DA1   ||
    }                                                                                                                // | || [B.2] CBG_DAE   ||
    if rules.body_require_contract && profile.declared_contract.is_empty() {                                         // | || [B.2] CBG_CT0   ||
        gaps.push("body-contract (@body_contract declaration)".into());                                              // | || [B.2] CBG_CT1   ||
    }                                                                                                                // | || [B.2] CBG_CTE   ||
    let pre_v02_asm = kind == MetadataFileKind::Asm && profile.declared_contract.is_empty();                         // | || [B.2] CBG_IHA   ||
    if profile.has_140_frame && !gaps.is_empty() && !pre_v02_asm                                                     // | || [B.2] CBG_IH0   ||
        && !matches!(                                                                                                // | || [B.2] CBG_IH1   ||
            kind, MetadataFileKind::Shell | MetadataFileKind::Jsonc                                                  // | || [B.2] CBG_IH1B  ||
                | MetadataFileKind::Yaml | MetadataFileKind::Modelfile                                               // | || [B.2] CBG_IH1C  ||
        )                                                                                                            // | || [B.2] CBG_IH1D  ||
    {                                                                                                                // | || [B.2] CBG_IH2   ||
        hard_errors.push((None, DIAG_BODY_CLASS_CONFLICT, format!(                                                   // | || [B.2] CBG_IH3   ||
            "Incomplete {}-col Body Image missing: {}",                                                              // | || [B.2] CBG_IH4   ||
            profile.detected_vault_cols, gaps.join(", ")),                                                           // | || [B.2] CBG_IH4B  ||
            "Populate missing Block 3 B.0..B.N cogs, Z-relief, and @body_contract"));                                // | || [B.2] CBG_IH5   ||
    }                                                                                                                // | || [B.2] CBG_IHE   ||
    if profile.has_140_frame && hard_errors.is_empty() {                                                             // | || [B.2] CBG_V20   ||
        collect_v02_body_gaps(kind, rules, profile, gaps);                                                           // | || [B.2] CBG_V21   ||
    }                                                                                                                // | || [B.2] CBG_V2E   ||
}                                                                                                                    // | || [B.2] FN_CBGE   ||
/**
 * Appends `v0.2.0-dev` Block 3 schema-debt gaps for framed files with zero hard errors.
 *
 * # Arguments
 * - `kind`: Detected [`MetadataFileKind`] selecting dotted-subclass and code-only rules.
 * - `rules`: Active [`RuleSet`] governing `vault_cols`, co-located docs, and subsections.
 * - `profile`: Extracted [`BodyContractProfile`] for a framed Block 3 hull.
 * - `gaps`: Mutable buffer receiving transitional-hull, `[PROTO]`, doc, subclass, and
 *   tri-audience debt entries.
 *
 * # Returns
 * `()` after recording all `v0.2.0` alignment gaps.
 *
 * # Panics & Invariants
 * Never emits hard errors; only classifies `AlignedOutdated` vs `Minimal` vs `Standard` debt.
 *
 * # Diagnostic & DAR Codes
 * Pure debt classifier producing `0` `[E-BODY-0301..0306]` hard diagnostics.
 */                                                                                                                  // | || [B.2] DOC_V02   ||
fn collect_v02_body_gaps(                                                                                            // | || [B.2] FN_V02    ||
    kind: MetadataFileKind, rules: &RuleSet, profile: &BodyContractProfile, gaps: &mut Vec<String>,                  // | || [B.2] V02_A1    ||
) {                                                                                                                  // | || [B.2] V02_SIG   ||
    let open_cols = body_open_ceiling(kind, rules);                                                                  // | || [B.2] V02_OC    ||
    let matched_ob = profile.is_open_border_doc && profile.detected_vault_cols == open_cols;                         // | || [B.2] V02_MOB   ||
    if !matched_ob && profile.detected_vault_cols != 0                                                               // | || [B.2] V02_TR0   ||
        && profile.detected_vault_cols != rules.vault_cols                                                           // | || [B.2] V02_TR0B  ||
    {                                                                                                                // | || [B.2] V02_TR0C  ||
        gaps.push(format!(                                                                                           // | || [B.2] V02_TR1   ||
            "frame-{} (transitional {}-col hull; upgrade to Option A {}+1 LF = {} B)",                               // | || [B.2] V02_TR1B  ||
            rules.vault_cols, profile.detected_vault_cols, rules.vault_cols, rules.vault_cols + 1));                 // | || [B.2] V02_TR2   ||
    }                                                                                                                // | || [B.2] V02_TRE   ||
    if !profile.is_open_border_doc && profile.has_legacy_exec_flow && !profile.has_proto_flow {                      // | || [B.2] V02_EX0   ||
        gaps.push("flow-proto (legacy [EXEC] flow marker; upgrade to [PROTO] SYNTYNE)".into());                      // | || [B.2] V02_EX1   ||
    }                                                                                                                // | || [B.2] V02_EXE   ||
    if kind != MetadataFileKind::Adoc && !profile.is_open_border_doc                                                 // | || [B.2] V02_SH0   ||
        && !profile.org_chart_rooms.is_empty()                                                                       // | || [B.2] V02_SH0B  ||
        && profile.org_chart_rooms.iter().all(|(_, s)| s.is_none())                                                  // | || [B.2] V02_SH1   ||
    { gaps.push("org-chart-shapes (legacy B.0 missing [Square]/<Triangle>/{Circle} tags)".into()); }                 // | || [B.2] V02_SHE   ||
    if matches!(kind, MetadataFileKind::Toml | MetadataFileKind::Cmake | MetadataFileKind::Makefile                  // | || [B.2] V02_CD0   ||
        | MetadataFileKind::C | MetadataFileKind::Rust                                                               // | || [B.2] V02_CD1   ||
        | MetadataFileKind::Go | MetadataFileKind::Shell                                                             // | || [B.2] V02_CD1B  ||
        | MetadataFileKind::Asm | MetadataFileKind::Ld | MetadataFileKind::Systemd)                                  // | || [B.2] V02_CD1C  ||
    {                                                                                                                // | || [B.2] V02_CD2   ||
        if !profile.declared_contract.contains_key("class") {                                                        // | || [B.2] V02_CL    ||
            gaps.push("body-class (missing class=... in @body_contract)".into());                                    // | || [B.2] V02_CL1   ||
        }                                                                                                            // | || [B.2] V02_CLE   ||
        if rules.body_require_colocated_doc && !profile.working_rooms_missing_doc.is_empty() {                       // | || [B.2] V02_DM    ||
            gaps.push(format!("colocated-doc (rooms {:?} missing DOC: WHAT/WHY/HOW)",                                // | || [B.2] V02_DM1   ||
                profile.working_rooms_missing_doc));                                                                 // | || [B.2] V02_DM2   ||
        }                                                                                                            // | || [B.2] V02_DME   ||
        if rules.body_require_colocated_doc && profile.has_detached_doc_subbox {                                     // | || [B.2] V02_DD    ||
            gaps.push(concat!("detached-doc (legacy floating `+ - [ DOC: ... ] - +` sub-box; ",                      // | || [B.2] V02_DD1   ||
                "weld DOC: WHAT/WHY/HOW inside Z=0 room)").into());                                                  // | || [B.2] V02_DD2   ||
        }                                                                                                            // | || [B.2] V02_DDE   ||
        let skip_sub = matches!(profile.declared_contract.get("archetype").map(String::as_str),                      // | || [B.2] V02_SS0   ||
            Some("pure_types" | "documentation"));                                                                   // | || [B.2] V02_SS1   ||
        if rules.body_require_subsections && !skip_sub                                                               // | || [B.2] V02_SS2   ||
            && !profile.working_rooms_missing_subsections.is_empty()                                                 // | || [B.2] V02_SS2B  ||
        {                                                                                                            // | || [B.2] V02_SS2C  ||
            gaps.push(format!("minimal:subsections (working rooms {:?} missing B.x.y subsections)",                  // | || [B.2] V02_SS3   ||
                profile.working_rooms_missing_subsections));                                                         // | || [B.2] V02_SS4   ||
        }                                                                                                            // | || [B.2] V02_SSE   ||
        if !profile.blank_gutter_lines.is_empty() {                                                                  // | || [B.2] V02_BG0   ||
            gaps.push(format!(                                                                                       // | || [B.2] V02_BG10  ||
                concat!("blank-gutter ({} line(s) carry empty `||                 ||` ",                             // | || [B.2] V02_BG1A  ||
                "right gutters)"), profile.blank_gutter_lines.len()));                                               // | || [B.2] V02_BG1B  ||
        }                                                                                                            // | || [B.2] V02_BGE   ||
    }                                                                                                                // | || [B.2] V02_CDE   ||
    if kind == MetadataFileKind::C && profile.observed_c_magic_literals > 0 {                                        // | || [B.2] V02_MG0   ||
        gaps.push(format!(concat!("magic-literals ({} bare numeric literal(s) in Block 3; ",                         // | || [B.2] V02_MG1A  ||
            "hoist hard constants into Block 2)"), profile.observed_c_magic_literals));                              // | || [B.2] V02_MG1B  ||
    }                                                                                                                // | || [B.2] V02_MGE   ||
    if matches!(kind, MetadataFileKind::Toml | MetadataFileKind::Slate | MetadataFileKind::Frame                     // | || [B.2] V02_K0    ||
        | MetadataFileKind::Tablet | MetadataFileKind::Cmake | MetadataFileKind::Makefile                            // | || [B.2] V02_K1    ||
        | MetadataFileKind::C | MetadataFileKind::Rust                                                               // | || [B.2] V02_K2    ||
        | MetadataFileKind::Go | MetadataFileKind::Shell                                                             // | || [B.2] V02_K2B   ||
        | MetadataFileKind::Asm | MetadataFileKind::Ld)                                                              // | || [B.2] V02_K2C   ||
    {                                                                                                                // | || [B.2] V02_KB    ||
        if let Some(cls) = profile.declared_class() {                                                                // | || [B.2] V02_KC0   ||
            if kind == MetadataFileKind::Tablet && !cls.starts_with("tablet_body.") {                                // | || [B.2] V02_KC1   ||
                gaps.push(format!(                                                                                   // | || [B.2] V02_KC2   ||
                    "legacy:v0.2-tablet-class (upgrade class={cls} to tablet_body.<subclass>)"));                    // | || [B.2] V02_KC2B  ||
            } else if kind == MetadataFileKind::Makefile && !cls.starts_with("makefile_body.") {                     // | || [B.2] V02_KC3   ||
                gaps.push(format!(concat!(                                                                           // | || [B.2] V02_KC4   ||
                    "legacy:v0.2-makefile-class ",                                                                   // | || [B.2] V02_KC4B  ||
                    "(upgrade class={} to makefile_body.<hub|fwd>)"), cls));                                         // | || [B.2] V02_KC4C  ||
            } else if !cls.contains('.') {                                                                           // | || [B.2] V02_KC5   ||
                gaps.push(format!(concat!(                                                                           // | || [B.2] V02_KC6   ||
                    "legacy:v0.2-subclass ",                                                                         // | || [B.2] V02_KC6B  ||
                    "(upgrade bare class={} to dotted <root>.<subclass>)"), cls));                                   // | || [B.2] V02_KC6C  ||
            }                                                                                                        // | || [B.2] V02_KC7   ||
        } else if matches!(                                                                                          // | || [B.2] V02_KC8   ||
            kind, MetadataFileKind::Slate | MetadataFileKind::Frame | MetadataFileKind::Tablet                       // | || [B.2] V02_KC8B  ||
        ) {                                                                                                          // | || [B.2] V02_KC8C  ||
            gaps.push(concat!(                                                                                       // | || [B.2] V02_KC9   ||
                "legacy:v0.2-subclass ",                                                                             // | || [B.2] V02_KC9B  ||
                "(declare dotted class=<root>.<subclass> in @body_contract)",                                        // | || [B.2] V02_KC9C  ||
            ).into());                                                                                               // | || [B.2] V02_KC9D  ||
        }                                                                                                            // | || [B.2] V02_KCE   ||
        let tier = profile.declared_contract.get("schema_tier").map(|v| v.to_ascii_lowercase());                     // | || [B.2] V02_KT    ||
        match tier.as_deref() {                                                                                      // | || [B.2] V02_KTM   ||
            None => gaps.push(concat!(                                                                               // | || [B.2] V02_KTN0  ||
                "legacy:v0.2-schema-tier (declare schema_tier=minimum|standard|extended ",                           // | || [B.2] V02_KTN0B ||
                "in @body_contract)").into()),                                                                       // | || [B.2] V02_KTN1  ||
            Some("minimum") => gaps.push(                                                                            // | || [B.2] V02_KTM1  ||
                "minimal:schema-tier-minimum (explicit v0.2.0 minimum schema tier)".into()),                         // | || [B.2] V02_KTM2  ||
            Some(_) => {}                                                                                            // | || [B.2] V02_KTO   ||
        }                                                                                                            // | || [B.2] V02_KTME  ||
        let aud = profile.declared_contract.get("audience").map(|v| v.to_ascii_lowercase());                         // | || [B.2] V02_KA    ||
        if tier.as_deref() != Some("minimum")                                                                        // | || [B.2] V02_KA0   ||
            && (aud.as_deref() != Some("tri") || !profile.has_tri_audience)                                          // | || [B.2] V02_KA0B  ||
        {                                                                                                            // | || [B.2] V02_KA0C  ||
            gaps.push(concat!(                                                                                       // | || [B.2] V02_KA1   ||
                "legacy:v0.2-tri-audience ",                                                                         // | || [B.2] V02_KA1B  ||
                "(upgrade Block 3 WHY & @body_contract to audience=tri)",                                            // | || [B.2] V02_KA1C  ||
            ).into());                                                                                               // | || [B.2] V02_KA1D  ||
        }                                                                                                            // | || [B.2] V02_KAE   ||
    }                                                                                                                // | || [B.2] V02_KE    ||
}                                                                                                                    // | || [B.2] FN_V02E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Localized DAR Ticket Finalizer & Status Evaluator | Z=0 FINALIZER ]---------------------------+ || [B.3] FINALIZE  ||
// || | DOC: WHAT - Maps Block 3 hard faults onto `[B3:B.n]` `DarRepairTicket`s & projects `BodyVerifyStatus`.          | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Every Block 3 error emits both Tryte5 DAR code + localized `[B3:B.n]` room + plain recovery hint.   | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `DarRepairTicket::for_framework_room` + `report.push_dar_issue` & grades `BodyTier`.          | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `finalize_body_assessment` & `eval_body_verify_status` ([MIN/REQ]) ]------------------------------- | || [B.3.1] FIN     ||
// || | - - [ Group B.3.1.a: DAR Room Mapping, Finalizer & T4 Verifier Status ] - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Resolves the expected open-border column ceiling for Block 3 documents and JSONC configs.
 *
 * # Arguments
 * - `kind`: Detected [`MetadataFileKind`] selecting Markdown, JSONC, or AsciiDoc ceiling.
 * - `rules`: Active [`RuleSet`] providing `md_ceiling_cols` and `adoc_ceiling_cols`.
 *
 * # Returns
 * Column ceiling (`rules.md_ceiling_cols`, `JSON_OPEN_CEILING_COLS`, or
 * `rules.adoc_ceiling_cols`).
 *
 * # Panics & Invariants
 * Pure read-only lookup; never panics.
 *
 * # Diagnostic & DAR Codes
 * Distinguishes valid `100`-col open-border docs from transitional hulls without tripping
 * `[E-BODY-0302 | Tryte5 249/0xF9 TrapBounds]`.
 */                                                                                                                  // | || [B.3] DOC_BOC   ||
fn body_open_ceiling(kind: MetadataFileKind, rules: &RuleSet) -> usize {                                             // | || [B.3] FN_BOC    ||
    match kind {                                                                                                     // | || [B.3] BOC_MT    ||
        MetadataFileKind::Md => rules.md_ceiling_cols,                                                               // | || [B.3] BOC_MD    ||
        MetadataFileKind::Jsonc => JSON_OPEN_CEILING_COLS,                                                           // | || [B.3] BOC_JC    ||
        MetadataFileKind::Yaml => rules.yaml_max_line_cols,                                                          // | || [B.3] BOC_YM    ||
        MetadataFileKind::Modelfile => rules.modelfile_max_line_cols,                                                // | || [B.3] BOC_MF    ||
        _ => rules.adoc_ceiling_cols,                                                                                // | || [B.3] BOC_DF    ||
    }                                                                                                                // | || [B.3] BOC_MTE   ||
}                                                                                                                    // | || [B.3] FN_BOCE   ||
/**
 * Maps a Block 3 [`OmniDiagCode`] onto its canonical `(room, z_layer, DarRepairTier)` tuple.
 *
 * # Arguments
 * - `code`: Block 3 [`OmniDiagCode`] (`DIAG_BODY_0301..0305`) being localized.
 *
 * # Returns
 * Tuple `(&'static str, i8, DarRepairTier)` giving the Block 3 room (`"B.0"`, `"B.1"`, or
 * `"B.4"`), Z-relief plane (`+1`, `0`, or `-1`), and repair tier.
 *
 * # Panics & Invariants
 * Pure total mapping over Block 3 diagnostic presets; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-BODY-0302 | Tryte5 249/0xF9 TrapBounds]` -> `("B.0", +1, Tier1Mechanical)`.
 * - `[E-BODY-0301 | Tryte5 244/0xF4 Rollback]` -> `("B.0", +1, Tier2Semantic)`.
 * - `[E-BODY-0304]` / `[E-BODY-0305]` (`244/0xF4 Rollback`) -> `("B.1", 0, Tier2Semantic)`.
 * - `[E-BODY-0303 | Tryte5 251/0xFB TrapParityCrc]` -> `("B.4", -1, Tier2Semantic)`.
 */                                                                                                                  // | || [B.3] DOC_DRB   ||
fn dar_room_and_tier_for_body(code: OmniDiagCode) -> (&'static str, i8, DarRepairTier) {                             // | || [B.3] FN_DRB    ||
    if code == DIAG_BODY_GEOMETRY_DRIFT { return ("B.0", 1, DarRepairTier::Tier1Mechanical); }                       // | || [B.3] DRB_GE    ||
    if code == DIAG_BODY_BANNER_MISSING { return ("B.0", 1, DarRepairTier::Tier2Semantic); }                         // | || [B.3] DRB_BN    ||
    if code == DIAG_BODY_TEST_LEAK { return ("B.1", 0, DarRepairTier::Tier2Semantic); }                              // | || [B.3] DRB_LK    ||
    if code == DIAG_BODY_CLASS_CONFLICT { return ("B.1", 0, DarRepairTier::Tier2Semantic); }                         // | || [B.3] DRB_IH    ||
    ("B.4", -1, DarRepairTier::Tier2Semantic)                                                                      // ==| || [B.3] DRB_DF    ||
}                                                                                                                    // | || [B.3] FN_DRBE   ||
/**
 * Emits localized `[B3:B.n]` [`DarRepairTicket`]s, computes final [`BodyTier`], and records
 * the tier counter on `report`.
 *
 * # Arguments
 * - `path`: Source file path attached to each emitted diagnostic.
 * - `kind`: Detected [`MetadataFileKind`] used to verify open-border ceiling match.
 * - `rules`: Active [`RuleSet`] controlling minimal skeleton allowance and vault width.
 * - `profile`: Extracted [`BodyContractProfile`] moved into the returned [`BodyAssessment`].
 * - `hard_errors`: Collected `(line, code, message, action)` tuples emitted on misalignment.
 * - `gaps`: Itemized upgrade debt entries distinguishing `Standard`, `Minimal`, and `Outdated`.
 * - `report`: Mutable [`CheckReport`] updated with DAR tickets and `record_body_tier`.
 *
 * # Returns
 * Final [`BodyAssessment`] carrying the assigned [`BodyTier`], `profile`, and `gaps`.
 *
 * # Panics & Invariants
 * Always invokes `report.record_body_tier(tier)` exactly once per audited file; never panics.
 *
 * # Diagnostic & DAR Codes
 * Emits `[E-BODY-0301..0305]` via [`CheckReport::push_dar_issue`] whenever `hard_errors` is
 * non-empty, forcing `BodyTier::Misaligned`.
 */                                                                                                                  // | || [B.3] DOC_FIN   ||
fn finalize_body_assessment(                                                                                         // | || [B.3] FN_FIN    ||
    path: &Path, kind: MetadataFileKind, rules: &RuleSet, profile: BodyContractProfile,                              // | || [B.3] FIN_A1    ||
    hard_errors: Vec<(Option<usize>, OmniDiagCode, String, &'static str)>, gaps: Vec<String>,                        // | || [B.3] FIN_A2    ||
    report: &mut CheckReport,                                                                                        // | || [B.3] FIN_A3    ||
) -> BodyAssessment {                                                                                                // | || [B.3] FIN_SIG   ||
    let open_cols = body_open_ceiling(kind, rules);                                                                  // | || [B.3] FIN_OC    ||
    let matched_ob = profile.is_open_border_doc && profile.detected_vault_cols == open_cols;                         // | || [B.3] FIN_MOB   ||
    let is_trans_140 = profile.has_140_frame && !matched_ob                                                          // | || [B.3] FIN_T0    ||
        && profile.detected_vault_cols != 0 && profile.detected_vault_cols != rules.vault_cols;                      // | || [B.3] FIN_T1    ||
    let has_non_min = gaps.iter().any(|g| !g.starts_with("minimal:"));                                               // | || [B.3] FIN_NM    ||
    let is_legacy = !profile.has_skeleton_marker && !profile.is_structured_json                                      // | || [B.3] FIN_LG0   ||
        && (profile.has_legacy_exec_flow || profile.has_legacy_active_code                                           // | || [B.3] FIN_LG1   ||
            || (profile.has_140_frame && has_non_min));                                                              // | || [B.3] FIN_LG2   ||
    let tier = if !hard_errors.is_empty() {                                                                          // | || [B.3] FIN_H0    ||
        for (line_no, code, msg, action) in hard_errors {                                                            // | || [B.3] FIN_H1    ||
            let (room, z, rtier) = dar_room_and_tier_for_body(code);                                                 // | || [B.3] FIN_H1A   ||
            let ticket = DarRepairTicket::for_framework_room(                                                        // | || [B.3] FIN_H1B   ||
                code, 3, room, line_no, Some(z), rtier, action,                                                      // | || [B.3] FIN_H1B2  ||
            );                                                                                                       // | || [B.3] FIN_H1B3  ||
            report.push_dar_issue(path, line_no, Severity::Error, ticket, msg);                                      // | || [B.3] FIN_H2    ||
        }                                                                                                            // | || [B.3] FIN_H3    ||
        BodyTier::Misaligned                                                                                         // | || [B.3] FIN_H4    ||
    } else if gaps.is_empty() {                                                                                      // | || [B.3] FIN_S     ||
        BodyTier::Standard                                                                                           // | || [B.3] FIN_SR    ||
    } else if profile.is_structured_json {                                                                           // | || [B.3] FIN_JS    ||
        BodyTier::Minimal                                                                                            // | || [B.3] FIN_JSR   ||
    } else if !rules.body_allow_minimal_skeleton || is_trans_140 || is_legacy {                                      // | || [B.3] FIN_O0    ||
        BodyTier::AlignedOutdated                                                                                    // | || [B.3] FIN_OR    ||
    } else {                                                                                                         // | || [B.3] FIN_M     ||
        BodyTier::Minimal                                                                                            // | || [B.3] FIN_MR    ||
    };                                                                                                               // | || [B.3] FIN_TE    ||
    report.record_body_tier(tier);                                                                                   // | || [B.3] FIN_REC   ||
    BodyAssessment { tier, profile, gaps }                                                                         // ==| || [B.3] FIN_RET   ||
}                                                                                                                    // | || [B.3] FN_FINE   ||
/**
 * Projects a [`BodyAssessment`] into its quad-state [`BodyVerifyStatus`].
 *
 * # Arguments
 * - `assessment`: Reference to the graded [`BodyAssessment`] under projection.
 *
 * # Returns
 * `Proceed` for `Standard`, `Await` for `Minimal` or `AlignedOutdated`, and `Rollback` for
 * `Misaligned`.
 *
 * # Panics & Invariants
 * Pure total matcher over `assessment.tier`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `BodyTier::Standard` -> `Proceed (+1)`.
 * - `BodyTier::Minimal` / `AlignedOutdated` -> `Await (0)`.
 * - `BodyTier::Misaligned` -> `Rollback (-1)` (`[E-BODY-0301..0305]`).
 */                                                                                                                  // | || [B.3] DOC_EVV   ||
#[must_use]                                                                                                          // | || [B.3] MU_EVV    ||
pub fn eval_body_verify_status(assessment: &BodyAssessment) -> BodyVerifyStatus {                                    // | || [B.3] FN_EVV    ||
    match assessment.tier {                                                                                          // | || [B.3] EVV_MT    ||
        BodyTier::Standard => BodyVerifyStatus::Proceed,                                                           // ==| || [B.3] EVV_P     ||
        BodyTier::Minimal | BodyTier::AlignedOutdated => BodyVerifyStatus::Await,                                    // | || [B.3] EVV_A     ||
        BodyTier::Misaligned => BodyVerifyStatus::Rollback,                                                          // | || [B.3] EVV_R     ||
    }                                                                                                                // | || [B.3] EVV_MTE   ||
}                                                                                                                    // | || [B.3] FN_EVVE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Grades each file's main Body workshop cleanly and pinpoints leaks or order drift.      : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Emits localized `[B3:B.n]` `DarRepairTicket`s (`DIAG_BODY_0301..0305`) across    : || [B.4] INTERMED  ||
// ||   :   all 16 file kinds while preserving 100% of existing DAG, leakage & class/subclass contract assertions.      : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-6C (`0x04`) verifier leaf strictly downward over `body::{types,    : || [B.4] ENGINE    ||
// ||   :   scan}`, `metadata`, `rules`, `core`, and `error` (`no_leak=true`) with zero external crates.                : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true | zero_unsafe=true : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT BLOCK | [V-SPACE] +1 VERITAS | BODY --> AUDIT | Body Verifier Proof & Self-Audit    | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Proofs: [A.0] Index | [A.1] VERIFY | [A.2] VALIDATE | [A.3] ASSERT | [A.4] EMERGE | [A.5] PROOF | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: AUDIT INDEX (class=rust_audit.lib | 4x4 Fractal DAR | BODY --> AUDIT) | Z=0 INDEX ]--------------------+ || [A.0] INDEX     ||
// || | - [class] rust_audit.lib  : Rung-6C (`0x04`) ABI calipers, localized DAR ticket self-audit & 16B Proof Sheet.   | || [A.0] CLASS     ||
// || | - [A.1] [VERIFY]   [MIN/REQ] Static Calipers  : 12B FlightCard, 16B ProofSheet, Rev 5, `0x04`, `types`+`scan`.  | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] [STD]     Self-Audit Probe : `body_verify_self_audit` proving localized `[B3:B.n]` tickets.  | || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   [STD]     Triad Gate & DAR : `body_verify_triad_gate` + 4-row DAR fault routing table.       | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   [STD]     Inline 4-Sec Mod : `#[cfg(test)]` tests for Shell/JSON/JSONC/Generic + DAR codes.  | || [A.0] ITEM_4    ||
// || | - [A.5] [PROOF]    [STD]     16B Proof Sheet  : `body_verify_proof_sheet` releasing leaf baton `0x04`.          | || [A.0] ITEM_5    ||
// || | - [A.6] [WHY]      [MIN/REQ] Audit Contract   : Tri-Audience WHY + `@audit_contract`.                           | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Compile-Time ABI & Downward Interlock Calipers | Z=0 STATIC ]---------------------------------+ || [A.1] STATIC    ||
// || | DOC: WHAT - Pins 12B FlightCard, 16B ProofSheet, Rev 5, baton `0x04`, `BODY_TYPES_SEALED` & `BODY_SCAN_SEALED`. | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures verifier cannot build out-of-order against lower Block 3 leaves (`0x01`, `0x02`).           | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - `const _: () = assert!(...)` plus `pub const fn body_verify_static_proof() -> bool`.                | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Compile-Time Size & Downward Seal Calipers ([MIN/REQ]) ]------------------------------------------- | || [A.1.1] CALIPER ||
// || | - - [ Group A.1.1.a: POD Size, Rev 5, Baton `0x04` & `types`/`scan` Interlock ] - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(core::mem::size_of::<BodyVerifyFlightCard>() == 12);                                           // | || [A.1] SZ_FC     ||
const _: () = assert!(core::mem::align_of::<BodyVerifyFlightCard>() == 4);                                           // | || [A.1] AL_FC     ||
const _: () = assert!(core::mem::size_of::<BodyVerifyProofSheet>() == 16);                                           // | || [A.1] SZ_PS     ||
const _: () = assert!(core::mem::align_of::<BodyVerifyProofSheet>() == 4);                                           // | || [A.1] AL_PS     ||
const _: () = assert!(BODY_VERIFY_REV == 5 && BODY_VERIFY_BATON_BIT == 0x04);                                        // | || [A.1] PIN_REV   ||
const _: () = assert!(BODY_TYPES_SEALED == 1 && BODY_SCAN_SEALED == 1);                                              // | || [A.1] PIN_DWN   ||
const _: () = assert!(body_types_static_proof() && body_scan_static_proof());                                        // | || [A.1] PIN_SP    ||
/**
 * Compile-time `const` proof certifying Rung-6C (`0x04`) `body::verify` ABI sizes and downward
 * interlock on `BODY_TYPES_SEALED` + `BODY_SCAN_SEALED`.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `true` when 12B/16B POD sizes, `Rev 5`, baton `0x04`, downward leaf seals and static proofs,
 * and non-empty `BODY_VERIFY_MODULE_ID` all hold.
 *
 * # Panics & Invariants
 * Pure `const fn` zero-heap static caliper paired with Block 4 compile-time asserts; never
 * panics.
 *
 * # Diagnostic & DAR Codes
 * Returning `false` drives [`body_verify_self_audit`] and [`body_verify_proof_sheet`] into
 * `[E-BODY-0306 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn body_verify_static_proof() -> bool {                                                                    // | || [A.1] FN_SP     ||
    core::mem::size_of::<BodyVerifyFlightCard>() == 12                                                               // | || [A.1] SP_FC     ||
        && core::mem::size_of::<BodyVerifyProofSheet>() == 16                                                        // | || [A.1] SP_PS     ||
        && BODY_VERIFY_REV == 5                                                                                      // | || [A.1] SP_REV    ||
        && BODY_VERIFY_BATON_BIT == 0x04                                                                             // | || [A.1] SP_BTN    ||
        && BODY_TYPES_SEALED == 1                                                                                    // | || [A.1] SP_TY     ||
        && BODY_SCAN_SEALED == 1                                                                                     // | || [A.1] SP_SC     ||
        && body_types_static_proof()                                                                                 // | || [A.1] SP_TSP    ||
        && body_scan_static_proof()                                                                                  // | || [A.1] SP_SSP    ||
        && !BODY_VERIFY_MODULE_ID.is_empty()                                                                       // ==| || [A.1] SP_ID     ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Live Localized-DAR Verifier Self-Audit Probe | Z=0 VALIDATE ]-------------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies clean JSON passes `+1:STANDARD` and Shell leak emits localized `DIAG_BODY_TEST_LEAK`.      | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves `CheckReport::push_dar_issue` emits structured `[B3:B.n]` tickets on live faults.            | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Runs in-memory clean + fault probes and checks `first_dar_ticket(DIAG_BODY_TEST_LEAK).is_some()`.   | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Runtime Verifier & DAR Ticket Self-Audit ([STD]) ]------------------------------------------------- | || [A.2.1] SELF    ||
// || | - - [ Group A.2.1.a: `body_verify_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Runs a zero-I/O self-audit over `body::verify` confirming both clean `+1:STANDARD` grading
 * and localized `[B3:B.1]` `DIAG_BODY_TEST_LEAK` DAR ticket emission on Shell `main` leaks.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `Ok(())` when static calipers, clean JSON `+1:STANDARD` verification, and Shell leak DAR
 * ticket emission all pass cleanly.
 *
 * # Errors
 * Returns `Err("E-BODY-0306")` if static calipers, clean grading, or DAR ticket emission fails.
 *
 * # Panics & Invariants
 * Pure in-memory probe with zero filesystem I/O; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Exercises `[E-BODY-0304 | Tryte5 244/0xF4 Rollback]` (`DIAG_BODY_TEST_LEAK`) attachment.
 * - Escalates self-audit drift to `[E-BODY-0306 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn body_verify_self_audit() -> Result<(), &'static str> {                                                        // | || [A.2] FN_SA     ||
    if !body_verify_static_proof() { return Err("E-BODY-0306"); }                                                    // | || [A.2] SA_SP     ||
    let rules = RuleSet::default();                                                                                  // | || [A.2] SA_RUL    ||
    let ok_json = concat!(                                                                                           // | || [A.2] SA_JS0    ||
        "{\n  \"block_3_body\": {\n    \"b0_order_map\": [\"b1\"],\n",                                               // | || [A.2] SA_JS1    ||
        "    \"b1_core\": { \"k\": 1 },\n    \"tri_audience_why\": {\n",                                             // | || [A.2] SA_JS2    ||
        "      \"everyday_builders\": \"a\",\n      \"intermediate_developers\": \"b\",\n",                          // | || [A.2] SA_JS3    ||
        "      \"senior_engineers_and_agents\": \"c\"\n    },\n",                                                    // | || [A.2] SA_JS4    ||
        "    \"body_contract\": { \"class\": \"json_body.contract\", \"no_leak\": true }\n  }\n}\n"                  // | || [A.2] SA_JS5    ||
    );                                                                                                               // | || [A.2] SA_JSE    ||
    let mut r_ok = CheckReport::default();                                                                           // | || [A.2] SA_ROK    ||
    let a_ok = audit_body_with_rules(                                                                                // | || [A.2] SA_AOK    ||
        Path::new("x.json"), ok_json, MetadataFileKind::Json, &rules, &mut r_ok,                                     // | || [A.2] SA_AOK1   ||
    );                                                                                                               // | || [A.2] SA_AOK2   ||
    if a_ok.tier != BodyTier::Standard || r_ok.error_count() != 0 { return Err("E-BODY-0306"); }                     // | || [A.2] SA_CHK0   ||
    let bad_sh = concat!(                                                                                            // | || [A.2] SA_SH0    ||
        "# BLOCK 3: BODY BLOCK\nmain \"$@\"\n",                                                                      // | || [A.2] SA_SH1    ||
        "# @body_contract class=shell_body.script | no_leak=true\n# BLOCK 4: AUDIT BLOCK\n"                          // | || [A.2] SA_SH2    ||
    );                                                                                                               // | || [A.2] SA_SHE    ||
    let mut r_bad = CheckReport::default();                                                                          // | || [A.2] SA_RBD    ||
    let a_bad = audit_body_with_rules(                                                                               // | || [A.2] SA_ABD    ||
        Path::new("x.sh"), bad_sh, MetadataFileKind::Shell, &rules, &mut r_bad,                                      // | || [A.2] SA_ABD1   ||
    );                                                                                                               // | || [A.2] SA_ABD2   ||
    if a_bad.tier != BodyTier::Misaligned || r_bad.error_count() == 0                                                // | || [A.2] SA_B0     ||
        || r_bad.first_dar_ticket(DIAG_BODY_TEST_LEAK).is_none()                                                     // | || [A.2] SA_B1     ||
    { return Err("E-BODY-0306"); }                                                                                   // | || [A.2] SA_BE     ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Triad Gate & DAR Diagnostic Table | Z=0 ASSERT ]----------------------------------------------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Enforces `body_verify_triad_gate` over an optional assessment and pins DAR fault routes.            | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives `body::verify` O(1) proof-sheet triage before releasing leaf baton `0x04`.                    | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Checks static proof then routes `Some(a)` via `eval_body_verify_status` (`None` -> `Proceed`).      | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Triad Gate & DAR Fault Routing Table ([STD]) ]----------------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `body_verify_triad_gate` & 4-Row DAR Table ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
// || | DAR_ROW_1 | +1:PROCEED  | Tryte5 246 (0xF6) | CLEAR       | `+1:STANDARD` Block 3 verified (0 errors, 0 gaps).  | || [A.3] DAR_1     ||
// || | DAR_ROW_2 |  0:AWAIT    | Tryte5 245 (0xF5) | CLEAR       | Clean `0:MINIMAL` or `-1:OUTDATED` resting calmly.  | || [A.3] DAR_2     ||
// || | DAR_ROW_3 | -1:ROLLBACK | Tryte5 244 (0xF4) | E-BODY-0303 | `NULL:ERROR` localized via `[B3:B.n]` DAR tickets.  | || [A.3] DAR_3     ||
// || | DAR_ROW_4 | NULL:HALT   | Tryte5 243 (0xF3) | E-BODY-0306 | Broken ABI pin or verifier self-audit halts leaf.   | || [A.3] DAR_4     ||
/**
 * Triad gate pairing [`body_verify_static_proof`] with [`eval_body_verify_status`].
 *
 * # Arguments
 * - `assessment`: Optional [`BodyAssessment`] graded after static calipers clear.
 *
 * # Returns
 * `BodyVerifyStatus::Halt` if static proof fails, `Proceed` on `None` standby, or the tier
 * projection from [`eval_body_verify_status`].
 *
 * # Panics & Invariants
 * Fails closed to `Halt` when static calipers fail; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Static failure -> `Halt` (`[E-BODY-0306 | Tryte5 243/0xF3 Halt]`).
 * - Misaligned assessment -> `Rollback` (`[E-BODY-0301..0305]`).
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn body_verify_triad_gate(assessment: Option<&BodyAssessment>) -> BodyVerifyStatus {                             // | || [A.3] FN_TG     ||
    if !body_verify_static_proof() { return BodyVerifyStatus::Halt; }                                                // | || [A.3] TG_H      ||
    match assessment {                                                                                               // | || [A.3] TG_MT     ||
        Some(a) => eval_body_verify_status(a),                                                                       // | || [A.3] TG_SM     ||
        None => BodyVerifyStatus::Proceed,                                                                         // ==| || [A.3] TG_NN     ||
    }                                                                                                                // | || [A.3] TG_MTE    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Inline 4-Section Unit Tests | Z=0 EMERGE ]----------------------------------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Runs 4 inline tests covering JSON, JSONC, Shell DAR tickets, Generic & ProofSheet/FlightCard.       | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms localized `[B3:B.n]` DAR emission stays crisp across every Block 3 grain.                  | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test leakage into Block 3.                             | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline Unit Tests ([STD]) ]----------------------------------------------------------- | || [A.4.1] UNIT    ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    /**
     * Section 1 (`Always Pass`) inline test confirming clean JSONC yields `+1:STANDARD`.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `audit_body_with_rules` grades an inside-root open-border JSONC file `Standard`
     * with `0` errors.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if JSONC Block 3 verification regresses.
     *
     * # Diagnostic & DAR Codes
     * Confirms clean JSONC emits zero `[E-BODY-0301..0305]` hard diagnostics.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_body_verify_sec1_always_pass_json_and_jsonc() {                                                          // | || [A.4] SEC1_PASS ||
        let rules = RuleSet::default();                                                                              // | || [A.4] T1_R      ||
        let jc = concat!(                                                                                            // | || [A.4] T1_JC0    ||
            "{\n  // ===[ BLOCK 3: BODY ]===============================",                                           // | || [A.4] T1_JC1    ||
            "============= tag::block-3-body[]\n",                                                                   // | || [A.4] T1_JC1B   ||
            "  // ---[ B.0: INDEX ]-------------------------------------",                                           // | || [A.4] T1_JC2    ||
            "-------------- tag::body-index[]\n",                                                                    // | || [A.4] T1_JC2B   ||
            "  // ---[ B.1: CORE ]--------------------------------------",                                           // | || [A.4] T1_JC3    ||
            "-------------- tag::body-core[]\n",                                                                     // | || [A.4] T1_JC3B   ||
            "  \"k\": 1,\n  // For Everyday Builders: a\n  // For Intermediate Developers: b\n",                     // | || [A.4] T1_JC4    ||
            "  // For Senior Engineers: c\n",                                                                        // | || [A.4] T1_JC5    ||
            "  // @body_contract class=jsonc_body.config | no_leak=true | audience=tri\n",                           // | || [A.4] T1_JC6    ||
            "  // =====================================================",                                            // | || [A.4] T1_JC7    ||
            "=============== end::block-3-body[]\n}\n"                                                               // | || [A.4] T1_JC7B   ||
        );                                                                                                           // | || [A.4] T1_JCE    ||
        let mut rep = CheckReport::default();                                                                        // | || [A.4] T1_RP     ||
        let a = audit_body_with_rules(                                                                               // | || [A.4] T1_A      ||
            Path::new("cfg.jsonc"), jc, MetadataFileKind::Jsonc, &rules, &mut rep,                                   // | || [A.4] T1_A1     ||
        );                                                                                                           // | || [A.4] T1_A2     ||
        assert_eq!(a.tier, BodyTier::Standard);                                                                      // | || [A.4] T1_ST     ||
        assert_eq!(rep.error_count(), 0);                                                                            // | || [A.4] T1_ERR    ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test verifying bogus Shell class emits localized `[B3:B.4]`.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `shell_body.bogus` grades `Misaligned` with a `[B3:B.4]` DAR ticket.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `expect` if `DIAG_BODY_CONTRACT_DRIFT` localization drops.
     *
     * # Diagnostic & DAR Codes
     * Verifies `[E-BODY-0303 | Tryte5 251/0xFB TrapParityCrc]` localized to Block `3`, room `B.4`.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_body_verify_sec2_never_fail_emits_localized_dar_tickets() {                                              // | || [A.4] SEC2_FAIL ||
        let rules = RuleSet::default();                                                                              // | || [A.4] T2_R      ||
        let bad = concat!(                                                                                           // | || [A.4] T2_BD0    ||
            "# BLOCK 3: BODY BLOCK\n# @body_contract class=shell_body.bogus | no_leak=true\n",                       // | || [A.4] T2_BD1    ||
            "# BLOCK 4: AUDIT BLOCK\n"                                                                               // | || [A.4] T2_BD2    ||
        );                                                                                                           // | || [A.4] T2_BDE    ||
        let mut rep = CheckReport::default();                                                                        // | || [A.4] T2_RP     ||
        let a = audit_body_with_rules(                                                                               // | || [A.4] T2_A      ||
            Path::new("bad.sh"), bad, MetadataFileKind::Shell, &rules, &mut rep,                                     // | || [A.4] T2_A1     ||
        );                                                                                                           // | || [A.4] T2_A2     ||
        assert_eq!(a.tier, BodyTier::Misaligned);                                                                    // | || [A.4] T2_MS     ||
        let tk = rep.first_dar_ticket(DIAG_BODY_CONTRACT_DRIFT)                                                      // | || [A.4] T2_TK     ||
            .expect("expected DIAG_BODY_CONTRACT_DRIFT");                                                            // | || [A.4] T2_TK1    ||
        assert_eq!(tk.coord.block, Some(3));                                                                         // | || [A.4] T2_BK     ||
        assert_eq!(tk.coord.room.as_deref(), Some("B.4"));                                                           // | || [A.4] T2_RM     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test checking missing-banner DAR and Generic `Minimal`.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when bannerless Rust emits `DIAG_BODY_BANNER_MISSING` and plain text yields `Minimal`.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` if missing-banner or Generic grading drifts.
     *
     * # Diagnostic & DAR Codes
     * Verifies `[E-BODY-0301 | Tryte5 244/0xF4 Rollback]` (`DIAG_BODY_BANNER_MISSING`) emission.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_body_verify_sec3_invariants_generic_and_missing_banner() {                                               // | || [A.4] SEC3_INV  ||
        let rules = RuleSet::default();                                                                              // | || [A.4] T3_R      ||
        let mut r_mis = CheckReport::default();                                                                      // | || [A.4] T3_RM     ||
        let a_mis = audit_body_with_rules(                                                                           // | || [A.4] T3_A0     ||
            Path::new("no.rs"), "fn x() {}\n", MetadataFileKind::Rust, &rules,                                       // | || [A.4] T3_A0B    ||
            &mut r_mis);                                                                                             // | || [A.4] T3_A1     ||
        assert_eq!(a_mis.tier, BodyTier::Misaligned);                                                                // | || [A.4] T3_MS     ||
        assert!(r_mis.first_dar_ticket(DIAG_BODY_BANNER_MISSING).is_some());                                         // | || [A.4] T3_TK     ||
        let mut r_gen = CheckReport::default();                                                                      // | || [A.4] T3_RG     ||
        let a_gen = audit_body_with_rules(Path::new("notes.txt"), "# BLOCK 3: BODY BLOCK\nok\n",                     // | || [A.4] T3_G0     ||
            MetadataFileKind::Generic, &rules, &mut r_gen);                                                          // | || [A.4] T3_G1     ||
        assert_eq!(a_gen.tier, BodyTier::Minimal);                                                                   // | || [A.4] T3_GM     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying Proof Sheet synthesis and `0x04` commit.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `body_verify_proof_sheet` packs `0x04`, self-audit passes, and commit succeeds.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` if Proof Sheet baton or Commit Law regresses.
     *
     * # Diagnostic & DAR Codes
     * Confirms `+1:PROCEED` `0x04` release without `[E-BODY-0306 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_body_verify_sec4_emergence_proof_sheet_and_commit() {                                                    // | || [A.4] SEC4_EMER ||
        let ps = body_verify_proof_sheet(None);                                                                      // | || [A.4] T4_PS     ||
        let card = body_verify_flight_card(None);                                                                    // | || [A.4] T4_FC     ||
        assert!(body_verify_self_audit().is_ok());                                                                   // | || [A.4] T4_SA     ||
        assert_eq!(ps.validity, 1);                                                                                  // | || [A.4] T4_V      ||
        assert_eq!(ps.soundness, 1);                                                                                 // | || [A.4] T4_S      ||
        assert_eq!(ps.earned_baton >> 16, BODY_VERIFY_BATON_BIT);                                                    // | || [A.4] T4_BTN    ||
        assert_eq!(commit_body_verify_baton(&card), Ok(BODY_VERIFY_BATON_BIT));                                      // | || [A.4] T4_CMT    ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16B Body Verifier Proof Sheet Synthesizer | Z=0 PROOF ]-----------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `BodyVerifyProofSheet` once (`1x`) releasing leaf baton `0x04`.                     | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Supplies `body/mod.rs` O(1) earned-baton rollup for Rung-6C leaf 3 cleanly.                         | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Sec 1..4 meet-semilattice and packs `BODY_VERIFY_BATON_BIT` into high 16 bits.            | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `body_verify_proof_sheet` & Baton `0x04` ] - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates Rung-6C (`0x04`) `body::verify` calipers and localized DAR self-audit once (`1x`),
 * returning a fixed 16-byte [`BodyVerifyProofSheet`] packing `BODY_VERIFY_BATON_BIT` (`0x04`).
 *
 * # Arguments
 * - `assessment`: Optional [`BodyAssessment`] evaluated by [`body_verify_triad_gate`] for
 *   Section 3 (`None` runs in standby `+1`).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`BodyVerifyProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x04` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 306` (`[E-BODY-0306 | Tryte5 243/0xF3 Halt]`) on halt or `303`
 *   (`[E-BODY-0303 | Tryte5 251/0xFB TrapParityCrc]`) on rollback.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn body_verify_proof_sheet(assessment: Option<&BodyAssessment>) -> BodyVerifyProofSheet {                        // | || [A.5] FN_PS     ||
    let sec1: i8 = if body_verify_static_proof() { 1 } else { -2 };                                                  // | || [A.5] PS_S1     ||
    let sec2: i8 = if body_verify_self_audit().is_ok() { 1 } else { -2 };                                            // | || [A.5] PS_S2     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 { body_verify_triad_gate(assessment) as i8 } else { -2 };                 // | || [A.5] PS_S3     ||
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
    let esc: u16 = if validity > 0 && t4 >= 0 { 0 } else if t4 == -1 { 303 } else { 306 };                           // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_B0     ||
        (BODY_VERIFY_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                  // | || [A.5] PS_B1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_BE     ||
    BodyVerifyProofSheet {                                                                                           // | || [A.5] PS_LIT    ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_L1     ||
        sec1_verify: sec1, sec2_validate: sec2,                                                                      // | || [A.5] PS_L1B    ||
        sec3_triad: sec3, sec4_emerge: sec4, validity, soundness, t4_verdict: t4, reserved: 0,                       // | || [A.5] PS_L2     ||
    }                                                                                                              // ==| || [A.5] PS_RET    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms Block 3 grading catches leaks and produces clear room repair tickets.         : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pins 12B/16B PODs, verifies `DIAG_BODY_CONTRACT_DRIFT` & `DIAG_BODY_TEST_LEAK`   : || [A.6] INTERMED  ||
// ||   :   tickets via `first_dar_ticket`, and validates JSON, JSONC, Shell & Generic grading paths cleanly.           : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-6C (`0x04`) `rust_audit.lib` bench downward over          : || [A.6] ENGINE    ||
// ||   :   `body::{types,scan}`, releasing leaf baton `0x04` cleanly into `body/mod.rs`.                               : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.lib | archetype=rust_auditor_qa | domain=toolchain | verify=true             : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ t4_tripwires=true | four_sections=true | live_assertions=true | proof_sheet=true             : || [A.6] CONTR_2   ||
// ||   : @audit_contract+ dar_table=true | non_destructive=true | zero_heap=false | no_leak=true | audience=tri        : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ validate=true | schema_tier=standard | subsections=5 | groups=5                              : || [A.6] CONTR_4   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [PROTO] SYNTYNE | AUDIT --> CLOSING | Body Verifier Leaf Port             | [Z:+1] CLOSING || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | AUDIT --> CLOSING) | Z=0 INDEX ]-------------------------------+ || [C.0] INDEX     ||
// || | - [class] rust_closing.lib : Rung-6C (`0x04`) Block 3 verifier closing port (PLAY..WITNESS).                    | || [C.0] CLASS     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Leaf Flight & Ready: `body_verify_flight_card` & `is_body_verify_ready`.            | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [STD]     Rail/Diag/Tryte5   : Zero-heap `const fn` projectors over `BodyVerifyFlightCard`.   | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [MIN/REQ] Joint Baton Pin    : Compile-time `BODY_VERIFY_SEALED = 1` pin.                     | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Atomic Leaf Gate   : `can_commit_body_verify` & `commit_body_verify_baton` (`0x04`).| || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd Key : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.    | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Zero-Heap Flight Card & Readiness Probe | Z=0 EXEC ]-------------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Synthesizes 12B `BodyVerifyFlightCard` from `body_verify_proof_sheet` once (`1x`) & reports ready.  | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Feeds `body/mod.rs` zero-heap tier/gap telemetry for Rung-6C (`0x04`) without duplicate runs.       | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Calls `body_verify_proof_sheet(assessment)` once and packs error/gap/leak flags into 12B POD.       | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Leaf Flight Card & Readiness Probe ([MIN/REQ]) ]---------------------------------------------- | || [C.1.1] PLAY_FN ||
// || | - - [ Group C.1.1.a: `body_verify_flight_card` & `is_body_verify_ready` ] - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes a 12-byte [`BodyVerifyFlightCard`] from [`body_verify_proof_sheet`] once (`1x`).
 *
 * # Arguments
 * - `assessment`: Optional [`BodyAssessment`] summarized into error, gap, and leak flags.
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`BodyVerifyFlightCard`] packing `error_count`, `gap_count`,
 * `leak_free`, and both CPI-/SI rails.
 *
 * # Panics & Invariants
 * Single-pass evaluation calling [`body_verify_proof_sheet`] once (`1x`); never panics.
 *
 * # Diagnostic & DAR Codes
 * - `+1:STANDARD` assessment -> `macro_cpi = +1`, `micro_si = +1` (`CLEAR:PROCEED`).
 * - Clean `0:MINIMAL` / `-1:OUTDATED` -> `micro_si = 0` (`CLEAR:AWAIT`).
 * - `Misaligned` -> `micro_si = -1` (`[E-BODY-0303]` / `[E-BODY-0304]`).
 * - Self-audit or caliper failure -> `-2` (`[E-BODY-0306 | Tryte5 243/0xF3 Halt]`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn body_verify_flight_card(assessment: Option<&BodyAssessment>) -> BodyVerifyFlightCard {                        // | || [C.1] FN_FC     ||
    let ps = body_verify_proof_sheet(assessment);                                                                    // | || [C.1] FC_PS     ||
    let (errors, gaps, leak_free) = match assessment {                                                               // | || [C.1] FC_MT     ||
        Some(a) => (                                                                                                 // | || [C.1] FC_SM0    ||
            u32::from(a.tier == BodyTier::Misaligned),                                                               // | || [C.1] FC_SM1    ||
            a.gaps.len() as u32,                                                                                     // | || [C.1] FC_SM2    ||
            u8::from(a.profile.leakage_violations.is_empty()),                                                       // | || [C.1] FC_SM3    ||
        ),                                                                                                           // | || [C.1] FC_SME    ||
        None => (0, 0, 1),                                                                                           // | || [C.1] FC_NN     ||
    };                                                                                                               // | || [C.1] FC_MTE    ||
    BodyVerifyFlightCard {                                                                                           // | || [C.1] FC_LIT    ||
        error_count: errors,                                                                                         // | || [C.1] FC_L1     ||
        gap_count: gaps,                                                                                             // | || [C.1] FC_L2     ||
        macro_cpi: if ps.sec1_verify > 0 && ps.sec2_validate > 0 { 1 } else { -2 },                                  // | || [C.1] FC_L3     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_L4     ||
        leak_free,                                                                                                   // | || [C.1] FC_L5     ||
        reserved: 0,                                                                                                 // | || [C.1] FC_L6     ||
    }                                                                                                              // ==| || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `body::verify` passes its calipers and localized DAR self-audit.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `true` if [`body_verify_self_audit`] returns `Ok(())`, otherwise `false`.
 *
 * # Panics & Invariants
 * Zero-I/O leaf readiness gate consumed by `body::mod`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Returns `false` whenever `[E-BODY-0306 | Tryte5 243/0xF3 Halt]` trips in self-audit.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_body_verify_ready() -> bool { body_verify_self_audit().is_ok() }                                         // ==| || [C.1] FN_RDY    ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for Rung-6C `body::verify` leaf readiness telemetry.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `"READY"` when [`is_body_verify_ready`] holds, otherwise `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * Static label projector over [`is_body_verify_ready`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * `"UNAVAILABLE"` signals `[E-BODY-0306 | Tryte5 243/0xF3 Halt]` inside `body::verify`.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn body_verify_status() -> &'static str {                                                                        // | || [C.1] FN_STS    ||
    if is_body_verify_ready() { "READY" } else { "UNAVAILABLE" }                                                   // ==| || [C.1] STS_RET   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Zero-Heap Rail, Diag Tag & Tryte5 Projectors | Z=0 PROJECT ]---------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `BodyVerifyFlightCard` onto Double-Rail label, DAR tag & Tryte5 sentinel byte.             | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Supplies O(1) zero-heap fault routing from `body::verify` into `body/mod.rs` and `framework/`.      | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const functions inspecting `macro_cpi`, `micro_si`, `error_count` & `leak_free`.                    | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live Projectors ([MIN/REQ]) ]----------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Zero-Heap Const Projectors ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( +1:STANDARD Block 3 verified; leaf baton 0x04 released )                            | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Clean 0:MINIMAL or -1:OUTDATED rests calmly at Tryte5 245 )                         | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Hard Block 3 error -> Closing <-- Audit via [B3:B.n] E-BODY-0303/0304 )             | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken ABI pin or verifier self-audit E-BODY-0306 locks leaf closed )               | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects [`BodyVerifyFlightCard`] onto its CPI-SI Double-Rail closing label.
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`BodyVerifyFlightCard`] synthesized in Block 5.
 *
 * # Returns
 * Static rail label `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Pure `const fn` zero-heap matcher over `(macro_cpi, micro_si)`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `"TRIP:HALT"` aligns with `[E-BODY-0306 | Tryte5 243/0xF3 Halt]`.
 * - `"THROW:ROLLBACK"` aligns with `[E-BODY-0303 | Tryte5 251/0xFB TrapParityCrc]` or
 *   `[E-BODY-0304 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_body_verify_rail(card: &BodyVerifyFlightCard) -> &'static str {                                 // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { "TRIP:HALT" }                                                    // | || [C.2] PRL_H     ||
    else if card.micro_si == -1 { "THROW:ROLLBACK" }                                                                 // | || [C.2] PRL_R     ||
    else if card.micro_si == 0 { "CLEAR:AWAIT" }                                                                     // | || [C.2] PRL_A     ||
    else { "CLEAR:PROCEED" }                                                                                       // ==| || [C.2] PRL_P     ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects [`BodyVerifyFlightCard`] onto its canonical static DAR diagnostic tag string.
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`BodyVerifyFlightCard`] under inspection.
 *
 * # Returns
 * `"CLEAR"`, `"E-BODY-0303"`, `"E-BODY-0304"`, or `"E-BODY-0306"`.
 *
 * # Panics & Invariants
 * Pure `const fn` zero-heap diagnostic tag projector; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `"E-BODY-0306"` (`[E-BODY-0306 | Tryte5 243/0xF3 Halt]`): halt state.
 * - `"E-BODY-0304"` (`[E-BODY-0304 | Tryte5 244/0xF4 Rollback]`): `leak_free == 0`.
 * - `"E-BODY-0303"` (`[E-BODY-0303 | Tryte5 251/0xFB TrapParityCrc]`): rollback or error.
 */                                                                                                                  // | || [C.2] DOC_TAG   ||
#[must_use]                                                                                                          // | || [C.2] MU_TAG    ||
pub const fn project_body_verify_diag_tag(card: &BodyVerifyFlightCard) -> &'static str {                             // | || [C.2] FN_TAG    ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { "E-BODY-0306" }                                                  // | || [C.2] TAG_1     ||
    else if card.leak_free == 0 { "E-BODY-0304" }                                                                    // | || [C.2] TAG_2     ||
    else if card.micro_si == -1 || card.error_count > 0 { "E-BODY-0303" }                                            // | || [C.2] TAG_3     ||
    else { "CLEAR" }                                                                                               // ==| || [C.2] TAG_OK    ||
}                                                                                                                    // | || [C.2] FN_TAGE   ||
/**
 * Projects [`BodyVerifyFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`BodyVerifyFlightCard`] under inspection.
 *
 * # Returns
 * `243` (`Halt`), `244` (`Rollback`), `245` (`Await`), or `246` (`Proceed`).
 *
 * # Panics & Invariants
 * Pure `const fn` total mapping onto `crate::error::Tryte5Trunk` bytes; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps verifier telemetry onto Track 0 Tryte5 trunks (`243..=246`) for `[E-BODY-0301..0306]`.
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_body_verify_tryte5(card: &BodyVerifyFlightCard) -> u8 {                                         // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { crate::error::Tryte5Trunk::Halt.as_u8() }                        // | || [C.2] PT5_H     ||
    else if card.micro_si == -1 { crate::error::Tryte5Trunk::Rollback.as_u8() }                                      // | || [C.2] PT5_R     ||
    else if card.micro_si == 0 { crate::error::Tryte5Trunk::Await.as_u8() }                                          // | || [C.2] PT5_A     ||
    else { crate::error::Tryte5Trunk::Proceed.as_u8() }                                                            // ==| || [C.2] PT5_P     ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Compile-Time Joint Baton Seal | Z=0 RECORD ]--------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `BODY_VERIFY_SEALED = 1` proving Block 3 verifier closure at compile time.                | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Consumed in `const` assertions by `body/mod.rs` before releasing Block 3 baton `0x04`.              | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Scalar `pub const u32 = 1` anchored alongside `BODY_VERIFY_MODULE_ID` from Block 2 `O.3`.           | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Compile-Time Leaf Seal Pin ([MIN/REQ]) ]----------------------------------------------------------- | || [C.3.1] REC_PIN ||
// || | - - [ Group C.3.1.a: `BODY_VERIFY_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Earned compile-time joint baton certifying Rung-6C leaf 3 (`body::verify`) closure (`1`).
 *
 * # Value & Invariants
 * Fixed at `1`; verified statically by `body::mod` before releasing capsule baton `0x04`.
 *
 * # Diagnostic & DAR Codes
 * Drift from `1` halts Block 3 hub assembly via `[E-BODY-0306 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const BODY_VERIFY_SEALED: u32 = 1;                                                                             // ==| || [C.3] SEALED    ||
/**
 * Block 5 closing alias pinning `BODY_VERIFY_MODULE_ID` for `@closing_contract` `module_id=true`.
 *
 * # Value & Invariants
 * Mirrors `BODY_VERIFY_MODULE_ID`
 * (`"omnicode.track7.validator.omnicheck.auditors.framework.body.verify"`).
 *
 * # Diagnostic & DAR Codes
 * Empty closing identity refuses commit with `[E-BODY-0306 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_CID   ||
pub const BODY_VERIFY_CLOSING_ID: &str = BODY_VERIFY_MODULE_ID;                                                    // ==| || [C.3] CLOSE_ID  ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Leaf Baton Commit Gate & @closing_contract | Z=0 COMMIT ]------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in `const fn` (`can_commit_body_verify` & `commit_body_verify_baton`).          | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases leaf baton `0x04` ONLY when `macro_cpi > 0`, `micro_si >= 0` & zero hard errors hold.      | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` checks over `BodyVerifyFlightCard` returning `Result<u32, &'static str>`.           | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Baton Releaser ([STD]) ]--------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: `can_commit_body_verify` & `commit_body_verify_baton` ] - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release leaf baton `0x04`.
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`BodyVerifyFlightCard`] under commit review.
 *
 * # Returns
 * `true` when seal, non-empty module ID, `error_count == 0`, `leak_free == 1`,
 * `macro_cpi > 0`, `micro_si >= Await`, and `reserved == 0` all hold.
 *
 * # Panics & Invariants
 * Pure `const fn` zero-heap gate enforcing fail-closed Commit Law; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal routes [`commit_body_verify_baton`] onto `[E-BODY-0303]`, `[E-BODY-0304]`, or
 * `[E-BODY-0306 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_body_verify(card: &BodyVerifyFlightCard) -> bool {                                           // | || [C.4] FN_CAN    ||
    BODY_VERIFY_SEALED == 1                                                                                          // | || [C.4] CAN_SLD   ||
        && !BODY_VERIFY_MODULE_ID.is_empty()                                                                         // | || [C.4] CAN_ID    ||
        && card.error_count == 0                                                                                     // | || [C.4] CAN_ERR   ||
        && card.leak_free == 1                                                                                       // | || [C.4] CAN_LK    ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (BodyVerifyStatus::Await as i8)                                                          // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_body_verify`] before releasing leaf baton `0x04`.
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`BodyVerifyFlightCard`] validated against Commit Law.
 *
 * # Returns
 * `Ok(BODY_VERIFY_BATON_BIT)` (`0x04`) when Commit Law holds cleanly.
 *
 * # Errors
 * Returns `Err("E-BODY-0306")`, `Err("E-BODY-0304")`, or `Err("E-BODY-0303")` from
 * [`project_body_verify_diag_tag`] whenever [`can_commit_body_verify`] returns `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate with zero heap allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal emits `[E-BODY-0303 | Tryte5 251/0xFB]`, `[E-BODY-0304 | Tryte5 244/0xF4]`, or
 * `[E-BODY-0306 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_body_verify_baton(card: &BodyVerifyFlightCard) -> Result<u32, &'static str> {                    // | || [C.4] FN_CMT    ||
    if !can_commit_body_verify(card) { return Err(project_body_verify_diag_tag(card)); }                             // | || [C.4] CMT_CHK   ||
    Ok(BODY_VERIFY_BATON_BIT)                                                                                      // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to Block 1 ruler.      | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.lib | archetype=operational | lifecycle=fn_exec | flight_card=true         | || [C.4] CONTRACT  ||
// || | @closing_contract+ readiness_probe=true | module_id=true | t4_state=+1:PROCEED | t4_positions=4                 | || [C.4] CONTRACT+ ||
// || | @closing_contract+ double_rail=true | triple_rail=true | proof_bound=true | commit_mode=pass_on                 | || [C.4] CONTR_3   ||
// || | @closing_contract+ witness_states=4 | third_key=true | zero_heap=true | no_leak=true | audience=tri             | || [C.4] CONTR_4   ||
// || | @closing_contract+ schema_tier=standard | subsections=4 | groups=4                                              | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms Block 3 verification grades honestly and points straight to every faulty room.: || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `body_verify_flight_card`, `BODY_VERIFY_SEALED = 1` & `0x04` commit    : || [C.5] INTERMED  ||
// ||   :   gate closing localized `[B3:B.n]` `DarRepairTicket` verification cleanly for `body/mod.rs`.                 : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Rung-6C (`0x04`) closing port bridging 12B/16B C-ABI PODs     : || [C.5] ENGINE    ||
// ||   :   into `body/mod.rs` with O(1) `BODY_VERIFY_SEALED == 1` & ALGO-02 V2 3rd key witness.                        : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : +1:STANDARD Block 3 verified; leaf baton 0x04 released.                    : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Clean 0:MINIMAL or -1:OUTDATED rests calmly at 0:AWAIT.                    : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Hard error localized via [B3:B.n] DAR tickets E-BODY-0303/0304.            : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken ABI caliper or self-audit E-BODY-0306 locks leaf closed.            : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key 2 Chronicles 7:1 (open:WEB) [C46.149[0+00+]]                                             : || [C.5] 3RD_KEY   ||
// ||   :   "Now when Solomon had made an end of praying, the fire came down from heaven, and consumed the burnt        : || [C.5] 3RD_TXT   ||
// ||   :    offering and the sacrifices; and the glory of Yahweh filled the house."                                    : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
