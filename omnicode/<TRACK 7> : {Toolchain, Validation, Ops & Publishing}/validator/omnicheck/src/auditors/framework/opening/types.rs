// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Rung 6B Opening Types & DAR Codes       | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/framework/opening/types.rs                                      | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.framework.opening.types                             | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.framework                                                    | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 6B - Block 2 Opening Tier, Summary Structs & DIAG_OPEN_0201..0206 DAR Codes         | || [M.2] LAYER     ||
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
// || | @role          Define OpeningTier, OpeningSummary, O.0..O.6 Threshold Records & DIAG_OPEN_* Tryte5 DAR Codes    | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-6B Types Leaf)                               | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(1) type classification & POD construction across all 17 file kinds & 4 grains                  | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0:MINIMAL | IDEAL=+1:STANDARD | MAX=All Track Artifacts                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: opening/mod.rs | below: error, common, core, rules, metadata | out: scan.rs, verify.rs   | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Strict downward DAG: zero upward imports into `body`, `audit`, `closing`, `fmt`, or `cli`.    | || [M.6] INVAR 2   ||
// || |                3. Preserves exact `OpeningTier` & `OpeningSummary` APIs while exposing `DIAG_OPEN_0201..0206`.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Ezekiel 40:15                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "And from the face of the gate of the entrance unto the face of the porch of the inner gate were fifty      : || [Z:-1] KJV_TXT  ||
// ||   :    cubits."                                                                                                   : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Ezekiel 46:2                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "The prince shall enter by the way of the porch of the gate outside, and shall stand by the post of the     : || [Z:-1] WEB_TXT  ||
// ||   :    gate..."                                                                                                   : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C88.108[00---]] (Ezekiel 40:15) | [C89.30[-0-0-]] (Ezekiel 46:2) dual-witness coordinates     : || [Z:-1] ANCHOR   ||
// ||   : @principle     A measured entrance porch orders every axiom and threshold cleanly before work begins          : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:14c4d1998fae8b22b08c86de:8e7af1f0d0bd39dd903bf1f27ed8bc324e98d7aa914c647e      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Defines clear threshold types so every file's opening setup (imports, constants,     : || [M.8] HUMAN     ||
// ||   :     bounds) is checked consistently before the main logic runs.                                               : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Houses `OpeningTier`, `OpeningSummary`, `DIAG_OPEN_0201..0206` & 12B/16B PODs  : || [M.8] INTERMED  ||
// ||   :     cleanly apart from Block 2 scanning (`scan.rs`) and policy verification (`verify.rs`).                    : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Rung-6B (`0x01`) types leaf enforcing Static Hemisphere X intake      : || [M.8] ENGINE    ||
// ||   :     semantics across Option A, Open-Border, Pure JSON, and Generic files with zero external dependencies.     : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Block 2 ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.           : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Opening Types, Profile & DAR      | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Rustdoc | O.2 Imports | O.3 Pins | O.4 Profile & PODs | O.5 Model | O.6 Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Block 2 Taxonomy Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Rung-6B (`0x01`) Block 2 Opening profile, assessment & `DIAG_OPEN_0201..0206`.    | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc      : Closed `/*! ... */` docs mapping `DIAG_OPEN_0201..0206` & 4 grains.  | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Imports    : Strictly below (`error`, `core`, `metadata`); zero upward edges.     | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable Pins      : Rev 5, baton `0x01`, `OPENING_AUDITOR_ID` & `DIAG_OPEN_0201..0206`.  | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Profile & PODs      : `IntakeBehavioralProfile`, `OpeningAssessment`, 12B & 16B PODs.      | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module-Level Multi-Line Rustdoc Header | Z=0 THRESHOLD ]-----------------------------------------------+ || [O.1] DOC_STD   ||
// || | DOC: WHAT - Documents Rung-6B (`0x01`) Block 2 Opening behavioral profile, assessment & `DIAG_OPEN_0201..0206`. | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Block 2 data models cleanly isolated from multi-grain scanning (`scan`) & verification.       | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A multi-line `/*! ... */` window (`<= 96` interior cols, zero rail pollution).        | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_HDR ||
// || | - - [ Group O.1.1.a: Tri-Audience Opening Types Overview & DAR Diagnostic Map ] - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Rung-6B (`0x01`) Block 2 Opening behavioral profile, assessment structs & `DIAG_OPEN_*` codes.
 *
 * # Diagnostic & DAR Codes (Re-Exported from Rung 1 `crate::error`)
 * - `[E-OPEN-0201 | Tryte5 244/0xF4 Rollback]`: Missing Block 2 Opening banner or JSON key.
 * - `[E-OPEN-0202 | Tryte5 249/0xF9 TrapBounds]`: Block 2 vestibule or open-border width drift.
 * - `[E-OPEN-0203 | Tryte5 251/0xFB TrapParityCrc]`: `@intake_posture` honesty contradiction.
 * - `[E-OPEN-0204 | Tryte5 244/0xF4 Rollback]`: Unknown or conflicting Block 2 class/subclass.
 * - `[E-OPEN-0205 | Tryte5 249/0xF9 TrapBounds]`: Incomplete framed Block 2 Opening hull.
 * - `[E-OPEN-0206 | Tryte5 243/0xF3 Halt]`: Block 2 capsule self-audit or commit invariant halt.
 *
 * # For Everyday Builders & Non-Programmers
 * Holds the structured startup checklist for Block 2 so setup bounds, safety flags, and
 * plain-English reasoning are recorded consistently across every file format.
 *
 * # For Systems Programmers & Crate Architects
 * Rung-6B (`0x01`) pure data leaf strictly downward over Rung 1 (`error`), Rung 3 (`core`), and
 * Rung 6A (`metadata`) with fixed 12B FlightCard and 16B ProofSheet `#[repr(C)]` PODs.
 */                                                                                                                  // | || [O.1] DOC_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward-DAG Import Firewall | Z=0 FIREWALL ]----------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits std `BTreeMap` plus downward `core`, `error`, and `metadata` symbols only.                   | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves strict downward DAG (`Rungs 1..5 -> metadata -> opening::types -> scan -> verify`).       | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports plus re-export of canonical `DIAG_OPEN_0201..0206` from Rung 1 `error`.      | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library & Sealed Downward Imports ([MIN/REQ]) ]------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Core, Error & Metadata Downward Seams ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use std::collections::BTreeMap;                                                                                      // | || [O.2] USE_MAP   ||
use crate::auditors::framework::metadata::{METADATA_SEALED, MetadataFileKind};                                       // | || [O.2] USE_META  ||
use crate::core::{CORE_SEALED, GroupCoord, OpeningTier, SubsectionCoord};                                            // | || [O.2] USE_CORE  ||
pub use crate::error::{                                                                                              // | || [O.2] USE_ERR0  ||
    DIAG_OPEN_BANNER_MISSING, DIAG_OPEN_CLASS_CONFLICT, DIAG_OPEN_GEOMETRY_DRIFT,                                    // | || [O.2] USE_ERR1  ||
    DIAG_OPEN_INCOMPLETE_HULL, DIAG_OPEN_POSTURE_DRIFT, DIAG_OPEN_SELF_AUDIT_HALT,                                   // | || [O.2] USE_ERR2  ||
};                                                                                                                 // ==| || [O.2] USE_ERRE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Baton & Auditor Identity Pins | Z=0 PINS ]-----------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x01`, `OPENING_AUDITOR_ID`, module ID & diagnostic count (`6`).           | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors compile-time calipers in Block 4 `A.1` and O(1) baton rollup inside `opening/mod.rs`.       | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Public immutable scalars and string identifiers verified statically in Block 4 `A.1`.               | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Interface Revision, Baton Bit & Identity Constants ([MIN/REQ]) ]----------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Opening Types Identity, Rev 5, Baton `0x01` & Code Count ] - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/**
 * Canonical module identifier registered inside `ACTIVE_AUDITORS` for Block 2 Opening.
 *
 * # Value & Invariants
 * Fixed static string `"omnicode.track7.validator.omnicheck.auditors.opening"` mirrored by
 * `opening/mod.rs` and `framework/mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * Identity mismatch trips `[E-OPEN-0206 | Tryte5 243/0xF3 Halt]` (`DIAG_OPEN_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [O.3] DOC_AID   ||
