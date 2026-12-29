// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Rung 6D Audit Types & DAR Codes         | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/framework/audit/types.rs                                        | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.framework.audit.types                               | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.framework                                                    | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 6D - Block 4 Audit Tier, Summary Structs & DIAG_AUDT_0401..0405 DAR Codes           | || [M.2] LAYER     ||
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
// || | @role          Define AuditTier, AuditSummary, A.0..A.6 Proof Models & DIAG_AUDT_0401..0405 Tryte5 DAR Codes    | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-6D Types Leaf)                               | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(1) Block 4 taxonomy & POD construction across all 17 file kinds & 4 grains                     | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0:MINIMAL | IDEAL=+1:STANDARD | MAX=All Track Artifacts                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: audit/mod.rs | below: error, common, core, rules, metadata | out: scan.rs, verify.rs     | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Strict downward DAG: zero upward imports into `closing`, `fmt`, `languages`, `track`, `cli`.  | || [M.6] INVAR 2   ||
// || |                3. Preserves exact `AuditTier` & `AuditSummary` APIs while exposing `DIAG_AUDT_0401..0405`.      | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 1 Chronicles 28:15                                                                             : || [Z:-1] KJV (0)  ||
// ||   :   "Even the weight for the candlesticks of gold, and for their lamps of gold, by weight for every             : || [Z:-1] KJV_TXT  ||
// ||   :    candlestick..."                                                                                            : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web 1 Chronicles 28:16                                                                             : || [Z:-1] WEB (+1) ||
// ||   :   "and the gold by weight for the tables of show bread, for every table; and silver for the tables of silver" : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C45.223[++-+0]] (1 Chronicles 28:15) | [C45.224[++-+]] (1 Chronicles 28:16) dual-witness      : || [Z:-1] ANCHOR   ||
// ||   : @principle     Exact measure by weight defines every Block 4 audit chamber and DAR diagnostic cleanly         : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:03c8ad4ac27d53d2b0fc0681:454321260ab611bb8bb4f6a56e43fdfb9df11c65069305d2      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Defines clear Audit grades so every file's test and self-check block proves real     : || [M.8] HUMAN     ||
// ||   :     verification rather than empty placeholder banners.                                                       : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Houses `AuditTier`, `AuditSummary`, `DIAG_AUDT_0401..0405` & 12B/16B PODs      : || [M.8] INTERMED  ||
// ||   :     cleanly apart from Block 4 scanning (`scan.rs`) and policy verification (`verify.rs`).                    : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Rung-6D (`0x01`) types leaf enforcing Block 4 4-section proof & DAR   : || [M.8] ENGINE    ||
// ||   :     taxonomy across Option A, Open-Border, Pure JSON, and Generic files with zero external dependencies.      : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Block 4 ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.           : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Audit Types, Profile & DAR Codes  | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Rustdoc | O.2 Imports | O.3 Pins | O.4 Profile & PODs | O.5 Model | O.6 Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Block 4 Taxonomy Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Rung-6D (`0x01`) Block 4 Audit contract profile, assessment & `DIAG_AUDT_*` codes.| || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc      : Closed `/*! ... */` docs mapping `DIAG_AUDT_0401..0406` & 4 grains.  | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Imports    : Strictly below (`error`, `core`, `metadata`, `opening`, `body`).     | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable Pins      : Rev 5, baton `0x01`, `AUDIT_AUDITOR_ID` & `AUDIT_DIAG_CODE_COUNT=6`. | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Profile & PODs      : `AuditContractProfile`, `AuditAssessment`, 12B & 16B `#[repr(C)]`.   | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module-Level Multi-Line Rustdoc Header | Z=0 THRESHOLD ]-----------------------------------------------+ || [O.1] DOC_STD   ||
// || | DOC: WHAT - Documents Rung-6D (`0x01`) Block 4 Audit contract profile, assessment & `DIAG_AUDT_0401..0406`.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Block 4 data models cleanly isolated from multi-grain scanning (`scan`) & verification.       | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A multi-line `/*! ... */` window (`<= 96` interior cols, zero rail pollution).        | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_HDR ||
// || | - - [ Group O.1.1.a: Tri-Audience Audit Types Overview & DAR Diagnostic Map ] - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Rung-6D (`0x01`) Block 4 Audit contract profile, assessment structs & `DIAG_AUDT_0401..0406`.
 *
 * # Diagnostic & DAR Codes (Re-Exported from Rung 1 `crate::error`)
 * - `[E-AUDT-0401 | Tryte5 244/0xF4 Rollback]`: Missing Block 4 Audit banner or JSON key.
 * - `[E-AUDT-0402 | Tryte5 249/0xF9 TrapBounds]`: Block 4 bench/open-border/JSON comment drift.
 * - `[E-AUDT-0403 | Tryte5 251/0xFB TrapParityCrc]`: `@audit_contract` honesty contradiction.
 * - `[E-AUDT-0404 | Tryte5 243/0xF3 Halt]`: Destructive operation or block leakage in Block 4.
 * - `[E-AUDT-0405 | Tryte5 244/0xF4 Rollback]`: Unknown or conflicting Block 4 class/subclass.
 * - `[E-AUDT-0406 | Tryte5 243/0xF3 Halt]`: Block 4 capsule self-audit or commit law tripwire.
 *
 * # For Everyday Builders & Non-Programmers
 * Holds the structured inspection bench profile for Block 4 so every file's self-audit, bounds,
 * and Proof Sheet stand verified safely without mutating workspace files.
 *
 * # For Systems Programmers & Crate Architects
 * Rung-6D (`0x01`) pure data leaf strictly downward over `error`, `core`, `metadata`, `opening`,
 * and `body` with fixed 12B FlightCard and 16B ProofSheet `#[repr(C)]` PODs.
 */                                                                                                                  // | || [O.1] DOC_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward-DAG Import Firewall | Z=0 FIREWALL ]----------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits std `BTreeMap` plus downward `core`, `error`, `metadata`, `opening`, and `body` seals.       | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves strict downward DAG (`Rungs 1..6C -> audit::types -> scan -> verify`).                    | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports plus re-export of canonical `DIAG_AUDT_0401..0406` from Rung 1 `error`.      | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library & Sealed Downward Imports ([MIN/REQ]) ]------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Core, Error & Lower Capsule Downward Seams ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::collections::BTreeMap;                                                                                      // | || [O.2] USE_MAP   ||