pub const OPENING_AUDITOR_ID: &str = "omnicode.track7.validator.omnicheck.auditors.opening";                       // ==| || [PIN] AUD_ID    ||
/**
 * Canonical dot-separated leaf identifier matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Exact module path registered inside `OPENING_PUBLIC_SUBMODULES[0]`.
 *
 * # Diagnostic & DAR Codes
 * Registry collision triggers `[E-OPEN-0206 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_MOD   ||
pub const OPENING_TYPES_MODULE_ID: &str =                                                                            // | || [O.3] MOD_0     ||
    "omnicode.track7.validator.omnicheck.auditors.framework.opening.types";                                        // ==| || [PIN] MOD_ID    ||
/**
 * Interface revision pin for `opening::types` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed at `5` matching Block 1 `@interface_rev Rev 5`; locked by Block 4 `A.1` calipers.
 *
 * # Diagnostic & DAR Codes
 * Any drift trips `[E-OPEN-0206 | Tryte5 243/0xF3 Halt]` (`DIAG_OPEN_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const OPENING_TYPES_REV: u32 = 5;                                                                              // ==| || [PIN] REV=5     ||
/**
 * Intra-capsule leaf baton bit owned by `opening::types` (`0x01`).
 *
 * # Value & Invariants
 * Disjoint bit `0x01` OR-combined with `scan` (`0x02`) and `verify` (`0x04`) into `0x07`.
 *
 * # Diagnostic & DAR Codes
 * Commit refusal maps to `[E-OPEN-0206 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const OPENING_TYPES_BATON_BIT: u32 = 0x01;                                                                     // ==| || [PIN] BIT=0x01  ||
/**
 * Count of canonical `DIAG_OPEN_0201..0206` diagnostic presets registered in `crate::error`.
 *
 * # Value & Invariants
 * Fixed at `6`; pinned statically in Block 4 `A.1` and checked inside Block 5 Commit Law.
 *
 * # Diagnostic & DAR Codes
 * Covers `[E-OPEN-0201]` through `[E-OPEN-0206 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_CNT   ||
pub const OPENING_DIAG_CODE_COUNT: u8 = 6;                                                                         // ==| || [PIN] DIAGS=6   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Behavioral Profile, Assessment, Status & 12B/16B PODs | Z=0 ONTOLOGY ]---------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `IntakeBehavioralProfile`, `OpeningAssessment`, `OpeningTypesStatus`, 12B & 16B PODs.       | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Preserves 100% of existing Block 2 profile fields while adding Shell/JSON/JSONC telemetry & PODs.   | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Plain Rust data structs plus exact `#[repr(C)]` 12B FlightCard & 16B ProofSheet verified in `A.1`.  | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Intake Behavioral Profile, Assessment & Quad-State PODs ([MIN/REQ]) ]------------------------------ | || [O.4.1] STRUCTS ||
// || | - - [ Group O.4.1.a: `IntakeBehavioralProfile`, `OpeningAssessment` & Fixed C-ABI PODs ] - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Deterministic behavioral intake vector extracted from Block 2 wiring and declared
 * `@intake_posture` contracts across all 16 [`MetadataFileKind`] formats and 4 grains.
 *
 * # Fields
 * Captures declared posture key-values, observed W^X / dependency / language wiring signals,
 * `O.0..O.K` chamber inventories, vestibule geometry faults, and posture contradictions.
 *
 * # Invariants
 * Pure owned data snapshot produced by `opening::scan` and graded immutably by `opening::verify`.
 *
 * # Diagnostic & DAR Codes
 * - `vestibule_geometry_errors` emits `[E-OPEN-0202 | Tryte5 249/0xF9 TrapBounds]`
 * - `contradictions` emits `[E-OPEN-0203 | Tryte5 251/0xFB TrapParityCrc]`
 */                                                                                                                  // | || [O.4] DOC_IBP   ||
#[derive(Debug, Clone, Default, PartialEq, Eq)]                                                                      // | || [O.4] IBP_DRV   ||
pub struct IntakeBehavioralProfile {                                                                                 // | || [O.4] IBP_DEF   ||
    /**
     * Declared `@intake_posture` or JSON `"intake_posture"` key-value promises (lowercased).
     */                                                                                                              // | || [O.4] IBP_D01   ||
    pub declared_posture: BTreeMap<String, String>,                                                                  // | || [O.4] IBP_F01   ||
    /**
     * True when the buffer has no leading `#!` executable shebang.
     */                                                                                                              // | || [O.4] IBP_D02   ||
    pub observed_wx_passive: bool,                                                                                   // | || [O.4] IBP_F02   ||
    /**
     * True when Block 2 contains non-empty external dependencies.
     */                                                                                                              // | || [O.4] IBP_D03   ||
    pub observed_has_external_deps: bool,                                                                            // | || [O.4] IBP_F03   ||
    /**
     * Observed `python_allowed` setting when declared (`Some(true/false)`).
     */                                                                                                              // | || [O.4] IBP_D04   ||
    pub observed_python_allowed: Option<bool>,                                                                       // | || [O.4] IBP_F04   ||
    /**
     * Observed `allow_global_egress_default` setting when declared.
     */                                                                                                              // | || [O.4] IBP_D05   ||
    pub observed_egress_allowed: Option<bool>,                                                                       // | || [O.4] IBP_F05   ||
    /**
     * Observed `zero_brick_read_only_probes` setting when declared.
     */                                                                                                              // | || [O.4] IBP_D06   ||
    pub observed_read_only_probes: Option<bool>,                                                                     // | || [O.4] IBP_F06   ||
    /**
     * Observed `[opening.policy].wx_safe` setting when declared.
     */                                                                                                              // | || [O.4] IBP_D07   ||
    pub observed_policy_wx_safe: Option<bool>,                                                                       // | || [O.4] IBP_F07   ||
    /**
     * Observed `[opening.policy].zero_deps` setting when declared.
     */                                                                                                              // | || [O.4] IBP_D08   ||
    pub observed_policy_zero_deps: Option<bool>,                                                                     // | || [O.4] IBP_F08   ||
    /**
     * First custom `[opening]` or `[opening.*]` table encountered in TOML.
     */                                                                                                              // | || [O.4] IBP_D09   ||
    pub observed_cargo_forbidden_opening_table: Option<String>,                                                      // | || [O.4] IBP_F09   ||
    /**
     * First Cargo crate-manifest Opening table (`package`/`workspace`/`dependencies`).
     */                                                                                                              // | || [O.4] IBP_D10   ||
    pub observed_cargo_manifest_open_table: Option<String>,                                                          // | || [O.4] IBP_F10   ||
    /**
     * First Cargo workspace-config Opening table (`build`/`net`/`http`/`registries.*`).
     */                                                                                                              // | || [O.4] IBP_D11   ||
    pub observed_cargo_config_open_table: Option<String>,                                                            // | || [O.4] IBP_F11   ||
    /**
     * True when CMake/Clang strict warning walls (`-Werror` or `/WX`) appear.
     */                                                                                                              // | || [O.4] IBP_D12   ||
    pub observed_strict_warnings: bool,                                                                              // | || [O.4] IBP_F12   ||
    /**
     * Count of active non-comment preamble lines stranded before `BLOCK 2:`.
     */                                                                                                              // | || [O.4] IBP_D13   ||
    pub orphan_preamble_lines: usize,                                                                                // | || [O.4] IBP_F13   ||
    /**
     * True when `O.0` Opening Index & Axiom Map appears inside Block 2.
     */                                                                                                              // | || [O.4] IBP_D14   ||
    pub has_opening_index: bool,                                                                                     // | || [O.4] IBP_F14   ||
    /**
     * Detected `O.1..O.K` chamber markers inside Block 2.
     */                                                                                                              // | || [O.4] IBP_D15   ||
    pub chambers_found: Vec<String>,                                                                                 // | || [O.4] IBP_F15   ||
    /**
     * Ordered countable `O.1..O.K` chamber numbers extracted in Block 2.
     */                                                                                                              // | || [O.4] IBP_D16   ||
    pub chamber_numbers: Vec<usize>,                                                                                 // | || [O.4] IBP_F16   ||
    /**
     * Explicitly omitted non-core chambers (`omit=O.x` or `O.x: [OMITTED]`).
     */                                                                                                              // | || [O.4] IBP_D17   ||
    pub omitted_chambers: Vec<String>,                                                                               // | || [O.4] IBP_F17   ||
    /**
     * Detected `Z=+1`, `Z=0`, `Z=-1` markers inside Block 2.
     */                                                                                                              // | || [O.4] IBP_D18   ||
    pub z_markers_found: Vec<String>,                                                                                // | || [O.4] IBP_F18   ||
    /**
     * True when `BLOCK 2:` opens a Sovereign (`143`/`140`-col) or Open-Border Vestibule.
     */                                                                                                              // | || [O.4] IBP_D19   ||
    pub has_140_vestibule: bool,                                                                                     // | || [O.4] IBP_F19   ||
    /**
     * Detected column width of the Opening Vestibule (`143`, `140`, `100`, or `0`).
     */                                                                                                              // | || [O.4] IBP_D20   ||
    pub detected_vault_cols: usize,                                                                                  // | || [O.4] IBP_F20   ||
    /**
     * True when Vestibule flow gate markers (`V-SPACE`, `OPENING`, `BODY`, `-->`) appear.
     */                                                                                                              // | || [O.4] IBP_D21   ||
    pub has_flow_gate: bool,                                                                                         // | || [O.4] IBP_F21   ||
    /**
     * True when dual-audience Block 2 rationale (`Everyday` + `Systems`/`Architect`) appears.
     */                                                                                                              // | || [O.4] IBP_D22   ||
    pub has_dual_audience: bool,                                                                                     // | || [O.4] IBP_F22   ||
    /**
     * True when tri-audience (`Everyday` + `Intermediate` + `Senior/Systems/CPI-SI`) appears.
     */                                                                                                              // | || [O.4] IBP_D23   ||
    pub has_tri_audience: bool,                                                                                      // | || [O.4] IBP_F23   ||
    /**
     * True when Block 2 contains room-welded `DOC:` rows inside `Z=0` chambers.
     */                                                                                                              // | || [O.4] IBP_D24   ||
    pub has_room_connected_doc: bool,                                                                                // | || [O.4] IBP_F24   ||
    /**
     * True when Block 2 contains a legacy detached floating `Z=-1` `[ DOC: ... ]` sub-box.
     */                                                                                                              // | || [O.4] IBP_D25   ||
    pub has_detached_doc_subbox: bool,                                                                               // | || [O.4] IBP_F25   ||
    /**
     * Hard hull geometry errors on a declared Opening Vestibule or Open-Border span.
     */                                                                                                              // | || [O.4] IBP_D26   ||
    pub vestibule_geometry_errors: Vec<(usize, String)>,                                                             // | || [O.4] IBP_F26   ||
    /**
     * Direct contradictions between declared `@intake_posture` and live wiring.
     */                                                                                                              // | || [O.4] IBP_D27   ||
    pub contradictions: Vec<String>,                                                                                 // | || [O.4] IBP_F27   ||
    /**
     * True when active Block 2 C/C++ code exposes an `extern "C"` or `__cplusplus` guard.
     */                                                                                                              // | || [O.4] IBP_D28   ||
    pub observed_has_extern_c: bool,                                                                                 // | || [O.4] IBP_F28   ||
    /**
     * True when active Block 2 C/C++ code guards C declarations with `__ASSEMBLER__`.
     */                                                                                                              // | || [O.4] IBP_D29   ||
    pub observed_has_asm_guard: bool,                                                                                // | || [O.4] IBP_F29   ||
    /**
     * True when active Block 2 C/C++ code includes hosted headers (`<stdio.h>`, etc.).
     */                                                                                                              // | || [O.4] IBP_D30   ||
    pub observed_has_hosted_c_include: bool,                                                                         // | || [O.4] IBP_F30   ||
    /**
     * True when active Block 2 C/C++ code calls `malloc`, `calloc`, `realloc`, or `free`.
     */                                                                                                              // | || [O.4] IBP_D31   ||
    pub observed_has_heap_alloc: bool,                                                                               // | || [O.4] IBP_F31   ||
    /**
     * True when active Block 2 Rust code declares `#![no_std]` or `cfg_attr(..., no_std)`.
     */                                                                                                              // | || [O.4] IBP_D32   ||
    pub observed_rust_no_std_attr: bool,                                                                             // | || [O.4] IBP_F32   ||
    /**
     * True when active Block 2 Rust code imports `std::` / `alloc::` or `extern crate std`.
     */                                                                                                              // | || [O.4] IBP_D33   ||
    pub observed_rust_std_import: bool,                                                                              // | || [O.4] IBP_F33   ||
    /**
     * True when active Block 2 Rust code uses heap containers/macros (`Vec::`, `vec![`).
     */                                                                                                              // | || [O.4] IBP_D34   ||
    pub observed_rust_heap_alloc: bool,                                                                              // | || [O.4] IBP_F34   ||
    /**
     * True when active Block 2 Rust code uses `#[repr(C)]` or `#[repr(u8)]`.
     */                                                                                                              // | || [O.4] IBP_D35   ||
    pub observed_rust_repr_c: bool,                                                                                  // | || [O.4] IBP_F35   ||
    /**
     * True when active Block 2 Rust code contains standalone `unsafe` tokens.
     */                                                                                                              // | || [O.4] IBP_D36   ||
    pub observed_rust_unsafe: bool,                                                                                  // | || [O.4] IBP_F36   ||
    /**
     * True when active Block 2 Go code imports `"C"` (CGO).
     */                                                                                                              // | || [O.4] IBP_D37   ||
    pub observed_go_cgo: bool,                                                                                       // | || [O.4] IBP_F37   ||
    /**
     * True when `BLOCK 2:` banner or `"block_2_opening"` key exists in the buffer.
     */                                                                                                              // | || [O.4] IBP_D38   ||
    pub has_block2_banner: bool,                                                                                     // | || [O.4] IBP_F38   ||
    /**
     * True when legacy Rev 5 `Sub-Assembly 2.` section headers appear in Block 2.
     */                                                                                                              // | || [O.4] IBP_D39   ||
    pub has_legacy_subassembly: bool,                                                                                // | || [O.4] IBP_F39   ||
    /**
     * True when Block 2 explicitly declares skeleton / minimal mode.
     */                                                                                                              // | || [O.4] IBP_D40   ||
    pub has_skeleton_marker: bool,                                                                                   // | || [O.4] IBP_F40   ||
    /**
     * True when Block 2 uses modern `100`-col tagged open-border ceilings/floors.
     */                                                                                                              // | || [O.4] IBP_D41   ||
    pub is_open_border_doc: bool,                                                                                    // | || [O.4] IBP_F41   ||
    /**
     * Extracted 3-level `Subsection` coordinates (`O.y.z`) inside Block 2.
     */                                                                                                              // | || [O.4] IBP_D42   ||
    pub subsections_found: Vec<SubsectionCoord>,                                                                     // | || [O.4] IBP_F42   ||
    /**
     * Extracted 4-level `Group` coordinates (`O.y.z.<g>`) inside Block 2.
     */                                                                                                              // | || [O.4] IBP_D43   ||
    pub groups_found: Vec<GroupCoord>,                                                                               // | || [O.4] IBP_F43   ||
    /**
     * True when active Block 2 Makefile lines declare `.RECIPEPREFIX`.
     */                                                                                                              // | || [O.4] IBP_D44   ||
    pub observed_makefile_recipeprefix: bool,                                                                        // | || [O.4] IBP_F44   ||
    /**
     * True when active Block 2 Makefile lines declare `.ONESHELL:`.
     */                                                                                                              // | || [O.4] IBP_D45   ||
    pub observed_makefile_oneshell: bool,                                                                            // | || [O.4] IBP_F45   ||
    /**
     * True when any Block 2 Makefile line contains a literal TAB (`\t`).
     */                                                                                                              // | || [O.4] IBP_D46   ||
    pub observed_makefile_has_tab: bool,                                                                             // | || [O.4] IBP_F46   ||
    /**
     * True when Block 2 was extracted from a pure RFC-8259 `"block_2_opening"` JSON object.
     */                                                                                                              // | || [O.4] IBP_D47   ||
    pub is_structured_json: bool,                                                                                    // | || [O.4] IBP_F47   ||
    /**
     * True when Shell Block 2 enables strict execution (`set -euo pipefail` or `set -eu`).
     */                                                                                                              // | || [O.4] IBP_D48   ||
    pub observed_shell_strict_mode: bool,                                                                            // | || [O.4] IBP_F48   ||
    /**
     * True when Class B Shell runner routes compiled binaries strictly to external OS cache.
     */                                                                                                              // | || [O.4] IBP_D49   ||
    pub observed_shell_zero_repo_bins: bool,                                                                         // | || [O.4] IBP_F49   ||
    /**
     * True when Block 2 uses inside-root `100`-col `//` open-border JSONC beams.
     */                                                                                                              // | || [O.4] IBP_D50   ||
    pub observed_jsonc_open_border: bool,                                                                            // | || [O.4] IBP_F50   ||
}                                                                                                                    // | || [O.4] IBP_END   ||
/**
 * Complete quad-state Block 2 Opening assessment outcome for a single audited file.
 *
 * # Fields
 * Bundles the graded [`OpeningTier`], extracted [`IntakeBehavioralProfile`], and itemized
 * upgrade debt `gaps`.
 *
 * # Invariants
 * `tier == OpeningTier::Standard` implies zero hard errors and `gaps.is_empty()`.
 *
 * # Diagnostic & DAR Codes
 * `OpeningTier::Misaligned` accompanies emitted `[E-OPEN-0201..0205]` DAR tickets on
 * `CheckReport`.
 */                                                                                                                  // | || [O.4] DOC_OA    ||