use crate::auditors::framework::body::BODY_SEALED;                                                                   // | || [O.2] USE_BDY   ||
use crate::auditors::framework::metadata::{METADATA_SEALED, MetadataFileKind};                                       // | || [O.2] USE_META  ||
use crate::auditors::framework::opening::OPENING_SEALED;                                                             // | || [O.2] USE_OPN   ||
use crate::core::{AuditTier, CORE_SEALED, GroupCoord, SubsectionCoord};                                              // | || [O.2] USE_CORE  ||
pub use crate::error::{                                                                                              // | || [O.2] USE_ERR0  ||
    DIAG_AUDT_BANNER_MISSING, DIAG_AUDT_CLASS_CONFLICT, DIAG_AUDT_CONTRACT_DRIFT,                                    // | || [O.2] USE_ERR1  ||
    DIAG_AUDT_DESTRUCTIVE_LEAK, DIAG_AUDT_GEOMETRY_DRIFT, DIAG_AUDT_SELF_AUDIT_HALT,                                 // | || [O.2] USE_ERR2  ||
};                                                                                                                 // ==| || [O.2] USE_ERRE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Baton & Auditor Identity Pins | Z=0 PINS ]-----------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x01`, `AUDIT_AUDITOR_ID`, module ID & diagnostic count (`6`).             | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors compile-time calipers in Block 4 `A.1` and O(1) baton rollup inside `audit/mod.rs`.         | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Public immutable scalars and string identifiers verified statically in Block 4 `A.1`.               | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Interface Revision, Baton Bit & Identity Constants ([MIN/REQ]) ]----------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Audit Types Identity, Rev 5, Baton `0x01` & Code Count ] - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/**
 * Canonical module identifier registered inside `ACTIVE_AUDITORS` for Block 4 Audit.
 *
 * # Value & Invariants
 * Fixed non-empty dot-separated identifier pinned by Block 4 `audit_types_static_proof`.
 *
 * # Diagnostic & DAR Codes
 * Empty identity fails Block 4 static proof with `[E-AUDT-0406 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_AID   ||
pub const AUDIT_AUDITOR_ID: &str = "omnicode.track7.validator.omnicheck.auditors.audit";                           // ==| || [PIN] AUD_ID    ||
/**
 * Canonical dot-separated leaf identifier matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Non-empty static string pinned by `can_commit_audit_types` and re-exported as
 * `AUDIT_TYPES_CLOSING_ID`.
 *
 * # Diagnostic & DAR Codes
 * Empty identifier blocks leaf commit with `[E-AUDT-0406 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_MOD   ||
pub const AUDIT_TYPES_MODULE_ID: &str =                                                                              // | || [O.3] MOD_0     ||
    "omnicode.track7.validator.omnicheck.auditors.framework.audit.types";                                          // ==| || [PIN] MOD_ID    ||
/**
 * Interface revision pin for `audit::types` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed at `5` matching Block 1 `@interface_rev Rev 5`; verified statically in Block 4.
 *
 * # Diagnostic & DAR Codes
 * Revision drift triggers `[E-AUDT-0406 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const AUDIT_TYPES_REV: u32 = 5;                                                                                // ==| || [PIN] REV=5     ||
/**
 * Intra-capsule leaf baton bit owned by `audit::types` (`0x01`).
 *
 * # Value & Invariants
 * Bit `0` (`0x01`) of `AUDIT_FULL_MASK` (`0x07`); released strictly by
 * [`commit_audit_types_baton`].
 *
 * # Diagnostic & DAR Codes
 * Missing baton bit surfaces as `[E-AUDT-0406 | Tryte5 243/0xF3 Halt]` inside `audit::mod`.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const AUDIT_TYPES_BATON_BIT: u32 = 0x01;                                                                       // ==| || [PIN] BIT=0x01  ||
/**
 * Count of canonical `DIAG_AUDT_0401..0406` diagnostic presets registered in `crate::error`.
 *
 * # Value & Invariants
 * Fixed at `6`; pinned by Block 4 `A.1` assertions and Block 5 `can_commit_audit_types`.
 *
 * # Diagnostic & DAR Codes
 * Mismatch with `6` trips `[E-AUDT-0406 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_CNT   ||
pub const AUDIT_DIAG_CODE_COUNT: u8 = 6;                                                                           // ==| || [PIN] DIAGS=6   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Audit Contract Profile, Assessment & 12B/16B Proof PODs | Z=0 ONTOLOGY ]-------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `AuditContractProfile`, `AuditAssessment`, `AuditTypesStatus`, 12B & 16B `#[repr(C)]` PODs. | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Decouples Block 4 QA taxonomy across all 4 grains from scanning (`scan`) and DAR grading (`verify`).| || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Plain Rust structs plus fixed-size `#[repr(C)]` PODs verified statically in Block 4 `A.1`.          | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Audit Contract Profile, Assessment & Quad-State PODs ([MIN/REQ]) ]--------------------------------- | || [O.4.1] STRUCTS ||
// || | - - [ Group O.4.1.a: `AuditContractProfile`, `AuditAssessment`, Status, 12B & 16B PODs ] - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Deterministic Block 4 QA vector extracted from `A.0..A.N` rooms, Shell/JSON/JSONC audit
 * benches, and active verification/validation definitions for `@audit_contract` honesty checks.
 *
 * # Fields
 * Captures `@audit_contract` promises, `A.0..A.N` chambers and 4-level coordinates, V&V
 * counters, destructive-op/leakage traps, and 4-grain JSON/JSONC/Shell bench flags.
 *
 * # Invariants
 * Default instance (`AuditContractProfile::default()`) has zero faults, zero destructive ops,
 * and zero leakage (`has_hard_scan_faults() == false`).
 *
 * # Diagnostic & DAR Codes
 * - `frame_geometry_errors` maps to `[E-AUDT-0402 | Tryte5 249/0xF9 TrapBounds]`.
 * - `contradictions` maps to `[E-AUDT-0403 | Tryte5 251/0xFB TrapParityCrc]`.
 * - `has_destructive_ops` / `has_block_leakage` maps to `[E-AUDT-0404 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.4] DOC_ACP   ||
#[derive(Debug, Clone, Default, PartialEq, Eq)]                                                                      // | || [O.4] ACP_DRV   ||
pub struct AuditContractProfile {                                                                                    // | || [O.4] ACP_DEF   ||
    /**
     * Declared `@audit_contract` or JSON `"audit_contract"` key-value promises (lowercased).
     */                                                                                                              // | || [O.4] ACP_D01   ||
    pub declared_contract: BTreeMap<String, String>,                                                                 // | || [O.4] ACP_F01   ||
    /**
     * Ordered `(room_idx, class_tag)` pairs declared inside `A.0` QA Index.
     */                                                                                                              // | || [O.4] ACP_D02   ||
    pub qa_index_rooms: Vec<(usize, Option<String>)>,                                                                // | || [O.4] ACP_F02   ||
    /**
     * Ordered `A.1..A.N` chamber indices detected below `A.0`.
     */                                                                                                              // | || [O.4] ACP_D03   ||
    pub room_numbers: Vec<usize>,                                                                                    // | || [O.4] ACP_F03   ||
    /**
     * Observed room tags (`VERIFY`, `VALIDATE`, `ASSERT`, `TRIAD`, `EMERGE`, `PROOF`, `WHY`).
     */                                                                                                              // | || [O.4] ACP_D04   ||
    pub room_classes: BTreeMap<usize, Option<String>>,                                                               // | || [O.4] ACP_F04   ||
    /**
     * Detected `A.1..A.N` or `P.1..P.N` QA room declarations inside Block 4.
     */                                                                                                              // | || [O.4] ACP_D05   ||
    pub rooms_found: Vec<String>,                                                                                    // | || [O.4] ACP_F05   ||
    /**
     * Detected `Z=+1`, `Z=0`, `Z=-1` structural relief markers inside Block 4.
     */                                                                                                              // | || [O.4] ACP_D06   ||
    pub z_markers_found: Vec<String>,                                                                                // | || [O.4] ACP_F06   ||
    /**
     * True when a `BLOCK 4:` banner line or JSON `"block_4_audit"` key exists.
     */                                                                                                              // | || [O.4] ACP_D07   ||
    pub has_block4_banner: bool,                                                                                     // | || [O.4] ACP_F07   ||
    /**
     * True when Block 4 opens a Sovereign Audit Frame (`143`/`140`) or Open-Border span (`100`).
     */                                                                                                              // | || [O.4] ACP_D08   ||
    pub has_140_frame: bool,                                                                                         // | || [O.4] ACP_F08   ||
    /**
     * Detected width of the Block 4 Audit Frame (`143`, `140`, `100`, or `0`).
     */                                                                                                              // | || [O.4] ACP_D09   ||
    pub detected_vault_cols: usize,                                                                                  // | || [O.4] ACP_F09   ||
    /**
     * True when Block 4 declares `A.0` (`QA Index`), `P.0`, or JSON `"a0_qa_index"`.
     */                                                                                                              // | || [O.4] ACP_D10   ||
    pub has_qa_map: bool,                                                                                            // | || [O.4] ACP_F10   ||
    /**
     * True when `A.0` entries carry explicit class tags (`[VERIFY]`..`[EMERGE]`).
     */                                                                                                              // | || [O.4] ACP_D11   ||
    pub has_qa_class_tags: bool,                                                                                     // | || [O.4] ACP_F11   ||
    /**
     * True when legacy split directives (`@audit_layers` / `@audit_guarantees`) appear.
     */                                                                                                              // | || [O.4] ACP_D12   ||
    pub has_legacy_split_directives: bool,                                                                           // | || [O.4] ACP_F12   ||
    /**
     * True when minimal/skeleton marker (`@archetype skeleton` / `@audit_skeleton`) appears.
     */                                                                                                              // | || [O.4] ACP_D13   ||
    pub has_skeleton_marker: bool,                                                                                   // | || [O.4] ACP_F13   ||
    /**
     * True when unframed Block 4 carries active legacy code/tables or `Sub-Assembly 4.x`.
     */                                                                                                              // | || [O.4] ACP_D14   ||
    pub has_legacy_active_code: bool,                                                                                // | || [O.4] ACP_F14   ||
    /**
     * True when Block 4 contains non-empty QA rooms or active test code.
     */                                                                                                              // | || [O.4] ACP_D15   ||
    pub has_content: bool,                                                                                           // | || [O.4] ACP_F15   ||
    /**
     * True when Block 4 flow-handoff markers (`AUDIT`, `CLOSING`, `T4`, `-->`) appear.
     */                                                                                                              // | || [O.4] ACP_D16   ||
    pub has_flow_gate: bool,                                                                                         // | || [O.4] ACP_F16   ||
    /**
     * True when dual-audience Block 4 WHY rationale appears (`Everyday` + `Systems`).
     */                                                                                                              // | || [O.4] ACP_D17   ||
    pub has_dual_audience: bool,                                                                                     // | || [O.4] ACP_F17   ||
    /**
     * True when tri-audience (`Everyday` + `Intermediate` + `Senior/Systems/CPI-SI`) appears.
     */                                                                                                              // | || [O.4] ACP_D18   ||
    pub has_tri_audience: bool,                                                                                      // | || [O.4] ACP_F18   ||
    /**
     * True when Block 2, Block 3, or Block 5 sections leaked into Block 4.
     */                                                                                                              // | || [O.4] ACP_D19   ||
    pub has_block_leakage: bool,                                                                                     // | || [O.4] ACP_F19   ||
    /**
     * True when active destructive cleanup commands (`rm -rf`, `file(REMOVE`) appear.
     */                                                                                                              // | || [O.4] ACP_D20   ||
    pub has_destructive_ops: bool,                                                                                   // | || [O.4] ACP_F20   ||
    /**
     * True when `[dev-dependencies]` / `[[dev-dependencies]]` appears in Block 4.
     */                                                                                                              // | || [O.4] ACP_D21   ||
    pub dev_deps_declared: bool,                                                                                     // | || [O.4] ACP_F21   ||
    /**
     * True when `[dev-dependencies]` contains zero dependency entries.
     */                                                                                                              // | || [O.4] ACP_D22   ||
    pub dev_deps_empty: bool,                                                                                        // | || [O.4] ACP_F22   ||
    /**
     * True when `[package.metadata.audit*]` appears in Block 4.
     */                                                                                                              // | || [O.4] ACP_D23   ||
    pub has_pkg_audit_table: bool,                                                                                   // | || [O.4] ACP_F23   ||
    /**
     * Active TOML table headers `(line_no, section)` found inside Block 4.
     */                                                                                                              // | || [O.4] ACP_D24   ||
    pub observed_active_toml_tables: Vec<(usize, String)>,                                                           // | || [O.4] ACP_F24   ||
    /**
     * Observed count of CTest targets computed from loops/rosters when present.
     */                                                                                                              // | || [O.4] ACP_D25   ||
    pub observed_ctest_targets: Option<usize>,                                                                       // | || [O.4] ACP_F25   ||
    /**
     * Expected CTest total from `if(NOT ... EQUAL N)` parity guard when present.
     */                                                                                                              // | || [O.4] ACP_D26   ||
    pub cmake_expected_total: Option<usize>,                                                                         // | || [O.4] ACP_F26   ||
    /**
     * True when Block 4 delegates probe registration via `include(*probe*|*matrix*)`.
     */                                                                                                              // | || [O.4] ACP_D27   ||
    pub cmake_delegates_probe_include: bool,                                                                         // | || [O.4] ACP_F27   ||
    /**
     * True when `T4` tripwire grammar (`+1`, `0`, `-1`, `NULL` / `t4_halt_conditions`) appears.
     */                                                                                                              // | || [O.4] ACP_D28   ||
    pub has_t4_tripwires: bool,                                                                                      // | || [O.4] ACP_F28   ||
    /**
     * True when both Verification (`verify`) and Validation (`validate`) signals appear.
     */                                                                                                              // | || [O.4] ACP_D29   ||
    pub has_v_and_v_separation: bool,                                                                                // | || [O.4] ACP_F29   ||
    /**
     * True when explicit min/max/parity/static_assert bounds appear in Block 4.
     */                                                                                                              // | || [O.4] ACP_D30   ||
    pub observed_bounds_checked: bool,                                                                               // | || [O.4] ACP_F30   ||
    /**
     * Count of compile-time `OMNI_STATIC_ASSERT` / `static_assert` pins in C Block 4.
     */                                                                                                              // | || [O.4] ACP_D31   ||
    pub observed_c_static_asserts: usize,                                                                            // | || [O.4] ACP_F31   ||
    /**
     * True when active C Block 4 defines a `_self_audit` fn or `PREFLIGHT_OK` probe.
     */                                                                                                              // | || [O.4] ACP_D32   ||
    pub observed_c_self_audit: bool,                                                                                 // | || [O.4] ACP_F32   ||
    /**
     * True when Block 4 labels distinguish Catch, Throw, and Tripwire signal tiers.
     */                                                                                                              // | || [O.4] ACP_D33   ||
    pub observed_signal_triad: bool,                                                                                 // | || [O.4] ACP_F33   ||
    /**
     * True when active C Block 4 executes `OMNI_CATCH_OR`/`OMNI_THROW_IF`/`OMNI_TRIPWIRE`.
     */                                                                                                              // | || [O.4] ACP_D34   ||
    pub observed_c_triad_code: bool,                                                                                 // | || [O.4] ACP_F34   ||
    /**
     * True when Block 4 labels distinguish all 4 Quad states (Clear/Catch/Throw/Tripwire).
     */                                                                                                              // | || [O.4] ACP_D35   ||
    pub observed_signal_quad: bool,                                                                                  // | || [O.4] ACP_F35   ||
    /**
     * True when active C Block 4 executes Clear + Catch + Throw + Tripwire macros.
     */                                                                                                              // | || [O.4] ACP_D36   ||
    pub observed_c_quad_code: bool,                                                                                  // | || [O.4] ACP_F36   ||
    /**
     * True when forbidden heap allocator calls appear in active Block 4 C/Rust code.
     */                                                                                                              // | || [O.4] ACP_D37   ||
    pub observed_has_heap_alloc: bool,                                                                               // | || [O.4] ACP_F37   ||
    /**
     * True when active Block 4 C code uses raw `NULL` instead of `OMNI_NULL`.
     */                                                                                                              // | || [O.4] ACP_D38   ||
    pub observed_c_raw_null: bool,                                                                                   // | || [O.4] ACP_F38   ||
    /**
     * Count of compile-time `const _: () = assert!` pins in Rust Block 4.
     */                                                                                                              // | || [O.4] ACP_D39   ||
    pub observed_rust_const_asserts: usize,                                                                          // | || [O.4] ACP_F39   ||
    /**
     * True when active Rust Block 4 defines a `_self_audit(` fn.
     */                                                                                                              // | || [O.4] ACP_D40   ||
    pub observed_rust_self_audit: bool,                                                                              // | || [O.4] ACP_F40   ||
    /**
     * Count of `#[test]` items inside Rust Block 4.
     */                                                                                                              // | || [O.4] ACP_D41   ||
    pub observed_rust_unit_tests: usize,                                                                             // | || [O.4] ACP_F41   ||
    /**
     * True when Block 4 declares Sections 1..4 (Always Pass..Emergence).
     */                                                                                                              // | || [O.4] ACP_D42   ||
    pub observed_rust_four_sections: bool,                                                                           // | || [O.4] ACP_F42   ||
    /**
     * True when active Go Block 4 defines a `Preflight*` or `*SelfAudit(` probe.
     */                                                                                                              // | || [O.4] ACP_D43   ||
    pub observed_go_self_audit: bool,                                                                                // | || [O.4] ACP_F43   ||
    /**
     * Count of `func Test*` / `func Benchmark*` items inside Go Block 4.
     */                                                                                                              // | || [O.4] ACP_D44   ||
    pub observed_go_unit_tests: usize,                                                                               // | || [O.4] ACP_F44   ||
    /**
     * True when Block 4 covers all 4 epistemic proof sections (Always Pass..Emergence).
     */                                                                                                              // | || [O.4] ACP_D45   ||
    pub observed_four_proof_sections: bool,                                                                          // | || [O.4] ACP_F45   ||
    /**
     * True when Block 4 contains a live relational assertions section/table.
     */                                                                                                              // | || [O.4] ACP_D46   ||
    pub observed_live_assertions: bool,                                                                              // | || [O.4] ACP_F46   ||
    /**
     * True when Block 4 declares a `[audit.dar]` / `DAR_MAP` / JSON `"dar_map"` table.
     */                                                                                                              // | || [O.4] ACP_D47   ||
    pub observed_dar_table: bool,                                                                                    // | || [O.4] ACP_F47   ||
    /**
     * True when Block 4 declares a `[audit.proof_sheet]` / `[PROOF]` / `"a5_proof_sheet"`.
     */                                                                                                              // | || [O.4] ACP_D48   ||
    pub observed_proof_sheet: bool,                                                                                  // | || [O.4] ACP_F48   ||
    /**
     * Ordered `(room, subsection)` tags (`A.1.1`, `A.4.3`) inside Block 4 rooms.
     */                                                                                                              // | || [O.4] ACP_D49   ||
    pub subsections_found: Vec<(usize, usize)>,                                                                      // | || [O.4] ACP_F49   ||
    /**
     * Extracted 3-level `Subsection` coordinates (`---[ A.y.z: ... ]---`) inside Block 4.
     */                                                                                                              // | || [O.4] ACP_D50   ||
    pub hierarchy_subsections_found: Vec<SubsectionCoord>,                                                           // | || [O.4] ACP_F50   ||
    /**
     * Extracted 4-level `Group` coordinates (`- - [ Group A.y.z.<g>: ... ] - -`) inside Block 4.
     */                                                                                                              // | || [O.4] ACP_D51   ||
    pub groups_found: Vec<GroupCoord>,                                                                               // | || [O.4] ACP_F51   ||
    /**
     * Working rooms `A.1..A.5` (excluding `A.0` and `[WHY]`) missing `DOC: WHAT/WHY/HOW`.
     */                                                                                                              // | || [O.4] ACP_D52   ||
    pub working_rooms_missing_doc: Vec<usize>,                                                                       // | || [O.4] ACP_F52   ||
    /**
     * True when a working room carries a detached `+ - [ DOC:` sub-box instead of welded `DOC:`.
     */                                                                                                              // | || [O.4] ACP_D53   ||
    pub has_detached_doc_subbox: bool,                                                                               // | || [O.4] ACP_F53   ||
    /**
     * Proof rooms `A.1..A.4` missing any `A.x.y:` subsection divider.
     */                                                                                                              // | || [O.4] ACP_D54   ||
    pub working_rooms_missing_subsections: Vec<usize>,                                                               // | || [O.4] ACP_F54   ||
    /**
     * Block 4 lines carrying empty double-bar right gutters.
     */                                                                                                              // | || [O.4] ACP_D55   ||
    pub blank_gutter_lines: Vec<usize>,                                                                              // | || [O.4] ACP_F55   ||
    /**
     * Uncommented root `[audit.*]` tables found inside a Cargo-strict manifest.
     */                                                                                                              // | || [O.4] ACP_D56   ||
    pub cargo_audit_forbidden_tables: Vec<(usize, String)>,                                                          // | || [O.4] ACP_F56   ||
    /**
     * C++ `-fno-exceptions` or `-fno-rtti` violations detected in active Block 4 code.
     */                                                                                                              // | || [O.4] ACP_D57   ||
    pub cpp_forbidden_errors: Vec<(usize, String)>,                                                                  // | || [O.4] ACP_F57   ||
    /**
     * Hard geometry or monotonic/class errors observed inside Block 4.
     */                                                                                                              // | || [O.4] ACP_D58   ||
    pub frame_geometry_errors: Vec<(usize, String)>,                                                                 // | || [O.4] ACP_F58   ||
    /**
     * Direct contradictions between declared `@audit_contract` and live Block 4 QA.
     */                                                                                                              // | || [O.4] ACP_D59   ||
    pub contradictions: Vec<String>,                                                                                 // | || [O.4] ACP_F59   ||
    /**
     * True when Block 4 uses modern `100`-col tagged open-border ceilings/floors.
     */                                                                                                              // | || [O.4] ACP_D60   ||
    pub is_open_border_doc: bool,                                                                                    // | || [O.4] ACP_F60   ||
    /**
     * Optional `domain:<tag>` extracted from Block 1 `@tags` when present.
     */                                                                                                              // | || [O.4] ACP_D61   ||
    pub observed_block1_domain: Option<String>,                                                                      // | || [O.4] ACP_F61   ||
    /**
     * Optional `subsystems=<N>` extracted from Block 3 `@body_contract` when present.
     */                                                                                                              // | || [O.4] ACP_D62   ||
    pub observed_body_subsystems: Option<usize>,                                                                     // | || [O.4] ACP_F62   ||
    /**
     * Proof rooms (`1..=4`) carrying complete 4-state `T4_COND` discernment rules.
     */                                                                                                              // | || [O.4] ACP_D63   ||
    pub rooms_with_t4_conditions: Vec<usize>,                                                                        // | || [O.4] ACP_F63   ||
    /**
     * True when Block 4 was extracted from a pure RFC-8259 `"block_4_audit"` JSON object.
     */                                                                                                              // | || [O.4] ACP_D64   ||
    pub is_structured_json: bool,                                                                                    // | || [O.4] ACP_F64   ||
    /**
     * True when Block 4 uses inside-root `100`-col `//` open-border JSONC beams.
     */                                                                                                              // | || [O.4] ACP_D65   ||
    pub observed_jsonc_open_border: bool,                                                                            // | || [O.4] ACP_F65   ||
    /**
     * True when active Shell Block 4 defines a `*_self_audit()` function.
     */                                                                                                              // | || [O.4] ACP_D66   ||
    pub observed_shell_self_audit: bool,                                                                             // | || [O.4] ACP_F66   ||
    /**
     * True when active Shell Block 4 defines a `*_proof_sheet()` function.
     */                                                                                                              // | || [O.4] ACP_D67   ||
    pub observed_shell_proof_sheet: bool,                                                                            // | || [O.4] ACP_F67   ||
}                                                                                                                    // | || [O.4] ACP_END   ||
/**
 * Complete quad-state Block 4 Audit assessment outcome for a single audited file.
 *
 * # Fields
 * `tier`, `profile`, and `gaps`.
 *
 * # Invariants
 * When `tier == AuditTier::Standard`, `gaps` is empty and `profile.has_hard_scan_faults()` is
 * `false`.
 *
 * # Diagnostic & DAR Codes
 * `AuditTier::Misaligned` correlates with one or more `[E-AUDT-0401..0405]` DAR tickets.
 */                                                                                                                  // | || [O.4] DOC_AA    ||