#[derive(Debug, Clone)]                                                                                              // | || [O.4] OA_DRV    ||
pub struct OpeningAssessment {                                                                                       // | || [O.4] OA_DEF    ||
    /**
     * Final quad-state tier (`Standard`, `Minimal`, `AlignedOutdated`, `Misaligned`).
     */                                                                                                              // | || [O.4] OA_D1     ||
    pub tier: OpeningTier,                                                                                           // | || [O.4] OA_F1     ||
    /**
     * Extracted fractal intake chambers, preamble count, and posture profile.
     */                                                                                                              // | || [O.4] OA_D2     ||
    pub profile: IntakeBehavioralProfile,                                                                            // | || [O.4] OA_F2     ||
    /**
     * Itemized upgrade debt gaps when `tier != Standard`.
     */                                                                                                              // | || [O.4] OA_D3     ||
    pub gaps: Vec<String>,                                                                                           // | || [O.4] OA_F3     ||
}                                                                                                                    // | || [O.4] OA_END    ||
/**
 * Quad-state T4 outcome for `opening::types` taxonomy evaluation (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: dedicated Block 2 profile/kind maps deterministically.
 * - `Await (0)`: `Generic` fallback or standby `None` probe resting cleanly.
 * - `Rollback (-1)`: Opening posture or schema classification anomaly.
 * - `Halt (-2)`: Rung-3/6A interlock or self-audit trip.
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` (`1` byte) matching Track 0 T4 quad-state discriminants.
 *
 * # Invariants
 * Exhaustive 4-state lattice with zero undefined discriminants.
 *
 * # Diagnostic & DAR Codes
 * - `Rollback` -> `[E-OPEN-0204 | Tryte5 244/0xF4 Rollback]` (`DIAG_OPEN_CLASS_CONFLICT`)
 * - `Halt` -> `[E-OPEN-0206 | Tryte5 243/0xF3 Halt]` (`DIAG_OPEN_SELF_AUDIT_HALT`)
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum OpeningTypesStatus {                                                                                        // | || [O.4] ST_DEF    ||
    /**
     * Block 2 profile schema and DAR taxonomy verified cleanly (`+1:PROCEED`).
     */                                                                                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Generic fallback or standby probe resting cleanly (`0:AWAIT`).
     */                                                                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Opening taxonomy or class conflict caught (`-1:ROLLBACK`).
     */                                                                                                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Lower-rung interlock or self-audit failure stops closed (`NULL:HALT`).
     */                                                                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding `opening::types` Flight Card POD emitted in Block 5.
 *
 * # Fields
 * Captures `diag_count`, `chamber_target`, `macro_cpi`, `micro_si`, `rev_pin`, and zero pad.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]` exact `12` bytes, alignment `4`, zero hidden padding (pinned in Block 4 `A.1`).
 *
 * # Invariants
 * Synthesized once (`1x`) from [`OpeningTypesProofSheet`] and checked by Commit Law in `C.4`.
 *
 * # Diagnostic & DAR Codes
 * Halted or drifting cards refuse baton release under `[E-OPEN-0206 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct OpeningTypesFlightCard {                                                                                  // | || [O.4] FC_DEF    ||
    /**
     * Active `DIAG_OPEN_*` preset count (`6`).
     */                                                                                                              // | || [O.4] FC_D1     ||
    pub diag_count: u32,                                                                                             // | || [POD] DIAGS     ||
    /**
     * Canonical Block 2 chamber count (`O.0..O.6` = `7`).
     */                                                                                                              // | || [O.4] FC_D2     ||
    pub chamber_target: u32,                                                                                         // | || [POD] CHMBRS    ||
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
 * Fixed 16-byte `#[repr(C)]` zero-padding `opening::types` Proof Sheet POD synthesized in `A.5`.
 *
 * # Fields
 * Carries `earned_baton`, `criteria_mask`, `escalation_code`, 4 section verdicts, `validity`,
 * `soundness`, `t4_verdict`, and zero alignment tail `reserved`.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]` exact `16` bytes, alignment `4`, zero hidden padding (pinned in Block 4 `A.1`).
 *
 * # Invariants
 * Interlocks downward on `CORE_SEALED == 1` and `METADATA_SEALED == 1`, locking `earned_baton`
 * non-zero (`0x01` in high 16 bits) strictly when `validity > 0` and `t4_verdict >= 0`.
 *
 * # Diagnostic & DAR Codes
 * Sets `escalation_code = 206` (`[E-OPEN-0206 | Tryte5 243/0xF3 Halt]`) on halt or `204`
 * (`[E-OPEN-0204 | Tryte5 244/0xF4 Rollback]`) on rollback.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct OpeningTypesProofSheet {                                                                                  // | || [O.4] PS_DEF    ||
    /**
     * Earned baton word (`OPENING_TYPES_BATON_BIT == 0x01` in high 16 bits, else `0`).
     */                                                                                                              // | || [O.4] PS_D1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold).
     */                                                                                                              // | || [O.4] PS_D2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * DAR escalation subcode (`0` none, `204` rollback, `206` halt).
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
// ||   : For Everyday Builders: Gives every file's Opening room one clear checklist before main logic begins.          : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Separates `IntakeBehavioralProfile`, `OpeningAssessment`, `DIAG_OPEN_0201..0206` : || [O.5] INTERMED  ||
// ||   :   and 12B/16B PODs cleanly from Block 2 scanning (`scan.rs`) and policy verification (`verify.rs`).           : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-6B (`0x01`) pure data leaf downward over `core` and `metadata`     : || [O.5] ENGINE    ||
// ||   :   with zero upward dependencies and exact 12B/16B `#[repr(C)]` C-ABI proof telemetry.                         : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Profile Queries & Types Evaluator         | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Profile Queries | [B.2] Assessment Queries | [B.3] Eval | [B.4] WHY/Contract  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Opening Types Map (class=rust_body.lib | B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 ]----+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Profile Queries    : `has_hard_scan_faults`, `has_complete_posture` & `declared_class`.      | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Assessment Queries : `is_passing_tier` & `is_standard` predicates on `OpeningAssessment`.    | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Types Evaluator    : `eval_opening_types_status` mapping file kinds onto T4 states.          | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Aud WHY & Gate : Strict zero-`#[test]` Body boundary + `@body_contract`.                 | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] IntakeBehavioralProfile Inspection Queries | Z=0 QUERIES ]------------------------------------+ || [B.1] PROFILE   ||
// || | DOC: WHAT - Exposes pure read-only predicates over `IntakeBehavioralProfile` for scanner, verifier & tests.     | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates duplicated fault/posture checks across `opening::scan`, `opening::verify` & `framework`. | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Non-mutating `&self` methods (`zero_unsafe`, zero I/O) with full multi-line docstrings.             | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Fault, Posture & Class Queries on `IntakeBehavioralProfile` ([MIN/REQ]) ]-------------------------- | || [B.1.1] QUERIES ||
// || | - - [ Group B.1.1.a: `has_hard_scan_faults`, `has_complete_posture` & `declared_class` ] - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
impl IntakeBehavioralProfile {                                                                                       // | || [B.1] IMP_IBP   ||
    /**
     * Returns `true` when extraction recorded any hard Block 2 geometry error or
     * `@intake_posture` honesty contradiction.
     *
     * # Arguments
     * - `&self`: Extracted [`IntakeBehavioralProfile`] to inspect.
     *
     * # Returns
     * `true` when `vestibule_geometry_errors` or `contradictions` is non-empty, else `false`.
     *
     * # Panics & Invariants
     * Pure read-only predicate with zero allocation; never panics.
     *
     * # Diagnostic & DAR Codes
     * - `vestibule_geometry_errors` maps to `[E-OPEN-0202 | Tryte5 249/0xF9 TrapBounds]`
     * - `contradictions` maps to `[E-OPEN-0203 | Tryte5 251/0xFB TrapParityCrc]`
     */                                                                                                              // | || [B.1] DOC_HF    ||
    #[must_use]                                                                                                      // | || [B.1] MU_HF     ||
    pub fn has_hard_scan_faults(&self) -> bool {                                                                     // | || [B.1] FN_HF     ||
        !self.vestibule_geometry_errors.is_empty() || !self.contradictions.is_empty()                              // ==| || [B.1] HF_RET    ||
    }                                                                                                                // | || [B.1] FN_HFE    ||
    /**
     * Returns `true` when Block 2 declared a non-empty `@intake_posture` or JSON
     * `"intake_posture"` map with zero honesty contradictions.
     *
     * # Arguments
     * - `&self`: Extracted [`IntakeBehavioralProfile`] to inspect.
     *
     * # Returns
     * `true` if `declared_posture` is non-empty and `contradictions` is empty.
     *
     * # Panics & Invariants
     * Pure read-only predicate; never panics or mutates state.
     *
     * # Diagnostic & DAR Codes
     * Contradictions drop this check to `false` and trigger
     * `[E-OPEN-0203 | Tryte5 251/0xFB TrapParityCrc]` (`DIAG_OPEN_POSTURE_DRIFT`).
     */                                                                                                              // | || [B.1] DOC_CP    ||
    #[must_use]                                                                                                      // | || [B.1] MU_CP     ||
    pub fn has_complete_posture(&self) -> bool {                                                                     // | || [B.1] FN_CP     ||
        !self.declared_posture.is_empty() && self.contradictions.is_empty()                                        // ==| || [B.1] CP_RET    ||
    }                                                                                                                // | || [B.1] FN_CPE    ||
    /**
     * Returns the lowercased `class` token declared inside `@intake_posture` or JSON
     * `"intake_posture"`, if present.
     *
     * # Arguments
     * - `&self`: Extracted [`IntakeBehavioralProfile`] to inspect.
     *
     * # Returns
     * `Some(&str)` containing the declared class/subclass (e.g., `"rust_opening.lib"`), or
     * `None` when omitted.
     *
     * # Panics & Invariants
     * Pure map lookup with zero allocation; never panics.
     *
     * # Diagnostic & DAR Codes
     * Invalid or mismatched class tokens emit `[E-OPEN-0204 | Tryte5 244/0xF4 Rollback]`
     * (`DIAG_OPEN_CLASS_CONFLICT`) inside `opening::verify`.
     */                                                                                                              // | || [B.1] DOC_DC    ||
    #[must_use]                                                                                                      // | || [B.1] MU_DC     ||
    pub fn declared_class(&self) -> Option<&str> {                                                                   // | || [B.1] FN_DC     ||
        self.declared_posture.get("class").map(String::as_str)                                                     // ==| || [B.1] DC_RET    ||
    }                                                                                                                // | || [B.1] FN_DCE    ||
}                                                                                                                    // | || [B.1] IMP_IBPE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> OpeningAssessment Tier Predicates | Z=0 ASSESSMENT ]----------------------------------------+ || [B.2] ASSESS    ||
// || | DOC: WHAT - Classifies `OpeningAssessment` pass/standard status for downstream callers and `framework/mod.rs`.  | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps quad-state tier checks uniform across Block 2 verification and unified 5-Block evaluation.    | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` / `&self` predicates matching `OpeningTier` variants cleanly.                       | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Tier Passing & Standard Predicates ([MIN/REQ]) ]--------------------------------------------------- | || [B.2.1] TIERS   ||
// || | - - [ Group B.2.1.a: `is_passing_tier` & `is_standard` ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
impl OpeningAssessment {                                                                                             // | || [B.2] IMP_OA    ||
    /**
     * Returns `true` when this Block 2 assessment cleared with zero hard errors.
     *
     * # Arguments
     * - `&self`: Completed Block 2 [`OpeningAssessment`] to inspect.
     *
     * # Returns
     * `true` for `Standard`, `Minimal`, or `AlignedOutdated`; `false` for `Misaligned`.
     *
     * # Panics & Invariants
     * Pure `const fn` matching `self.tier`; never panics.
     *
     * # Diagnostic & DAR Codes
     * Returns `false` strictly when `[E-OPEN-0201..0205]` forced `OpeningTier::Misaligned`.
     */                                                                                                              // | || [B.2] DOC_PT    ||
    #[must_use]                                                                                                      // | || [B.2] MU_PT     ||
    pub const fn is_passing_tier(&self) -> bool {                                                                    // | || [B.2] FN_PT     ||
        !matches!(self.tier, OpeningTier::Misaligned)                                                              // ==| || [B.2] PT_RET    ||
    }                                                                                                                // | || [B.2] FN_PTE    ||
    /**
     * Returns `true` strictly when this file achieved full `+1:STANDARD` Block 2 compliance
     * with zero upgrade debt gaps.
     *
     * # Arguments
     * - `&self`: Completed Block 2 [`OpeningAssessment`] to inspect.
     *
     * # Returns
     * `true` if and only if `self.tier == OpeningTier::Standard` and `self.gaps.is_empty()`.
     *
     * # Panics & Invariants
     * Pure read-only predicate with zero allocation; never panics.
     *
     * # Diagnostic & DAR Codes
     * Non-empty gaps keep the file at `0:AWAIT` (`Minimal` or `AlignedOutdated`) with `0` errors.
     */                                                                                                              // | || [B.2] DOC_ST    ||
    #[must_use]                                                                                                      // | || [B.2] MU_ST     ||
    pub fn is_standard(&self) -> bool {                                                                              // | || [B.2] FN_ST     ||
        self.tier == OpeningTier::Standard && self.gaps.is_empty()                                                 // ==| || [B.2] ST_RET    ||
    }                                                                                                                // | || [B.2] FN_STE    ||
}                                                                                                                    // | || [B.2] IMP_OAE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Types Evaluator | Z=0 PROTOCOL SURFACE ]--------------------------------------+ || [B.3] EVAL      ||
// || | DOC: WHAT - Evaluates an optional [`MetadataFileKind`] into [`OpeningTypesStatus`] cleanly.                     | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 4 proof sheets and Block 5 projectors deterministic T4 semantics over Block 2 types.    | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - `None` or `Generic` -> `Await`, dedicated formats -> `Proceed` (`const fn`).                        | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Stack-Only Opening Types Evaluator ([STD]) ]------------------------------------------------------- | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_opening_types_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Evaluates an optional [`MetadataFileKind`] into its quad-state [`OpeningTypesStatus`].
 *
 * # Arguments
 * - `kind`: Optional classified file kind (`None` for standby probe, `Some(k)` for live).
 *
 * # Returns
 * [`OpeningTypesStatus::Proceed`] for all 15 dedicated formats, or
 * [`OpeningTypesStatus::Await`] for `None` and [`MetadataFileKind::Generic`].
 *
 * # Panics & Invariants
 * Pure `const fn` with zero allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Dedicated format kinds (`Adoc..Jsonc`) -> `+1:PROCEED` (`Tryte5 246/0xF6 Proceed`)
 * - `None` or [`MetadataFileKind::Generic`] -> `0:AWAIT` (`Tryte5 245/0xF5 Await`)
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_opening_types_status(kind: Option<MetadataFileKind>) -> OpeningTypesStatus {                       // | || [B.3] FN_EV     ||
    match kind {                                                                                                     // | || [B.3] EV_MT     ||
        None | Some(MetadataFileKind::Generic) => OpeningTypesStatus::Await,                                         // | || [B.3] EV_AW     ||
        Some(_) => OpeningTypesStatus::Proceed,                                                                    // ==| || [B.3] EV_PR     ||
    }                                                                                                                // | || [B.3] EV_MTE    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Exposes simple pass/standard checks over every file's Block 2 startup checklist.       : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Centralizes `IntakeBehavioralProfile` and `OpeningAssessment` query methods      : || [B.4] INTERMED  ||
// ||   :   so `opening::scan`, `opening::verify`, and `framework/mod.rs` never duplicate fault or posture checks.      : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-6B (`0x01`) `rust_body.lib` leaf (`no_leak=true`)         : || [B.4] ENGINE    ||
// ||   :   strictly downward over `core`, `error`, and `metadata` with zero test leakage or upward imports.            : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true | zero_unsafe=true : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Opening Types 4x4 Bench | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Opening Types DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]-------------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.lib : Rung-6B (`0x01`) Block 2 profile, `DIAG_OPEN_0201..0206` & 12B/16B POD 4x4 bench.    | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 compile-time calipers pinning Rung 3/6A, Rev 5, `0x01`, `6` & POD sizes.   | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `opening_types_self_audit` confirming profile/assessment predicates.         | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `opening_types_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP`.         | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section inline `#[cfg(test)]` suite verifying profile & baton commit.      | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `opening_types_proof_sheet` (16B POD, 1x eval, baton `0x01`).     | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`AUDIT --> CLOSING`).                  | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (Generic/None) | -1:ROLLBACK (E-OPEN-0204) | NULL:HALT (E-OPEN-0206).        | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (6 Compile-Time Calipers) | Z=0 CALIBERS ]----------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks `CORE_SEALED`, `METADATA_SEALED`, Rev 5, baton `0x01`, `6` DAR codes & 12B/16B POD layouts.   | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero-cost compile-time calipers prevent Opening profile or ABI drift before runtime.                | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Six `const _: () = assert!(...)` assertions paired with `const fn opening_types_static_proof()`.    | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Interlock, Baton, Code & POD Assertions ([MIN/REQ]) ]--------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Zero-Cost Compile-Time Rung-6B Types Calipers ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(CORE_SEALED == 1 && METADATA_SEALED == 1);                                                   // ==| || [A.1] LOW_PIN   ||
const _: () = assert!(OPENING_TYPES_REV == 5 && OPENING_TYPES_BATON_BIT == 0x01);                                  // ==| || [A.1] REV_PIN   ||
const _: () = assert!(OPENING_DIAG_CODE_COUNT == 6);                                                               // ==| || [A.1] CNT_PIN   ||
const _: () = assert!(core::mem::size_of::<OpeningTypesFlightCard>() == 12);                                       // ==| || [A.1] FC_PIN    ||
const _: () = assert!(core::mem::size_of::<OpeningTypesProofSheet>() == 16);                                       // ==| || [A.1] PS_PIN    ||
const _: () = assert!(                                                                                               // | || [A.1] DG_PIN0   ||
    DIAG_OPEN_BANNER_MISSING.subcode == 201 && DIAG_OPEN_SELF_AUDIT_HALT.subcode == 206                              // | || [A.1] DG_PIN1   ||
);                                                                                                                 // ==| || [A.1] DG_PIN    ||
/**
 * Returns `true` when all static Rung-6B `opening::types` invariants hold at compile time.
 *
 * # Arguments
 * None (evaluates `CORE_SEALED`, `METADATA_SEALED`, `Rev 5`, baton `0x01`, `6` DAR presets,
 * and 12B/16B `size_of` calipers).
 *
 * # Returns
 * `true` when all static Rung-6B opening-types interlocks and POD sizes match.
 *
 * # Panics & Invariants
 * Pure `const fn` with zero allocation or disk I/O; never panics.
 *
 * # Diagnostic & DAR Codes
 * Any failure maps to `[E-OPEN-0206 | Tryte5 243/0xF3 Halt]` inside
 * [`opening_types_self_audit`] and [`opening_types_proof_sheet`].
 */                                                                                                                  // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn opening_types_static_proof() -> bool {                                                                  // | || [A.1] FN_SP     ||
    CORE_SEALED == 1 && METADATA_SEALED == 1                                                                         // | || [A.1] SP_1      ||
        && OPENING_TYPES_REV == 5 && OPENING_TYPES_BATON_BIT == 0x01                                                 // | || [A.1] SP_1B     ||
        && OPENING_DIAG_CODE_COUNT == 6                                                                              // | || [A.1] SP_2      ||
        && core::mem::size_of::<OpeningTypesFlightCard>() == 12                                                      // | || [A.1] SP_3      ||
        && core::mem::size_of::<OpeningTypesProofSheet>() == 16                                                    // ==| || [A.1] SP_RET    ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Profile Self-Audit) | Z=0 AUDIT ]-------------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Verifies `IntakeBehavioralProfile`, `OpeningAssessment` & `DIAG_OPEN_0201..0206` presets.           | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Block 2 types stay coherent before `opening::scan` and `opening::verify` execute.          | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure in-memory predicate checks returning `Err("[E-OPEN-0206] ...")` on any drift.                  | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive Opening Types Self-Audit ([MIN/REQ]) ]--------------------------------------------- | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: `opening_types_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Executes a non-destructive self-audit verifying Block 2 profile methods and DAR presets.
 *
 * # Arguments
 * None (runs pure in-memory checks on [`IntakeBehavioralProfile`] and [`OpeningAssessment`]).
 *
 * # Returns
 * `Ok(())` when all profile, assessment, and file-kind status predicates hold cleanly.
 *
 * # Errors
 * Returns `Err("[E-OPEN-0206] ...")` if any Block 2 profile or status predicate drifts.
 *
 * # Panics & Invariants
 * Read-only in-memory validation with zero filesystem access; never panics.
 *
 * # Diagnostic & DAR Codes
 * Self-audit failures escalate to `[E-OPEN-0206 | Tryte5 243/0xF3 Halt]`
 * (`DIAG_OPEN_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn opening_types_self_audit() -> Result<(), &'static str> {                                                      // | || [A.2] FN_SA     ||
    let mut prof = IntakeBehavioralProfile::default();                                                               // | || [A.2] SA_PF     ||
    prof.declared_posture.insert("class".into(), "shell_opening.runner".into());                                     // | || [A.2] SA_CL     ||
    let ok_a = OpeningAssessment {                                                                                   // | || [A.2] SA_OK1    ||
        tier: OpeningTier::Standard, profile: prof.clone(), gaps: Vec::new(),                                        // | || [A.2] SA_OK1B   ||
    };                                                                                                               // | || [A.2] SA_OK1C   ||
    if !opening_types_static_proof() || prof.has_hard_scan_faults() || !prof.has_complete_posture()                  // | || [A.2] SA_C1     ||
        || prof.declared_class() != Some("shell_opening.runner")                                                     // | || [A.2] SA_C2     ||
        || !ok_a.is_standard() || !ok_a.is_passing_tier()                                                            // | || [A.2] SA_C2B    ||
        || eval_opening_types_status(Some(MetadataFileKind::Shell)) != OpeningTypesStatus::Proceed                   // | || [A.2] SA_C3     ||
        || eval_opening_types_status(Some(MetadataFileKind::Generic)) != OpeningTypesStatus::Await                   // | || [A.2] SA_C4     ||
    {                                                                                                                // | || [A.2] SA_CB     ||
        return Err(concat!(                                                                                          // | || [A.2] SA_ERR    ||
            "[E-OPEN-0206] opening::types self-audit failed: ",                                                      // | || [A.2] SA_ERRB   ||
            "profile or status predicate drifted"                                                                    // | || [A.2] SA_ERRC   ||
        ));                                                                                                          // | || [A.2] SA_ERRD   ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Signal Triad Gate & DAR Map | AUDIT --> CLOSING ]-----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `opening_types_triad_gate` over `Option<MetadataFileKind>` & publishes `DAR_MAP`.              | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) when self-audit breaks before Block 5 commits Opening type telemetry.         | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `opening_types_self_audit` + `eval_opening_types_status` cleanly.                          | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `opening_types_triad_gate` & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
/**
 * Runs the live Signal Triad gate over `Option<MetadataFileKind>` cleanly.
 *
 * # Arguments
 * - `kind`: Optional classified file kind to evaluate after self-audit clearance.
 *
 * # Returns
 * [`OpeningTypesStatus::Halt`] on self-audit failure, else [`eval_opening_types_status`].
 *
 * # Panics & Invariants
 * Fails closed before evaluating `kind` if [`opening_types_self_audit`] fails; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Self-audit failure -> `[E-OPEN-0206 | Tryte5 243/0xF3 Halt]`
 * - Dedicated format kind -> `+1:PROCEED` (`Tryte5 246/0xF6 Proceed`)
 * - `None` or `Generic` -> `0:AWAIT` (`Tryte5 245/0xF5 Await`)
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn opening_types_triad_gate(kind: Option<MetadataFileKind>) -> OpeningTypesStatus {                              // | || [A.3] FN_TG     ||
    if opening_types_self_audit().is_err() { return OpeningTypesStatus::Halt; }                                      // | || [A.3] TG_HL     ||
    eval_opening_types_status(kind)                                                                                // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Opening Types Signal Semantics                      | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_pins@R20 | A.2=types_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5                 | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Ontological Unit Suite | Z=0 UNIT_TESTS ]----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline `#[cfg(test)]` tests verifying Block 2 profile methods, DAR codes & commit gate.      | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Locks Rung-6B (`0x01`) behavior independently of scanner and verifier logic.                        | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test symbols leak outside Block 4.                     | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline Opening Types Unit Tests ([STD]) ]--------------------------------------------- | || [A.4.1] UNIT    ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW_IT  ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUP   ||
    /**
     * Section 1 (`Always Pass`) inline test verifying clean profile class and posture queries.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `declared_class`, `has_complete_posture`, and `has_hard_scan_faults` hold.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` if baseline profile query behavior drifts.
     *
     * # Diagnostic & DAR Codes
     * Confirms clean JSON Opening profile produces zero
     * `[E-OPEN-0203 | Tryte5 251/0xFB TrapParityCrc]`.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_opening_types_sec1_always_pass_profile_and_assessment() {                                                // | || [A.4] T1_FN     ||
        let mut p = IntakeBehavioralProfile::default();                                                              // | || [A.4] T1_P      ||
        p.declared_posture.insert("class".into(), "json_opening.contract".into());                                   // | || [A.4] T1_CL     ||
        assert_eq!(p.declared_class(), Some("json_opening.contract"));                                               // | || [A.4] T1_A1     ||
        assert!(p.has_complete_posture() && !p.has_hard_scan_faults());                                              // | || [A.4] T1_A2     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test confirming contradictions mark profile misaligned.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when populated `contradictions` trips `has_hard_scan_faults` and clears pass flags.
     *
     * # Panics & Invariants
     * Panics via `assert!` if misaligned assessments ever report passing or standard.
     *
     * # Diagnostic & DAR Codes
     * Protects `[E-OPEN-0203 | Tryte5 251/0xFB TrapParityCrc]` contradiction surfacing.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_opening_types_sec2_never_fail_detects_faults_and_misaligned() {                                          // | || [A.4] T2_FN     ||
        let mut p = IntakeBehavioralProfile::default();                                                              // | || [A.4] T2_P      ||
        p.contradictions.push("drift".into());                                                                       // | || [A.4] T2_CT     ||
        let a = OpeningAssessment { tier: OpeningTier::Misaligned, profile: p, gaps: Vec::new() };                   // | || [A.4] T2_A      ||
        assert!(a.profile.has_hard_scan_faults() && !a.is_passing_tier() && !a.is_standard());                       // | || [A.4] T2_CK     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test pinning `DIAG_OPEN` subcodes `203`/`204` and triad.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when subcodes `203` and `204` and `Jsonc` triad evaluation return `Proceed`.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if `DIAG_OPEN_*` subcodes or triad gating drift.
     *
     * # Diagnostic & DAR Codes
     * Locks `[E-OPEN-0203 | Tryte5 251/0xFB TrapParityCrc]` and
     * `[E-OPEN-0204 | Tryte5 244/0xF4 Rollback]`.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_opening_types_sec3_invariants_diag_codes_and_triad() {                                                   // | || [A.4] T3_FN     ||
        assert_eq!(DIAG_OPEN_POSTURE_DRIFT.subcode, 203);                                                            // | || [A.4] T3_1      ||
        assert_eq!(DIAG_OPEN_CLASS_CONFLICT.subcode, 204);                                                           // | || [A.4] T3_2      ||
        assert_eq!(                                                                                                  // | || [A.4] T3_3A     ||
            opening_types_triad_gate(Some(MetadataFileKind::Jsonc)),                                                 // | || [A.4] T3_3      ||
            OpeningTypesStatus::Proceed                                                                              // | || [A.4] T3_3B     ||
        );                                                                                                           // | || [A.4] T3_3C     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying Proof Sheet synthesis and `0x01` commit.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `opening_types_proof_sheet` sets `0x000F`, readiness holds, and commit clears.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` if Proof Sheet baton or Commit Law fails.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x01` release without `[E-OPEN-0206 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_opening_types_sec4_emergence_proof_sheet_and_commit() {                                                  // | || [A.4] T4_FN     ||
        let ps = opening_types_proof_sheet(Some(MetadataFileKind::Shell));                                           // | || [A.4] T4_PS     ||
        let card = opening_types_flight_card(Some(MetadataFileKind::Shell));                                         // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_opening_types_ready());                                                                           // | || [A.4] T4_RD     ||
        assert_eq!(commit_opening_types_baton(&card), Ok(OPENING_TYPES_BATON_BIT));                                  // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `OpeningTypesProofSheet` evaluating Sec 1..Sec 4 once (`1x`) & releasing `0x01`.    | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `opening/mod.rs` verify `types.rs` in O(1) without cascading re-evaluations.                   | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `opening_types_flight_card` and `is_opening_types_ready`.                    | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `opening_types_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `opening::types` criteria once (`1x`) and synthesizes a 16B
 * [`OpeningTypesProofSheet`].
 *
 * # Arguments
 * - `kind`: Optional [`MetadataFileKind`] evaluated for Section 3 live triad status.
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`OpeningTypesProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x01` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 206` (`[E-OPEN-0206 | Tryte5 243/0xF3 Halt]`) on halt or
 *   `204` (`[E-OPEN-0204 | Tryte5 244/0xF4 Rollback]`) on rollback.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn opening_types_proof_sheet(kind: Option<MetadataFileKind>) -> OpeningTypesProofSheet {                         // | || [A.5] FN_PS     ||
    let s1: i8 = if opening_types_static_proof() { 1 } else { -2 };                                                  // | || [A.5] PS_S1     ||
    let s2: i8 = if opening_types_self_audit().is_ok() { 1 } else { -2 };                                            // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 { eval_opening_types_status(kind) as i8 } else { -2 };                                   // | || [A.5] PS_S3     ||
    let s4: i8 = if s1 == 1 && s2 == 1 && OPENING_TYPES_SEALED == 1 { s3 } else { -2 };                              // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let validity: i8 = if s1 == 1 && s2 == 1 { 1 } else { -2 };                                                      // | || [A.5] PS_VAL    ||
    let soundness: i8 = if t4 >= 1 { 1 } else if t4 == 0 { 0 } else { -1 };                                          // | || [A.5] PS_SND    ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if s1 >= 0 { mask |= 0x0001; }                                                                                   // | || [A.5] PS_M1     ||
    if s2 >= 0 { mask |= 0x0002; }                                                                                   // | || [A.5] PS_M2     ||
    if s3 >= 0 { mask |= 0x0004; }                                                                                   // | || [A.5] PS_M3     ||
    if s4 >= 0 { mask |= 0x0008; }                                                                                   // | || [A.5] PS_M4     ||
    let esc: u16 = if t4 == -2 { 206 } else if t4 == -1 { 204 } else { 0 };                                          // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_E0     ||
        (OPENING_TYPES_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                          // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_E2     ||
    OpeningTypesProofSheet {                                                                                         // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RETE   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Proves Block 2 startup types and safety statuses hold before scanning begins.          : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks 6 compile-time calipers, self-audit, 4 unit tests & 16B Proof Sheet.       : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-6B (`0x01`) `rust_audit.lib` bench releasing `0x01` baton strictly : || [A.6] ENGINE    ||
// ||   :   when all Block 2 profile invariants & 6 `DIAG_OPEN_*` presets hold (`no_leak=true`).                        : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    Readiness & Card : `opening_types_flight_card` & `is_opening_types_ready`.                    | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] Double-Rail/T5   : `project_opening_types_rail` & `project_opening_types_tryte5`.             | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  Earned Baton     : `OPENING_TYPES_SEALED = 1` & Proof Card reconciliation (`0x01`).           | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  Commit Gate      : `can_commit_opening_types` & `commit_opening_types_baton`.                 | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] 4 States & 3rd   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live Readiness & 12B Flight Card Synthesizer | Z=0 PLAY ]--------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12B `OpeningTypesFlightCard` via 1x `opening_types_proof_sheet` & exposes readiness.    | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero double-eval: Flight Card reads `ProofSheet` once (`1x`) and maps verdict onto both rails.      | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only constructors returning exact 12B POD and boolean readiness predicate.                    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `opening_types_flight_card` & `is_opening_types_ready` ([MIN/REQ]) ]------------------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: 1x Flight Card & Readiness Predicate ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes the 12-byte [`OpeningTypesFlightCard`] by evaluating
 * [`opening_types_proof_sheet`] once (`1x`).
 *
 * # Arguments
 * - `kind`: Optional [`MetadataFileKind`] passed once into [`opening_types_proof_sheet`].
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`OpeningTypesFlightCard`] packing `diag_count = 6`,
 * `chamber_target = 7`, `rev_pin = 5`, and both CPI-/SI rails.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation with no double execution of Block 4 checks; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps `validity > 0` onto `macro_cpi = +1` (else `-2`) and propagates `t4_verdict`
 * (`+1/0/-1/-2`) across `[E-OPEN-0204 | Tryte5 244/0xF4 Rollback]` and
 * `[E-OPEN-0206 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn opening_types_flight_card(kind: Option<MetadataFileKind>) -> OpeningTypesFlightCard {                         // | || [C.1] FN_FC     ||
    let ps = opening_types_proof_sheet(kind);                                                                        // | || [C.1] FC_PS     ||
    OpeningTypesFlightCard {                                                                                         // | || [C.1] FC_0      ||
        diag_count: u32::from(OPENING_DIAG_CODE_COUNT), chamber_target: 7,                                           // | || [C.1] FC_1      ||
        macro_cpi: if ps.validity > 0 { 1 } else { -2 }, micro_si: ps.t4_verdict,                                    // | || [C.1] FC_2      ||
        rev_pin: OPENING_TYPES_REV as u8, reserved: 0,                                                               // | || [C.1] FC_3      ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `opening::types` earns its `0x01` leaf baton cleanly.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `true` when [`opening_types_proof_sheet`] for `MetadataFileKind::Rust` yields a non-zero
 * `earned_baton`, otherwise `false`.
 *
 * # Panics & Invariants
 * Zero-heap readiness probe consumed by `opening::mod` mask rollup; never panics.
 *
 * # Diagnostic & DAR Codes
 * Returns `false` whenever `[E-OPEN-0204 | Tryte5 244/0xF4 Rollback]` or
 * `[E-OPEN-0206 | Tryte5 243/0xF3 Halt]` suppresses baton release.
 */                                                                                                                  // | || [C.1] DOC_RD    ||
#[must_use]                                                                                                          // | || [C.1] MU_RD     ||
pub fn is_opening_types_ready() -> bool {                                                                            // | || [C.1] FN_RD     ||
    opening_types_proof_sheet(Some(MetadataFileKind::Rust)).earned_baton != 0                                      // ==| || [C.1] RD_RET    ||
}                                                                                                                    // | || [C.1] FN_RDE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail Label & Tryte5 Sentinel Projectors | Z=0 PROJECT ]-------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `OpeningTypesFlightCard` onto CPI-/SI Double-Rail labels & Tryte5 sentinel bytes.          | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Rung-6B telemetry aligned with Track 0 Tryte5 (`243..246`) and CPI-SI Double-Rail labels.     | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` matchers reverse-walking `Closing <-- Audit` over `(macro_cpi, micro_si)`.          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail & Tryte5 Projection Functions ([STD]) ]------------------------------------------------ | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: `project_opening_types_rail` & `project_opening_types_tryte5` ] - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects [`OpeningTypesFlightCard`] onto its CPI-/SI Double-Rail status label.
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`OpeningTypesFlightCard`] synthesized in Block 5.
 *
 * # Returns
 * Static rail label `"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"THROW:ROLLBACK"`, or
 * `"TRIPWIRE:HALT"`.
 *
 * # Panics & Invariants
 * Pure `const fn` zero-heap matcher over `(card.macro_cpi, card.micro_si)`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `"THROW:ROLLBACK"` aligns with `[E-OPEN-0204 | Tryte5 244/0xF4 Rollback]`.
 * - `"TRIPWIRE:HALT"` aligns with `[E-OPEN-0206 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.2] DOC_RL    ||
#[must_use]                                                                                                          // | || [C.2] MU_RL     ||
pub const fn project_opening_types_rail(card: &OpeningTypesFlightCard) -> &'static str {                             // | || [C.2] FN_RL     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] RL_MT     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] RL_1      ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] RL_2      ||
        (_, -1) => "THROW:ROLLBACK",                                                                                 // | || [C.2] RL_3      ||
        _ => "TRIPWIRE:HALT",                                                                                        // | || [C.2] RL_4      ||
    }                                                                                                                // | || [C.2] RL_MTE    ||
}                                                                                                                    // | || [C.2] FN_RLE    ||
/**
 * Projects [`OpeningTypesFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`OpeningTypesFlightCard`] synthesized in Block 5.
 *
 * # Returns
 * `246` (`Proceed`), `245` (`Await`), `244` (`Rollback`), or `243` (`Halt`).
 *
 * # Panics & Invariants
 * Pure `const fn` total mapping over `card.micro_si`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Mirrors Track 0 Tryte5 trunks (`246/0xF6 Proceed`, `245/0xF5 Await`, `244/0xF4 Rollback`,
 * `243/0xF3 Halt`) for `[E-OPEN-0201..0206]`.
 */                                                                                                                  // | || [C.2] DOC_T5    ||
#[must_use]                                                                                                          // | || [C.2] MU_T5     ||
pub const fn project_opening_types_tryte5(card: &OpeningTypesFlightCard) -> u8 {                                     // | || [C.2] FN_T5     ||
    match card.micro_si { 1 => 246, 0 => 245, -1 => 244, _ => 243 }                                                // ==| || [C.2] T5_RET    ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Earned Leaf Baton Seal (`0x01`) | Z=0 RECORD ]------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes compile-time sealed baton `OPENING_TYPES_SEALED = 1` consumed by `scan.rs` & `mod.rs`.    | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Enables O(1) earned-baton interlocking across Rung 6B without recursive runtime audits.             | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Single `pub const u32` locked by Block 4 `A.5` and verified by `scan.rs` `A.1`.                     | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Compile-Time Earned Baton Lock ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] BATON   ||
// || | - - [ Group C.3.1.a: `OPENING_TYPES_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Compile-time earned baton seal confirming Rung-6B `opening::types` (`0x01`) stands sealed.
 *
 * # Value & Invariants
 * Fixed at `1`; locked by Block 4 `opening_types_proof_sheet` and checked statically by
 * `opening::scan`, `opening::verify`, and `opening::mod`.
 *
 * # Diagnostic & DAR Codes
 * Drift from `1` triggers `[E-OPEN-0206 | Tryte5 243/0xF3 Halt]` fail-closed.
 */                                                                                                                  // | || [C.3] DOC_SL    ||
pub const OPENING_TYPES_SEALED: u32 = 1;                                                                           // ==| || [PIN] SEALED=1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate | Z=0 COMMIT ]---------------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Releases `OPENING_TYPES_BATON_BIT` (`0x01`) strictly when `card` clears Commit Law invariants.      | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses to release a baton when code counts, revision pins, or T4 state drifts (`-1`/`-2`).         | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_opening_types` pure predicate gating `commit_opening_types_baton`.                      | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Release ([MIN/REQ]) ]------------------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: `can_commit_opening_types` & `commit_opening_types_baton` ] - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release baton `0x01`.
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`OpeningTypesFlightCard`] under commit review.
 *
 * # Returns
 * `true` when `diag_count == 6`, `rev_pin == 5`, `macro_cpi > 0`, `micro_si >= 0`, and
 * `reserved == 0`, otherwise `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` zero-heap gate enforcing fail-closed Commit Law; never panics.
 *
 * # Diagnostic & DAR Codes
 * Returning `false` causes [`commit_opening_types_baton`] to emit
 * `[E-OPEN-0206 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_opening_types(card: &OpeningTypesFlightCard) -> bool {                                       // | || [C.4] FN_CAN    ||
    card.diag_count == OPENING_DIAG_CODE_COUNT as u32 && card.rev_pin == OPENING_TYPES_REV as u8                     // | || [C.4] CAN_1     ||
        && card.macro_cpi > 0 && card.micro_si >= 0 && card.reserved == 0                                          // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_opening_types`] before releasing `OPENING_TYPES_BATON_BIT`
 * (`0x01`).
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`OpeningTypesFlightCard`] validated against Commit Law.
 *
 * # Returns
 * `Ok(OPENING_TYPES_BATON_BIT)` (`0x01`) when Commit Law holds.
 *
 * # Errors
 * Returns `Err("[E-OPEN-0206] ...")` when [`can_commit_opening_types`] returns `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate with zero heap allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal maps deterministically to `[E-OPEN-0206 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_opening_types_baton(                                                                             // | || [C.4] FN_CMT    ||
    card: &OpeningTypesFlightCard,                                                                                   // | || [C.4] FN_CMT1   ||
) -> Result<u32, &'static str> {                                                                                     // | || [C.4] FN_CMT2   ||
    if can_commit_opening_types(card) { Ok(OPENING_TYPES_BATON_BIT) }                                                // | || [C.4] CMT_OK    ||
    else { Err("[E-OPEN-0206] opening::types commit law refused baton release") }                                  // ==| || [C.4] CMT_ERR   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes Block 2 startup types cleanly so scanning and verification share one contract.  : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Exposes `IntakeBehavioralProfile`, `OpeningAssessment`, `DIAG_OPEN_0201..0206` & : || [C.5] INTERMED  ||
// ||   :   `0x01` leaf baton cleanly with zero upward dependencies into `body`, `audit`, `closing`, or `cli`.          : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-6B (`0x01`) leaf closing with 12B/16B PODs & ALGO-02 V2 witness.   : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=operational | t4_state=+1:PROCEED | t4_positions=4       : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ double_rail=true | proof_bound=true | commit_mode=pass_on | witness_states=4 | no_leak=true: || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ audience=tri | schema_tier=standard | third_key=true | subsections=4 | groups=4            : || [C.5] CONTR_3   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Block 2 profile schema & 6 DAR codes clear `0x01` baton cleanly.           : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Generic fallback or standby probe resting calmly at `0:AWAIT`.             : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Block 2 taxonomy anomaly isolated before downstream scanning runs.         : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Lower-rung interlock or self-audit trip stops fail-closed (`E-OPEN-0206`). : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key 2 Kings 9:16 (open:WEB) [C40.53[-0+++]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "So Jehu rode in a chariot, and went to Jezreel; for Joram lay there. Ahaziah king of Judah was come down   : || [C.5] 3RD_TXT   ||
// ||   :    to see Joram."                                                                                             : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