#[derive(Debug, Clone)]                                                                                              // | || [O.4] AA_DRV    ||
pub struct AuditAssessment {                                                                                         // | || [O.4] AA_DEF    ||
    /**
     * Final quad-state classification (`Standard`, `Minimal`, `AlignedOutdated`, `Misaligned`).
     */                                                                                                              // | || [O.4] AA_D1     ||
    pub tier: AuditTier,                                                                                             // | || [O.4] AA_F1     ||
    /**
     * Extracted Block 4 QA rooms, V&V counters, and contract honesty profile.
     */                                                                                                              // | || [O.4] AA_D2     ||
    pub profile: AuditContractProfile,                                                                               // | || [O.4] AA_F2     ||
    /**
     * Itemized upgrade debt gaps when `tier != Standard`.
     */                                                                                                              // | || [O.4] AA_D3     ||
    pub gaps: Vec<String>,                                                                                           // | || [O.4] AA_F3     ||
}                                                                                                                    // | || [O.4] AA_END    ||
/**
 * Quad-state T4 outcome for `audit::types` taxonomy evaluation (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed = 1`: dedicated Block 4 format kind maps deterministically.
 * - `Await = 0`: `Generic` fallback or standby `None` probe resting cleanly.
 * - `Rollback = -1`: Block 4 contract or class taxonomy anomaly.
 * - `Halt = -2`: Rung-3/6C interlock or self-audit trip.
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` single-byte signed discriminant carried directly inside `AuditTypesFlightCard`.
 *
 * # Invariants
 * Discriminants map strictly to Track 0 quad-state signs (`+1`, `0`, `-1`, `-2`).
 *
 * # Diagnostic & DAR Codes
 * - `Rollback (-1)`: `[E-AUDT-0403 | Tryte5 251/0xFB TrapParityCrc]`.
 * - `Halt (-2)`: `[E-AUDT-0406 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum AuditTypesStatus {                                                                                          // | || [O.4] ST_DEF    ||
    /**
     * Block 4 profile schema and DAR taxonomy verified cleanly (`+1:PROCEED`).
     */                                                                                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Generic fallback or standby probe resting cleanly (`0:AWAIT`).
     */                                                                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Block 4 contract or taxonomy anomaly caught (`[E-AUDT-0403 | Tryte5 251/0xFB]`).
     */                                                                                                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Lower-rung interlock or self-audit failure (`[E-AUDT-0406 | Tryte5 243/0xF3 Halt]`).
     */                                                                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding `audit::types` Flight Card POD emitted in Block 5.
 *
 * # Fields
 * `diag_count`, `section_count`, `macro_cpi`, `micro_si`, `rev_pin`, and `reserved`.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact `12` bytes, alignment `4`, zero hidden padding:
 * `u32 (4B) + u32 (4B) + i8 (1B) + i8 (1B) + u8 (1B) + u8 (1B) = 12B`.
 *
 * # Invariants
 * Synthesized once (`1x`) from [`audit_types_proof_sheet`]; `reserved` must remain `0`.
 *
 * # Diagnostic & DAR Codes
 * Projected via [`project_audit_types_diag_tag`] onto `"CLEAR"`,
 * `[E-AUDT-0403 | Tryte5 251/0xFB TrapParityCrc]`, or `[E-AUDT-0406 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct AuditTypesFlightCard {                                                                                    // | || [O.4] FC_DEF    ||
    /**
     * Active `DIAG_AUDT_*` preset count (`6`).
     */                                                                                                              // | || [O.4] FC_D1     ||
    pub diag_count: u32,                                                                                             // | || [POD] DIAGS     ||
    /**
     * Canonical epistemic proof section count (`4`: Always Pass..Emergence).
     */                                                                                                              // | || [O.4] FC_D2     ||
    pub section_count: u32,                                                                                          // | || [POD] SECS      ||
    /**
     * Macro CPI- rail ground clarity (`+1` clear, `-2` trip).
     */                                                                                                              // | || [O.4] FC_D3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /**
     * Micro -SI rail verdict (`+1/0/-1/-2`).
     */                                                                                                              // | || [O.4] FC_D4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /**
     * Pinned interface revision (`5`).
     */                                                                                                              // | || [O.4] FC_D5     ||
    pub rev_pin: u8,                                                                                                 // | || [POD] REV       ||
    /**
     * Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_D6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding `audit::types` Proof Sheet POD synthesized in `A.5`.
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
 * Interlocks downward on `CORE_SEALED`, `METADATA_SEALED`, `OPENING_SEALED`, and `BODY_SEALED`,
 * locking `earned_baton` non-zero (`0x01` in high 16 bits) strictly when valid and sound.
 *
 * # Diagnostic & DAR Codes
 * Encodes `escalation_code = 406` (`[E-AUDT-0406 | Tryte5 243/0xF3 Halt]`) on halt or `403`
 * (`[E-AUDT-0403 | Tryte5 251/0xFB TrapParityCrc]`) on rollback.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct AuditTypesProofSheet {                                                                                    // | || [O.4] PS_DEF    ||
    /**
     * Earned baton word (`AUDIT_TYPES_BATON_BIT = 0x01` in high 16 bits, else `0`).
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
// ||   : For Everyday Builders: Gives every file's Block 4 inspection bench one clear checklist before grading runs.   : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Separates `AuditContractProfile`, `AuditAssessment`, `DIAG_AUDT_0401..0406` &    : || [O.5] INTERMED  ||
// ||   :   12B/16B PODs cleanly from Block 4 scanning (`scan.rs`) and policy verification (`verify.rs`).               : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-6D (`0x01`) pure data leaf downward over `core`, `error` &         : || [O.5] ENGINE    ||
// ||   :   `metadata..body` with zero upward dependencies and exact 12B/16B `#[repr(C)]` C-ABI proof telemetry.        : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Audit Profile Queries & Evaluator         | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Profile Queries | [B.2] Assessment Queries | [B.3] Eval | [B.4] WHY/Contract  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Audit Types Map (class=rust_body.lib | B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 MAP ]--+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Profile Queries    : `has_hard_scan_faults`, `has_complete_contract` & `declared_class`.     | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Assessment Queries : `is_passing_tier` & `is_standard` predicates on `AuditAssessment`.      | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Types Evaluator    : `eval_audit_types_status` mapping file kinds onto T4 states.            | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Aud WHY & Gate : Strict zero-`#[test]` Body boundary + `@body_contract`.                 | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] AuditContractProfile Inspection Queries | Z=0 QUERIES ]---------------------------------------+ || [B.1] PROFILE   ||
// || | DOC: WHAT - Exposes pure read-only predicates over `AuditContractProfile` for scanner, verifier & tests.        | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates duplicated fault/hazard checks across `audit::scan`, `audit::verify` & `framework`.      | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Non-mutating `&self` methods (`zero_unsafe`, zero I/O) with full multi-line docstrings.             | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Fault, Contract & Class Queries on `AuditContractProfile` ([MIN/REQ]) ]---------------------------- | || [B.1.1] QUERIES ||
// || | - - [ Group B.1.1.a: `has_hard_scan_faults`, `has_complete_contract` & `declared_class` ] - - - - - - - - - -   | || [GRP] B.1.1.a   ||
impl AuditContractProfile {                                                                                          // | || [B.1] IMP_ACP   ||
    /**
     * Returns `true` when extraction recorded any Block 4 geometry fault, destructive op,
     * block leakage, Cargo/C++ forbidden fault, or `@audit_contract` contradiction.
     *
     * # Arguments
     * - `&self`: Extracted [`AuditContractProfile`] under inspection.
     *
     * # Returns
     * `true` if any hard Block 4 geometry, forbidden table/C++, destructive-op, leakage, or
     * contradiction indicator is set, otherwise `false`.
     *
     * # Panics & Invariants
     * Pure non-mutating inspection with zero heap allocation; never panics.
     *
     * # Diagnostic & DAR Codes
     * - `frame_geometry_errors` maps to `[E-AUDT-0402 | Tryte5 249/0xF9 TrapBounds]`.
     * - `contradictions` maps to `[E-AUDT-0403 | Tryte5 251/0xFB TrapParityCrc]`.
     * - `has_destructive_ops` / `has_block_leakage` maps to
     *   `[E-AUDT-0404 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [B.1] DOC_HF    ||
    #[must_use]                                                                                                      // | || [B.1] MU_HF     ||
    pub fn has_hard_scan_faults(&self) -> bool {                                                                     // | || [B.1] FN_HF     ||
        !self.frame_geometry_errors.is_empty()                                                                       // | || [B.1] HF_1      ||
            || !self.cargo_audit_forbidden_tables.is_empty()                                                         // | || [B.1] HF_2      ||
            || !self.cpp_forbidden_errors.is_empty()                                                                 // | || [B.1] HF_3      ||
            || self.has_destructive_ops                                                                              // | || [B.1] HF_4      ||
            || self.has_block_leakage                                                                                // | || [B.1] HF_5      ||
            || !self.contradictions.is_empty()                                                                     // ==| || [B.1] HF_RET    ||
    }                                                                                                                // | || [B.1] FN_HFE    ||
    /**
     * Returns `true` when Block 4 declared a non-empty `@audit_contract` or JSON
     * `"audit_contract"` map with zero contradictions, zero leaks, and zero destructive ops.
     *
     * # Arguments
     * - `&self`: Extracted [`AuditContractProfile`] under inspection.
     *
     * # Returns
     * `true` when `declared_contract` is non-empty and all contradiction, destructive-op, and
     * leakage guards are clear, otherwise `false`.
     *
     * # Panics & Invariants
     * Pure read-only predicate with zero allocation; never panics.
     *
     * # Diagnostic & DAR Codes
     * Returns `false` whenever `[E-AUDT-0403 | Tryte5 251/0xFB TrapParityCrc]` or
     * `[E-AUDT-0404 | Tryte5 243/0xF3 Halt]` faults exist.
     */                                                                                                              // | || [B.1] DOC_CC    ||
    #[must_use]                                                                                                      // | || [B.1] MU_CC     ||
    pub fn has_complete_contract(&self) -> bool {                                                                    // | || [B.1] FN_CC     ||
        !self.declared_contract.is_empty()                                                                           // | || [B.1] CC_1      ||
            && self.contradictions.is_empty()                                                                        // | || [B.1] CC_2      ||
            && !self.has_destructive_ops                                                                             // | || [B.1] CC_3      ||
            && !self.has_block_leakage                                                                             // ==| || [B.1] CC_RET    ||
    }                                                                                                                // | || [B.1] FN_CCE    ||
    /**
     * Returns the lowercased `class` token declared inside `@audit_contract` or JSON
     * `"audit_contract"`, if present (e.g., `"rust_audit.lib"`, `"shell_audit.script"`).
     *
     * # Arguments
     * - `&self`: Extracted [`AuditContractProfile`] under inspection.
     *
     * # Returns
     * `Some(&str)` containing the declared class identifier, or `None` when absent.
     *
     * # Panics & Invariants
     * Pure borrowed lookup into `declared_contract`; never panics.
     *
     * # Diagnostic & DAR Codes
     * Invalid or conflicting classes feed `[E-AUDT-0405 | Tryte5 244/0xF4 Rollback]` in
     * `audit::verify`.
     */                                                                                                              // | || [B.1] DOC_DC    ||
    #[must_use]                                                                                                      // | || [B.1] MU_DC     ||
    pub fn declared_class(&self) -> Option<&str> {                                                                   // | || [B.1] FN_DC     ||
        self.declared_contract.get("class").map(String::as_str)                                                    // ==| || [B.1] DC_RET    ||
    }                                                                                                                // | || [B.1] FN_DCE    ||
}                                                                                                                    // | || [B.1] IMP_ACPE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> AuditAssessment Tier Predicates | Z=0 ASSESSMENT ]------------------------------------------+ || [B.2] ASSESS    ||
// || | DOC: WHAT - Classifies `AuditAssessment` pass/standard status for downstream callers and `framework/mod.rs`.    | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps quad-state tier checks uniform across Block 4 verification and unified 5-Block evaluation.    | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` / `&self` predicates matching `AuditTier` variants cleanly.                         | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Tier Passing & Standard Predicates ([MIN/REQ]) ]--------------------------------------------------- | || [B.2.1] TIERS   ||
// || | - - [ Group B.2.1.a: `is_passing_tier` & `is_standard` ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
impl AuditAssessment {                                                                                               // | || [B.2] IMP_AA    ||
    /**
     * Returns `true` when this Block 4 assessment cleared with zero hard errors
     * (`Standard`, `Minimal`, or `AlignedOutdated`).
     *
     * # Arguments
     * - `&self`: Graded [`AuditAssessment`] under inspection.
     *
     * # Returns
     * `true` for every [`AuditTier`] except `AuditTier::Misaligned`.
     *
     * # Panics & Invariants
     * Pure `const fn` matcher; never panics.
     *
     * # Diagnostic & DAR Codes
     * Returns `false` strictly when `AuditTier::Misaligned` emitted `[E-AUDT-0401..0405]`.
     */                                                                                                              // | || [B.2] DOC_PT    ||
    #[must_use]                                                                                                      // | || [B.2] MU_PT     ||
    pub const fn is_passing_tier(&self) -> bool {                                                                    // | || [B.2] FN_PT     ||
        !matches!(self.tier, AuditTier::Misaligned)                                                                // ==| || [B.2] PT_RET    ||
    }                                                                                                                // | || [B.2] FN_PTE    ||
    /**
     * Returns `true` strictly when this file achieved full `+1:STANDARD` Block 4 compliance
     * with zero upgrade debt gaps.
     *
     * # Arguments
     * - `&self`: Graded [`AuditAssessment`] under inspection.
     *
     * # Returns
     * `true` when `self.tier == AuditTier::Standard` and `self.gaps.is_empty()`, else `false`.
     *
     * # Panics & Invariants
     * Pure read-only predicate; never panics.
     *
     * # Diagnostic & DAR Codes
     * Confirms `+1:STANDARD` closure with zero `[E-AUDT-0401..0405]` faults and zero gaps.
     */                                                                                                              // | || [B.2] DOC_ST    ||
    #[must_use]                                                                                                      // | || [B.2] MU_ST     ||
    pub fn is_standard(&self) -> bool {                                                                              // | || [B.2] FN_ST     ||
        self.tier == AuditTier::Standard && self.gaps.is_empty()                                                   // ==| || [B.2] ST_RET    ||
    }                                                                                                                // | || [B.2] FN_STE    ||
}                                                                                                                    // | || [B.2] IMP_AAE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Types Evaluator | Z=0 PROTOCOL SURFACE ]--------------------------------------+ || [B.3] EVAL      ||
// || | DOC: WHAT - Evaluates an optional [`MetadataFileKind`] into [`AuditTypesStatus`] cleanly.                       | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 4 proof sheets and Block 5 projectors deterministic T4 semantics over Block 4 types.    | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - `None` or `Generic` -> `Await`, dedicated formats -> `Proceed` (`const fn`).                        | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Stack-Only Audit Types Evaluator ([STD]) ]--------------------------------------------------------- | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_audit_types_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Evaluates an optional [`MetadataFileKind`] into its quad-state [`AuditTypesStatus`].
 *
 * # Arguments
 * - `kind`: Optional [`MetadataFileKind`] under Block 4 taxonomy routing.
 *
 * # Returns
 * `AuditTypesStatus::Proceed` for dedicated format kinds, or `AuditTypesStatus::Await` for
 * `None` and `MetadataFileKind::Generic`.
 *
 * # Panics & Invariants
 * Pure `const fn` zero-heap total matcher; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Dedicated format kinds (`Adoc..Jsonc`) -> `AuditTypesStatus::Proceed` (`+1:PROCEED`).
 * - `None` or [`MetadataFileKind::Generic`] -> `AuditTypesStatus::Await` (`0:AWAIT`).
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_audit_types_status(kind: Option<MetadataFileKind>) -> AuditTypesStatus {                           // | || [B.3] FN_EV     ||
    match kind {                                                                                                     // | || [B.3] EV_MT     ||
        None | Some(MetadataFileKind::Generic) => AuditTypesStatus::Await,                                           // | || [B.3] EV_AW     ||
        Some(_) => AuditTypesStatus::Proceed,                                                                      // ==| || [B.3] EV_PR     ||
    }                                                                                                                // | || [B.3] EV_MTE    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Exposes simple pass/standard checks over every file's Block 4 inspection bench.        : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Centralizes `AuditContractProfile` and `AuditAssessment` query methods so        : || [B.4] INTERMED  ||
// ||   :   `audit::scan`, `audit::verify`, and `framework/mod.rs` never duplicate hazard or leakage checks.            : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-6D (`0x01`) `rust_body.lib` leaf (`no_leak=true`)         : || [B.4] ENGINE    ||
// ||   :   strictly downward over `core`, `error`, and `metadata..body` with zero test leakage or upward imports.      : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true | zero_unsafe=true : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT BLOCK | [V-SPACE] +1 VERITAS | BODY --> AUDIT | Audit Types Proof & Self-Audit      | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Proofs: [A.0] Index | [A.1] VERIFY | [A.2] VALIDATE | [A.3] ASSERT | [A.4] EMERGE | [A.5] PROOF | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: AUDIT INDEX (class=rust_audit.lib | 4x4 Fractal DAR | BODY --> AUDIT) | Z=0 INDEX ]--------------------+ || [A.0] INDEX     ||
// || | - [class] rust_audit.lib  : Rung-6D (`0x01`) static ABI calipers, taxonomy self-audit & 16B Proof Sheet.        | || [A.0] CLASS     ||
// || | - [A.1] [VERIFY]   [MIN/REQ] Static Calipers  : 12B FlightCard, 16B ProofSheet, Rev 5, baton `0x01`, 6 codes.   | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] [STD]     Self-Audit Probe : `audit_types_self_audit` + `DIAG_AUDT_0401..0406` uniqueness.   | || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   [STD]     Triad Gate & DAR : `audit_types_triad_gate` (`const fn`) + 4-row DAR table.        | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   [STD]     Inline 4-Sec Mod : Zero-heap `#[cfg(test)]` tests for profile & tier predicates.   | || [A.0] ITEM_4    ||
// || | - [A.5] [PROOF]    [STD]     16B Proof Sheet  : `audit_types_proof_sheet` releasing leaf baton `0x01`.          | || [A.0] ITEM_5    ||
// || | - [A.6] [WHY]      [MIN/REQ] Audit Contract   : Tri-Audience WHY + `@audit_contract`.                           | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Compile-Time ABI & Diagnostic Calipers | Z=0 STATIC ]-----------------------------------------+ || [A.1] STATIC    ||
// || | DOC: WHAT - Pins exact 12B FlightCard, 16B ProofSheet, Rev 5, baton `0x01` & 6 `DIAG_AUDT_*` subcodes.          | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Catches POD padding drift or lower-rung interlock breaks at compile time with zero runtime cost.    | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - `const _: () = assert!(...)` plus `pub const fn audit_types_static_proof() -> bool`.                | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Compile-Time Size, Interlock & Diagnostic Subcode Pins ([MIN/REQ]) ]------------------------------- | || [A.1.1] CALIPER ||
// || | - - [ Group A.1.1.a: ABI Size, Downward Seals & `DIAG_AUDT_0401..0406` Assertions ] - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(core::mem::size_of::<AuditTypesFlightCard>() == 12);                                           // | || [A.1] SZ_FC     ||
const _: () = assert!(core::mem::align_of::<AuditTypesFlightCard>() == 4);                                           // | || [A.1] AL_FC     ||
const _: () = assert!(core::mem::size_of::<AuditTypesProofSheet>() == 16);                                           // | || [A.1] SZ_PS     ||
const _: () = assert!(core::mem::align_of::<AuditTypesProofSheet>() == 4);                                           // | || [A.1] AL_PS     ||
const _: () = assert!(                                                                                               // | || [A.1] PIN_REV0  ||
    AUDIT_TYPES_REV == 5 && AUDIT_TYPES_BATON_BIT == 0x01 && AUDIT_DIAG_CODE_COUNT == 6                              // | || [A.1] PIN_REV   ||
);                                                                                                                   // | || [A.1] PIN_REV1  ||
const _: () = assert!(                                                                                               // | || [A.1] PIN_DWN0  ||
    CORE_SEALED == 1 && METADATA_SEALED == 1 && OPENING_SEALED == 1 && BODY_SEALED == 1                              // | || [A.1] PIN_DWN   ||
);                                                                                                                   // | || [A.1] PIN_DWN1  ||
const _: () = assert!(                                                                                               // | || [A.1] PIN_D12A  ||
    DIAG_AUDT_BANNER_MISSING.subcode == 401 && DIAG_AUDT_GEOMETRY_DRIFT.subcode == 402                               // | || [A.1] PIN_D12   ||
);                                                                                                                   // | || [A.1] PIN_D12B  ||
const _: () = assert!(                                                                                               // | || [A.1] PIN_D34A  ||
    DIAG_AUDT_CONTRACT_DRIFT.subcode == 403 && DIAG_AUDT_DESTRUCTIVE_LEAK.subcode == 404                             // | || [A.1] PIN_D34   ||
);                                                                                                                   // | || [A.1] PIN_D34B  ||
const _: () = assert!(                                                                                               // | || [A.1] PIN_D56A  ||
    DIAG_AUDT_CLASS_CONFLICT.subcode == 405 && DIAG_AUDT_SELF_AUDIT_HALT.subcode == 406                              // | || [A.1] PIN_D56   ||
);                                                                                                                   // | || [A.1] PIN_D56B  ||
/**
 * Compile-time `const` proof certifying Rung-6D (`0x01`) `audit::types` ABI sizes, downward
 * seals (`CORE_SEALED..BODY_SEALED`), and all 6 `DIAG_AUDT_0401..0406` presets.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `true` when `AuditTypesFlightCard` (`12` B), `AuditTypesProofSheet` (`16` B), Rev `5`,
 * baton `0x01`, downward seals, non-empty `AUDIT_AUDITOR_ID`, and `6` DAR codes all hold.
 *
 * # Panics & Invariants
 * Never panics; pure `const fn` backed by compile-time `const _: () = assert!(...)` pins.
 *
 * # Diagnostic & DAR Codes
 * A `false` return trips `[E-AUDT-0406 | Tryte5 243/0xF3 Halt]` inside `audit_types_self_audit`.
 */                                                                                                                  // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn audit_types_static_proof() -> bool {                                                                    // | || [A.1] FN_SP     ||
    core::mem::size_of::<AuditTypesFlightCard>() == 12                                                               // | || [A.1] SP_FC     ||
        && core::mem::size_of::<AuditTypesProofSheet>() == 16                                                        // | || [A.1] SP_PS     ||
        && AUDIT_TYPES_REV == 5                                                                                      // | || [A.1] SP_REV    ||
        && AUDIT_TYPES_BATON_BIT == 0x01                                                                             // | || [A.1] SP_BTN    ||
        && CORE_SEALED == 1                                                                                          // | || [A.1] SP_CR     ||
        && METADATA_SEALED == 1                                                                                      // | || [A.1] SP_MT     ||
        && OPENING_SEALED == 1                                                                                       // | || [A.1] SP_OP     ||
        && BODY_SEALED == 1                                                                                          // | || [A.1] SP_BD     ||
        && !AUDIT_AUDITOR_ID.is_empty()                                                                              // | || [A.1] SP_ID     ||
        && AUDIT_DIAG_CODE_COUNT == 6                                                                              // ==| || [A.1] SP_CNT    ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Live Taxonomy Self-Audit Probe | Z=0 VALIDATE ]---------------------------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies static calipers, profile defaults, assessment tiers & diagnostic code distinctness.        | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Feeds `audit/mod.rs` a crisp `Result<(), &'static str>` before `audit::scan` runs.                  | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure stack probe exercising `AuditContractProfile`, `AuditAssessment` & `eval_audit_types_status`.  | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Runtime Taxonomy Self-Audit ([STD]) ]-------------------------------------------------------------- | || [A.2.1] SELF    ||
// || | - - [ Group A.2.1.a: `audit_types_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Runs a zero-I/O self-audit over `audit::types` ABI calipers, `DIAG_AUDT_0401..0406` codes,
 * and [`eval_audit_types_status`] routing across dedicated and generic file kinds.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `Ok(())` when static calipers, empty-profile invariants, and kind routing all hold.
 *
 * # Errors
 * Returns `Err("E-AUDT-0406")` if any ABI invariant, seal, or taxonomy probe fails.
 *
 * # Panics & Invariants
 * Never panics; executes strictly in memory over stack values with zero filesystem I/O.
 *
 * # Diagnostic & DAR Codes
 * - `[E-AUDT-0406 | Tryte5 243/0xF3 Halt]`: broken caliper or taxonomy self-audit failure.
 * - Pins `[E-AUDT-0401..0406]` subcode integrity before `audit::scan` and `audit::verify`.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn audit_types_self_audit() -> Result<(), &'static str> {                                                        // | || [A.2] FN_SA     ||
    if !audit_types_static_proof() { return Err("E-AUDT-0406"); }                                                    // | || [A.2] SA_SP     ||
    let empty = AuditContractProfile::default();                                                                     // | || [A.2] SA_DEF    ||
    if empty.has_hard_scan_faults()                                                                                  // | || [A.2] SA_CHK0   ||
        || empty.has_complete_contract()                                                                             // | || [A.2] SA_CHK0B  ||
        || empty.declared_class().is_some()                                                                          // | || [A.2] SA_CHK0C  ||
    {                                                                                                                // | || [A.2] SA_CHK0D  ||
        return Err("E-AUDT-0406");                                                                                   // | || [A.2] SA_CHK1   ||
    }                                                                                                                // | || [A.2] SA_CHKE   ||
    if eval_audit_types_status(Some(MetadataFileKind::Rust)) != AuditTypesStatus::Proceed                            // | || [A.2] SA_EV0    ||
        || eval_audit_types_status(Some(MetadataFileKind::Shell)) != AuditTypesStatus::Proceed                       // | || [A.2] SA_EV1    ||
        || eval_audit_types_status(Some(MetadataFileKind::Json)) != AuditTypesStatus::Proceed                        // | || [A.2] SA_EV2    ||
        || eval_audit_types_status(Some(MetadataFileKind::Jsonc)) != AuditTypesStatus::Proceed                       // | || [A.2] SA_EV3    ||
        || eval_audit_types_status(Some(MetadataFileKind::Generic)) != AuditTypesStatus::Await                       // | || [A.2] SA_EV4    ||
        || eval_audit_types_status(None) != AuditTypesStatus::Await                                                  // | || [A.2] SA_EV5    ||
    { return Err("E-AUDT-0406"); }                                                                                   // | || [A.2] SA_EVE    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Triad Gate & DAR Diagnostic Table | Z=0 ASSERT ]----------------------------------------------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Enforces stack-only `audit_types_triad_gate` (`const fn`) and documents DAR routes cleanly.         | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives `audit::types` O(1) const gating before `audit_types_proof_sheet` releases baton `0x01`.      | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Checks `audit_types_static_proof()` then maps optional `MetadataFileKind` onto `AuditTypesStatus`.  | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Triad Gate & DAR Coordinate Mapping ([STD]) ]------------------------------------------------------ | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `audit_types_triad_gate` & 4-Row DAR Fault Table ] - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
// || | DAR_ROW_1 | +1:PROCEED  | Tryte5 246 (0xF6) | CLEAR       | Dedicated Block 4 kind + static ABI pins clear.     | || [A.3] DAR_1     ||
// || | DAR_ROW_2 |  0:AWAIT    | Tryte5 245 (0xF5) | CLEAR       | Standby `None` or `Generic` fallback rests cleanly. | || [A.3] DAR_2     ||
// || | DAR_ROW_3 | -1:ROLLBACK | Tryte5 244 (0xF4) | E-AUDT-0403 | Profile taxonomy / contract anomaly isolated.       | || [A.3] DAR_3     ||
// || | DAR_ROW_4 | NULL:HALT   | Tryte5 243 (0xF3) | E-AUDT-0406 | Broken ABI caliper or downward seal halts leaf.     | || [A.3] DAR_4     ||
/**
 * Stack-only `const` triad gate pairing [`audit_types_static_proof`] with
 * [`eval_audit_types_status`].
 *
 * # Arguments
 * - `kind`: Optional [`MetadataFileKind`] to classify (`None` for standby).
 *
 * # Returns
 * [`AuditTypesStatus::Halt`] when static calipers fail; otherwise the
 * [`eval_audit_types_status`] verdict (`Proceed` for dedicated kinds, `Await` for standby).
 *
 * # Panics & Invariants
 * Never panics; pure zero-heap `const fn`.
 *
 * # Diagnostic & DAR Codes
 * - `Proceed (+1)`: `[Tryte5 246/0xF6 Proceed]` (`CLEAR`).
 * - `Await (0)`: `[Tryte5 245/0xF5 Await]` (`CLEAR`, standby `None`/`Generic`).
 * - `Rollback (-1)`: `[E-AUDT-0403 | Tryte5 251/0xFB TrapParityCrc]` (contract anomaly).
 * - `Halt (-2)`: `[E-AUDT-0406 | Tryte5 243/0xF3 Halt]` (broken caliper/seal).
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub const fn audit_types_triad_gate(kind: Option<MetadataFileKind>) -> AuditTypesStatus {                            // | || [A.3] FN_TG     ||
    if !audit_types_static_proof() { return AuditTypesStatus::Halt; }                                                // | || [A.3] TG_H      ||
    eval_audit_types_status(kind)                                                                                  // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Inline 4-Section Unit Tests | Z=0 EMERGE ]----------------------------------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Runs 4 inline unit tests over `AuditContractProfile`, `AuditAssessment`, ProofSheet & FlightCard.   | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms `audit::types` stays exact whenever fields or diagnostics change underneath.               | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test leakage into Block 3.                             | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline Unit Tests ([STD]) ]----------------------------------------------------------- | || [A.4.1] UNIT    ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    /**
     * Section 1 (Always Pass) inline unit test checking clean profile and `Standard` helpers.
     *
     * # Arguments
     * None.
     *
     * # Returns
     * `()` when `declared_class`, `has_complete_contract`, and `AuditAssessment` pass cleanly.
     *
     * # Panics & Invariants
     * Panics via `assert!`/`assert_eq!` if clean taxonomy predicates drift.
     *
     * # Diagnostic & DAR Codes
     * Proves clean profile yields zero `[E-AUDT-0401..0406]` faults (`Tryte5 246/0xF6`).
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_audit_types_sec1_always_pass_profile_and_assessment() {                                                  // | || [A.4] SEC1_PASS ||
        let mut p = AuditContractProfile::default();                                                                 // | || [A.4] T1_P      ||
        p.declared_contract.insert("class".into(), "shell_audit.script".into());                                     // | || [A.4] T1_CLS    ||
        assert!(!p.has_hard_scan_faults() && p.has_complete_contract());                                             // | || [A.4] T1_HF     ||
        assert_eq!(p.declared_class(), Some("shell_audit.script"));                                                  // | || [A.4] T1_DC     ||
        let a = AuditAssessment { tier: AuditTier::Standard, profile: p, gaps: Vec::new() };                         // | || [A.4] T1_A      ||
        assert!(a.is_passing_tier() && a.is_standard());                                                             // | || [A.4] T1_OK     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (Never Fail) inline unit test verifying destructive-op hazard & `Misaligned`.
     *
     * # Arguments
     * None.
     *
     * # Returns
     * `()` when `has_destructive_ops` flags hard faults and `Misaligned` fails tier helpers.
     *
     * # Panics & Invariants
     * Panics via `assert!` if destructive-op or `Misaligned` checks fail to trip.
     *
     * # Diagnostic & DAR Codes
     * Guards `[E-AUDT-0404 | Tryte5 243/0xF3 Halt]` hazard classification on profiles.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_audit_types_sec2_never_fail_hazard_and_misaligned() {                                                    // | || [A.4] SEC2_FAIL ||
        let p = AuditContractProfile { has_destructive_ops: true, ..Default::default() };                            // | || [A.4] T2_P      ||
        assert!(p.has_hard_scan_faults() && !p.has_complete_contract());                                             // | || [A.4] T2_HF     ||
        let a = AuditAssessment { tier: AuditTier::Misaligned, profile: p, gaps: vec!["g".into()] };                 // | || [A.4] T2_A      ||
        assert!(!a.is_passing_tier() && !a.is_standard());                                                           // | || [A.4] T2_BAD    ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (Invariants) inline unit test verifying triad routing and `DIAG_AUDT_*` pins.
     *
     * # Arguments
     * None.
     *
     * # Returns
     * `()` when `Json`/`Jsonc` route to `Proceed`, `Generic` to `Await`, and subcodes match.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if triad routing or subcodes `401`/`406` shift.
     *
     * # Diagnostic & DAR Codes
     * Pins `[E-AUDT-0401 | Tryte5 244/0xF4 Rollback]` and
     * `[E-AUDT-0406 | Tryte5 243/0xF3 Halt]` subcode invariants.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_audit_types_sec3_invariants_triad_and_diag_codes() {                                                     // | || [A.4] SEC3_INV  ||
        assert_eq!(audit_types_triad_gate(Some(MetadataFileKind::Json)), AuditTypesStatus::Proceed);                 // | || [A.4] T3_JS     ||
        assert_eq!(                                                                                                  // | || [A.4] T3_JCA    ||
            audit_types_triad_gate(Some(MetadataFileKind::Jsonc)),                                                   // | || [A.4] T3_JC     ||
            AuditTypesStatus::Proceed                                                                                // | || [A.4] T3_JCB    ||
        );                                                                                                           // | || [A.4] T3_JCC    ||
        assert_eq!(                                                                                                  // | || [A.4] T3_GNA    ||
            audit_types_triad_gate(Some(MetadataFileKind::Generic)),                                                 // | || [A.4] T3_GN     ||
            AuditTypesStatus::Await                                                                                  // | || [A.4] T3_GNB    ||
        );                                                                                                           // | || [A.4] T3_GNC    ||
        assert_eq!(DIAG_AUDT_BANNER_MISSING.subcode, 401);                                                           // | || [A.4] T3_D1     ||
        assert_eq!(DIAG_AUDT_SELF_AUDIT_HALT.subcode, 406);                                                          // | || [A.4] T3_D6     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (Emergence) inline unit test verifying 16B ProofSheet, FlightCard, and commit.
     *
     * # Arguments
     * None.
     *
     * # Returns
     * `()` when self-audit passes, ProofSheet is valid/sound, and baton `0x01` commits cleanly.
     *
     * # Panics & Invariants
     * Panics via `assert!`/`assert_eq!` if ProofSheet synthesis or Commit Law regresses.
     *
     * # Diagnostic & DAR Codes
     * Certifies zero `[E-AUDT-0406 | Tryte5 243/0xF3 Halt]` failures on leaf baton `0x01`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_audit_types_sec4_emergence_proof_sheet_and_commit() {                                                    // | || [A.4] SEC4_EMER ||
        let ps = audit_types_proof_sheet(Some(MetadataFileKind::Shell));                                             // | || [A.4] T4_PS     ||
        let card = audit_types_flight_card(Some(MetadataFileKind::Shell));                                           // | || [A.4] T4_FC     ||
        assert!(audit_types_self_audit().is_ok());                                                                   // | || [A.4] T4_SA     ||
        assert_eq!(ps.validity, 1);                                                                                  // | || [A.4] T4_V      ||
        assert_eq!(ps.soundness, 1);                                                                                 // | || [A.4] T4_S      ||
        assert_eq!(ps.earned_baton >> 16, AUDIT_TYPES_BATON_BIT);                                                    // | || [A.4] T4_BTN    ||
        assert_eq!(commit_audit_types_baton(&card), Ok(AUDIT_TYPES_BATON_BIT));                                      // | || [A.4] T4_CMT    ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16B Audit Types Proof Sheet Synthesizer | Z=0 PROOF ]-------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `AuditTypesProofSheet` once (`1x`) releasing leaf baton `0x01`.                     | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Supplies `audit/mod.rs` O(1) earned-baton rollup for Rung-6D leaf 1 without redundant loops.        | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Sec 1..4 meet-semilattice and packs `AUDIT_TYPES_BATON_BIT` into high 16 bits.            | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `audit_types_proof_sheet` & Baton `0x01` ] - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates Rung-6D (`0x01`) `audit::types` calipers and self-audit once (`1x`), returning a
 * fixed 16-byte [`AuditTypesProofSheet`] packing `AUDIT_TYPES_BATON_BIT` (`0x01`).
 *
 * # Arguments
 * - `kind`: Optional [`MetadataFileKind`] passed into Section 3 [`audit_types_triad_gate`].
 *
 * # Returns
 * A 16-byte `#[repr(C)]` [`AuditTypesProofSheet`] with monotone meet `t4_verdict`, validity,
 * soundness, escalation subcode, and `earned_baton` (`0x01 << 16` when valid and `t4 >= 0`).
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
pub fn audit_types_proof_sheet(kind: Option<MetadataFileKind>) -> AuditTypesProofSheet {                             // | || [A.5] FN_PS     ||
    let sec1: i8 = if audit_types_static_proof() { 1 } else { -2 };                                                  // | || [A.5] PS_S1     ||
    let sec2: i8 = if audit_types_self_audit().is_ok() { 1 } else { -2 };                                            // | || [A.5] PS_S2     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 { audit_types_triad_gate(kind) as i8 } else { -2 };                       // | || [A.5] PS_S3     ||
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
        (AUDIT_TYPES_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                  // | || [A.5] PS_B1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_BE     ||
    AuditTypesProofSheet {                                                                                           // | || [A.5] PS_LIT    ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_L1     ||
        sec1_verify: sec1, sec2_validate: sec2,                                                                      // | || [A.5] PS_L1B    ||
        sec3_triad: sec3, sec4_emerge: sec4, validity, soundness, t4_verdict: t4, reserved: 0,                       // | || [A.5] PS_L2     ||
    }                                                                                                              // ==| || [A.5] PS_RET    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms Block 4's audit schema and hazard flags stay crisp before scan runs.          : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pins 12B/16B PODs, 6 `DIAG_AUDT_0401..0406` codes & `audit_types_proof_sheet`    : || [A.6] INTERMED  ||
// ||   :   with 4 inline unit tests verifying dedicated, Shell, JSON, JSONC & Generic status routing.                  : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-6D (`0x01`) `rust_audit.lib` bench downward over `core`,  : || [A.6] ENGINE    ||
// ||   :   `error` & `metadata..body` releasing leaf baton `0x01` cleanly into `audit::scan` & `audit/mod.rs`.         : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.lib | archetype=rust_auditor_qa | domain=toolchain | verify=true             : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ t4_tripwires=true | four_sections=true | live_assertions=true | proof_sheet=true             : || [A.6] CONTR_2   ||
// ||   : @audit_contract+ dar_table=true | non_destructive=true | zero_heap=false | no_leak=true | audience=tri        : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ validate=true | schema_tier=standard | subsections=5 | groups=5                              : || [A.6] CONTR_4   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [PROTO] SYNTYNE | AUDIT --> CLOSING | Audit Types Leaf Port               | [Z:+1] CLOSING || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | AUDIT --> CLOSING) | Z=0 INDEX ]-------------------------------+ || [C.0] INDEX     ||
// || | - [class] rust_closing.lib : Rung-6D (`0x01`) Block 4 taxonomy closing port (PLAY..WITNESS).                    | || [C.0] CLASS     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Leaf Flight & Ready: `audit_types_flight_card` & `is_audit_types_ready`.            | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [STD]     Rail/Diag/Tryte5   : Zero-heap `const fn` projectors over `AuditTypesFlightCard`.   | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [MIN/REQ] Joint Baton Pin    : Compile-time `AUDIT_TYPES_SEALED = 1` pin.                     | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Atomic Leaf Gate   : `can_commit_audit_types` & `commit_audit_types_baton` (`0x01`).| || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd Key : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.    | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Zero-Heap Flight Card & Readiness Probe | Z=0 EXEC ]-------------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Synthesizes 12B `AuditTypesFlightCard` from `audit_types_proof_sheet` once (`1x`) & reports ready.  | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Feeds `audit/mod.rs` zero-heap leaf telemetry for Rung-6D (`0x01`) without re-running checks.       | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `audit_types_proof_sheet(kind)` once and projects its T4 status into 12B POD.             | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Leaf Flight Card & Readiness Probe ([MIN/REQ]) ]---------------------------------------------- | || [C.1.1] PLAY_FN ||
// || | - - [ Group C.1.1.a: `audit_types_flight_card` & `is_audit_types_ready` ] - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes a 12-byte [`AuditTypesFlightCard`] from [`audit_types_proof_sheet`] once (`1x`).
 *
 * # Arguments
 * - `kind`: Optional [`MetadataFileKind`] passed once into [`audit_types_proof_sheet`].
 *
 * # Returns
 * A 12-byte `#[repr(C)]` [`AuditTypesFlightCard`] carrying diagnostic count (`6`), section
 * count (`4`), revision pin (`5`), and T4 double-rail coordinates.
 *
 * # Panics & Invariants
 * Never panics; evaluates [`audit_types_proof_sheet`] exactly once (`1x`).
 *
 * # Diagnostic & DAR Codes
 * - Dedicated format kind -> `macro_cpi = +1`, `micro_si = +1` (`[Tryte5 246/0xF6 Proceed]`).
 * - Standby `None` or `Generic` -> `micro_si = 0` (`[Tryte5 245/0xF5 Await]`).
 * - Broken ABI caliper or self-audit -> `macro_cpi = -2`, `micro_si = -2`
 *   (`[E-AUDT-0406 | Tryte5 243/0xF3 Halt]`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn audit_types_flight_card(kind: Option<MetadataFileKind>) -> AuditTypesFlightCard {                             // | || [C.1] FN_FC     ||
    let ps = audit_types_proof_sheet(kind);                                                                          // | || [C.1] FC_PS     ||
    AuditTypesFlightCard {                                                                                           // | || [C.1] FC_LIT    ||
        diag_count: u32::from(AUDIT_DIAG_CODE_COUNT),                                                                // | || [C.1] FC_L1     ||
        section_count: 4,                                                                                            // | || [C.1] FC_L2     ||
        macro_cpi: if ps.sec1_verify > 0 && ps.sec2_validate > 0 { 1 } else { -2 },                                  // | || [C.1] FC_L3     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_L4     ||
        rev_pin: AUDIT_TYPES_REV as u8,                                                                              // | || [C.1] FC_L5     ||
        reserved: 0,                                                                                                 // | || [C.1] FC_L6     ||
    }                                                                                                              // ==| || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `audit::types` passes its ABI caliper and taxonomy self-audit cleanly.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `true` if [`audit_types_self_audit`] returns `Ok(())`, else `false`.
 *
 * # Panics & Invariants
 * Never panics; pure zero-I/O readiness predicate consumed by `audit::audit_active_mask`.
 *
 * # Diagnostic & DAR Codes
 * Returns `false` when `[E-AUDT-0406 | Tryte5 243/0xF3 Halt]` trips during self-audit.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_audit_types_ready() -> bool { audit_types_self_audit().is_ok() }                                         // ==| || [C.1] FN_RDY    ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for Rung-6D `audit::types` leaf readiness telemetry.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `"READY"` when [`is_audit_types_ready`] holds, otherwise `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * Never panics; returns a static ASCII status string.
 *
 * # Diagnostic & DAR Codes
 * `"UNAVAILABLE"` signals `[E-AUDT-0406 | Tryte5 243/0xF3 Halt]` on leaf `0x01`.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn audit_types_status() -> &'static str {                                                                        // | || [C.1] FN_STS    ||
    if is_audit_types_ready() { "READY" } else { "UNAVAILABLE" }                                                   // ==| || [C.1] STS_RET   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Zero-Heap Rail, Diag Tag & Tryte5 Projectors | Z=0 PROJECT ]---------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `AuditTypesFlightCard` onto Double-Rail label, DAR tag & Tryte5 sentinel byte.             | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Supplies O(1) zero-heap fault routing from `audit::types` into `audit/mod.rs` and `framework/`.     | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const functions inspecting `macro_cpi`, `micro_si`, `diag_count` & `rev_pin`.                       | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live Projectors ([MIN/REQ]) ]----------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Zero-Heap Const Projectors ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Dedicated Block 4 kind + 6 DAR codes verified; baton 0x01 released )                | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Standby None or Generic fallback rests cleanly at Tryte5 245 )                      | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Profile contract anomaly isolated E-AUDT-0403 -> Closing <-- Audit )                | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken ABI pin or self-audit E-AUDT-0406 locks leaf closed )                        | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects [`AuditTypesFlightCard`] onto its CPI-SI Double-Rail closing label.
 *
 * # Arguments
 * - `card`: Reference to an [`AuditTypesFlightCard`] synthesized in `C.1`.
 *
 * # Returns
 * Static rail label: `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Never panics; pure zero-heap `const fn`.
 *
 * # Diagnostic & DAR Codes
 * - `"TRIP:HALT"` -> `[E-AUDT-0406 | Tryte5 243/0xF3 Halt]`.
 * - `"THROW:ROLLBACK"` -> `[E-AUDT-0403 | Tryte5 251/0xFB TrapParityCrc]`.
 * - `"CLEAR:AWAIT"` / `"CLEAR:PROCEED"` -> `[Tryte5 245/0xF5]` / `[Tryte5 246/0xF6]`.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_audit_types_rail(card: &AuditTypesFlightCard) -> &'static str {                                 // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { "TRIP:HALT" }                                                    // | || [C.2] PRL_H     ||
    else if card.micro_si == -1 { "THROW:ROLLBACK" }                                                                 // | || [C.2] PRL_R     ||
    else if card.micro_si == 0 { "CLEAR:AWAIT" }                                                                     // | || [C.2] PRL_A     ||
    else { "CLEAR:PROCEED" }                                                                                       // ==| || [C.2] PRL_P     ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects [`AuditTypesFlightCard`] onto its canonical static DAR diagnostic tag string.
 *
 * # Arguments
 * - `card`: Reference to an [`AuditTypesFlightCard`] to classify.
 *
 * # Returns
 * `"E-AUDT-0406"`, `"E-AUDT-0403"`, or `"CLEAR"`.
 *
 * # Panics & Invariants
 * Never panics; pure zero-heap `const fn` checking halt and `diag_count != 6` before rollback.
 *
 * # Diagnostic & DAR Codes
 * - `"E-AUDT-0406"` -> `[E-AUDT-0406 | Tryte5 243/0xF3 Halt]`.
 * - `"E-AUDT-0403"` -> `[E-AUDT-0403 | Tryte5 251/0xFB TrapParityCrc]`.
 * - `"CLEAR"` -> `[Tryte5 246/0xF6 Proceed]` / `[Tryte5 245/0xF5 Await]`.
 */                                                                                                                  // | || [C.2] DOC_TAG   ||
#[must_use]                                                                                                          // | || [C.2] MU_TAG    ||
pub const fn project_audit_types_diag_tag(card: &AuditTypesFlightCard) -> &'static str {                             // | || [C.2] FN_TAG    ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 || card.diag_count != 6 { "E-AUDT-0406" }                          // | || [C.2] TAG_1     ||
    else if card.micro_si == -1 { "E-AUDT-0403" }                                                                    // | || [C.2] TAG_2     ||
    else { "CLEAR" }                                                                                               // ==| || [C.2] TAG_OK    ||
}                                                                                                                    // | || [C.2] FN_TAGE   ||
/**
 * Projects [`AuditTypesFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to an [`AuditTypesFlightCard`] to map.
 *
 * # Returns
 * `243` (`0xF3 Halt`), `244` (`0xF4 Rollback`), `245` (`0xF5 Await`), or `246` (`0xF6 Proceed`).
 *
 * # Panics & Invariants
 * Never panics; pure zero-heap `const fn` mapping strictly onto `Tryte5Trunk` control bytes.
 *
 * # Diagnostic & DAR Codes
 * Aligns 1:1 with [`project_audit_types_rail`] across `[Tryte5 243/0xF3..246/0xF6]`.
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_audit_types_tryte5(card: &AuditTypesFlightCard) -> u8 {                                         // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { crate::error::Tryte5Trunk::Halt.as_u8() }                        // | || [C.2] PT5_H     ||
    else if card.micro_si == -1 { crate::error::Tryte5Trunk::Rollback.as_u8() }                                      // | || [C.2] PT5_R     ||
    else if card.micro_si == 0 { crate::error::Tryte5Trunk::Await.as_u8() }                                          // | || [C.2] PT5_A     ||
    else { crate::error::Tryte5Trunk::Proceed.as_u8() }                                                            // ==| || [C.2] PT5_P     ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Compile-Time Joint Baton Seal | Z=0 RECORD ]--------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `AUDIT_TYPES_SEALED = 1` proving Block 4 taxonomy closure at compile time.                | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Consumed in `const` assertions by `audit::scan`, `audit::verify` & `audit/mod.rs`.                  | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Scalar `pub const u32 = 1` anchored alongside `AUDIT_TYPES_MODULE_ID` from Block 2 `O.3`.           | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Compile-Time Leaf Seal Pin ([MIN/REQ]) ]----------------------------------------------------------- | || [C.3.1] REC_PIN ||
// || | - - [ Group C.3.1.a: `AUDIT_TYPES_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Earned compile-time joint baton certifying Rung-6D leaf 1 (`audit::types`) closure (`1`).
 *
 * # Value & Invariants
 * Constant scalar `1` verified at compile time by `audit::scan`, `audit::verify`, and `audit`.
 *
 * # Diagnostic & DAR Codes
 * Unsealing (`!= 1`) blocks `can_commit_audit_types` under `[E-AUDT-0406 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const AUDIT_TYPES_SEALED: u32 = 1;                                                                             // ==| || [C.3] SEALED    ||
/**
 * Block 5 closing alias pinning `AUDIT_TYPES_MODULE_ID` for `@closing_contract` `module_id=true`.
 *
 * # Value & Invariants
 * Identical to `AUDIT_TYPES_MODULE_ID` and Block 1 `@id` (non-empty 7-bit ASCII).
 *
 * # Diagnostic & DAR Codes
 * Verified by Block 5 `C.3` identity audits; missing ID triggers `[E-CLOS-0503]`.
 */                                                                                                                  // | || [C.3] DOC_CID   ||
pub const AUDIT_TYPES_CLOSING_ID: &str = AUDIT_TYPES_MODULE_ID;                                                    // ==| || [C.3] CLOSE_ID  ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Leaf Baton Commit Gate & @closing_contract | Z=0 COMMIT ]------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in `const fn` (`can_commit_audit_types` & `commit_audit_types_baton`).          | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases leaf baton `0x01` ONLY when `macro_cpi > 0`, `micro_si >= 0` & ABI pins match.             | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` checks over `AuditTypesFlightCard` returning `Result<u32, &'static str>`.           | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Baton Releaser ([STD]) ]--------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: `can_commit_audit_types` & `commit_audit_types_baton` ] - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release leaf baton `0x01`.
 *
 * # Arguments
 * - `card`: Reference to an [`AuditTypesFlightCard`] under commit evaluation.
 *
 * # Returns
 * `true` strictly when sealed, `diag_count == 6`, `section_count == 4`, `macro_cpi > 0`,
 * `micro_si >= 0`, `rev_pin == 5`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Never panics; pure zero-heap `const fn` enforcing fail-closed Commit Law.
 *
 * # Diagnostic & DAR Codes
 * A `false` predicate routes [`commit_audit_types_baton`] into `[E-AUDT-0403]` / `[E-AUDT-0406]`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_audit_types(card: &AuditTypesFlightCard) -> bool {                                           // | || [C.4] FN_CAN    ||
    AUDIT_TYPES_SEALED == 1                                                                                          // | || [C.4] CAN_SLD   ||
        && !AUDIT_TYPES_MODULE_ID.is_empty()                                                                         // | || [C.4] CAN_ID    ||
        && card.diag_count == 6                                                                                      // | || [C.4] CAN_DG    ||
        && card.section_count == 4                                                                                   // | || [C.4] CAN_SC    ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (AuditTypesStatus::Await as i8)                                                          // | || [C.4] CAN_MS    ||
        && card.rev_pin == (AUDIT_TYPES_REV as u8)                                                                   // | || [C.4] CAN_RV    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_audit_types`] before releasing leaf baton `0x01`.
 *
 * # Arguments
 * - `card`: Reference to an [`AuditTypesFlightCard`] seeking baton release.
 *
 * # Returns
 * `Ok(AUDIT_TYPES_BATON_BIT)` (`0x01`) when [`can_commit_audit_types`] holds.
 *
 * # Errors
 * Returns `Err("E-AUDT-0406")` or `Err("E-AUDT-0403")` whenever Commit Law refuses release.
 *
 * # Panics & Invariants
 * Never panics; pure zero-heap `const fn`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-AUDT-0406 | Tryte5 243/0xF3 Halt]`: halted card, bad count/rev, or unsealed leaf.
 * - `[E-AUDT-0403 | Tryte5 251/0xFB TrapParityCrc]`: rollback contract anomaly.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_audit_types_baton(card: &AuditTypesFlightCard) -> Result<u32, &'static str> {                    // | || [C.4] FN_CMT    ||
    if !can_commit_audit_types(card) { return Err(project_audit_types_diag_tag(card)); }                             // | || [C.4] CMT_CHK   ||
    Ok(AUDIT_TYPES_BATON_BIT)                                                                                      // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to Block 1 ruler.      | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.lib | archetype=operational | lifecycle=fn_exec | flight_card=true         | || [C.4] CONTRACT  ||
// || | @closing_contract+ readiness_probe=true | module_id=true | t4_state=+1:PROCEED | t4_positions=4                 | || [C.4] CONTRACT+ ||
// || | @closing_contract+ double_rail=true | triple_rail=true | proof_bound=true | commit_mode=pass_on                 | || [C.4] CONTR_3   ||
// || | @closing_contract+ witness_states=4 | third_key=true | zero_heap=true | no_leak=true | audience=tri             | || [C.4] CONTR_4   ||
// || | @closing_contract+ schema_tier=standard | subsections=4 | groups=4                                              | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes Block 4's audit schema cleanly so scan & verify speak one shared vocabulary.    : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `audit_types_flight_card`, `AUDIT_TYPES_SEALED = 1` & `0x01` commit    : || [C.5] INTERMED  ||
// ||   :   gate linking all 6 `DIAG_AUDT_0401..0406` codes directly into `audit::scan` & `audit::verify`.              : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Rung-6D (`0x01`) closing port bridging 12B/16B C-ABI PODs     : || [C.5] ENGINE    ||
// ||   :   into `audit/mod.rs` with O(1) `AUDIT_TYPES_SEALED == 1` & ALGO-02 V2 3rd key witness.                       : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Dedicated Block 4 kind + 6 DAR codes pass; leaf baton 0x01 released.       : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Standby None or Generic fallback rests cleanly at 0:AWAIT.                 : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Profile contract anomaly isolated E-AUDT-0403 -> Closing <-- Audit.        : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken ABI caliper or downward seal E-AUDT-0406 locks leaf closed.         : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Job 4:7 (open:WEB) [C53.61[-+-+0]]                                                       : || [C.5] 3RD_KEY   ||
// ||   :   "Remember, now, whoever perished, being innocent? Or where were the upright cut off?"                       : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
