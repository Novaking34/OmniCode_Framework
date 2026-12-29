// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Rung 6C Body Types & DAR Codes          | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/framework/body/types.rs                                         | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.framework.body.types                                | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.framework                                                    | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 6C - Block 3 Body Tier, Summary Structs & DIAG_BODY_0301..0306 DAR Codes            | || [M.2] LAYER     ||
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
// || | @role          Define BodyTier, BodySummary, B.0..B.N Execution Models & DIAG_BODY_0301..0306 Tryte5 DAR Codes  | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-6C Types Leaf)                               | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(1) Block 3 taxonomy & POD construction across all 17 file kinds & 4 grains                     | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0:MINIMAL | IDEAL=+1:STANDARD | MAX=All Track Artifacts                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: body/mod.rs | below: error, common, core, rules, metadata | out: scan.rs, verify.rs      | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Strict downward DAG: zero upward imports into `audit`, `closing`, `fmt`, `languages` or `cli`.| || [M.6] INVAR 2   ||
// || |                3. Preserves exact `BodyTier` & `BodySummary` APIs while exposing `DIAG_BODY_0301..0306`.        | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 2 Samuel 5:11                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "And Hiram king of Tyre sent messengers to David, and cedar trees, and carpenters, and masons: and they     : || [Z:-1] KJV_TXT  ||
// ||   :    built David an house."                                                                                     : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web 1 Chronicles 14:1                                                                              : || [Z:-1] WEB (+1) ||
// ||   :   "Hiram king of Tyre sent messengers to David, and cedar trees, and masons, and carpenters, to build him a   : || [Z:-1] WEB_TXT  ||
// ||   :    house."                                                                                                    : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C33.124[000+0]] (2 Samuel 5:11) | [C44.83[0---+]] (1 Chronicles 14:1) dual-witness coords     : || [Z:-1] ANCHOR   ||
// ||   : @principle     Skilled carpenters and masons shape Block 3 body logic cleanly apart from tests and closing    : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:a2c1f0871da390952ec63cb4:bed37dd190529377d437cc633b548177bb298c5c45a6abd5      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Defines clear Body grades so core implementation blocks stay tidy and test-free.     : || [M.8] HUMAN     ||
// ||   :   For Intermediate Developers: Houses `BodyTier`, `BodySummary`, `DIAG_BODY_0301..0306` & 12B/16B PODs apart  : || [M.8] INTERMED  ||
// ||   :     from Block 3 scanning (`scan.rs`) and policy verification (`verify.rs`).                                  : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Rung-6C (`0x01`) types leaf enforcing Y-Space Syntyne body taxonomy   : || [M.8] ENGINE    ||
// ||   :     across Closed Option A, Open-Border, Pure JSON, and Generic 5-Block files with zero external crates.      : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Block 3 ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.           : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Body Types, Profile & DAR Codes   | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Rustdoc | O.2 Imports | O.3 Pins | O.4 Profile & PODs | O.5 Model | O.6 Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Block 3 Taxonomy Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Rung-6C (`0x01`) Block 3 Body contract profile, assessment & `DIAG_BODY_*` codes. | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc      : Closed `/*! ... */` docs mapping `DIAG_BODY_0301..0306` & 4 grains.  | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Imports    : Strictly below (`error`, `core`, `metadata`, `opening`); acyclic.    | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable Pins      : Rev 5, baton `0x01`, `BODY_AUDITOR_ID` & `BODY_DIAG_CODE_COUNT = 6`. | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Profile & PODs      : `BodyContractProfile`, `BodyAssessment`, 12B & 16B `#[repr(C)]` PODs.| || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module-Level Multi-Line Rustdoc Header | Z=0 THRESHOLD ]-----------------------------------------------+ || [O.1] DOC_STD   ||
// || | DOC: WHAT - Documents Rung-6C (`0x01`) Block 3 Body contract profile, assessment & `DIAG_BODY_0301..0306`.      | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Block 3 data models cleanly isolated from multi-grain scanning (`scan`) & verification.       | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A multi-line `/*! ... */` window (`<= 96` interior cols, zero rail pollution).        | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_HDR ||
// || | - - [ Group O.1.1.a: Tri-Audience Body Types Overview & DAR Diagnostic Map ] - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Rung-6C (`0x01`) Block 3 Body contract profile, assessment structs & `DIAG_BODY_0301..0306`.
 *
 * # Diagnostic & DAR Codes (Re-Exported from Rung 1 `crate::error`)
 * - `[E-BODY-0301 | Tryte5 244/0xF4 Rollback]`: Missing Block 3 Body banner or JSON key.
 * - `[E-BODY-0302 | Tryte5 249/0xF9 TrapBounds]`: Block 3 framed/open-border/JSON comment drift.
 * - `[E-BODY-0303 | Tryte5 251/0xFB TrapParityCrc]`: `@body_contract` honesty contradiction.
 * - `[E-BODY-0304 | Tryte5 244/0xF4 Rollback]`: Block 2/4/5 or unit-test leakage inside Body.
 * - `[E-BODY-0305 | Tryte5 244/0xF4 Rollback]`: Block 3 class conflict or incomplete framed hull.
 * - `[E-BODY-0306 | Tryte5 243/0xF3 Halt]`: Block 3 capsule self-audit or commit invariant halt.
 *
 * # For Everyday Builders & Non-Programmers
 * Holds the structured workshop profile for Block 3 so core logic stays organized in ordered
 * rooms (`B.0..B.N`) without stray setup or test suites sneaking in.
 *
 * # For Systems Programmers & Crate Architects
 * Rung-6C (`0x01`) pure data leaf strictly downward over `error`, `core`, `metadata`, and
 * `opening` with fixed 12B FlightCard and 16B ProofSheet `#[repr(C)]` PODs.
 */                                                                                                                  // | || [O.1] DOC_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward-DAG Import Firewall | Z=0 FIREWALL ]----------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits std `BTreeMap` plus downward `core`, `error`, and `metadata` symbols strictly.               | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves strict downward DAG (`Rungs 1..5 -> metadata -> body::types -> scan -> verify`).          | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports plus re-export of canonical `DIAG_BODY_0301..0306` from Rung 1 `error`.      | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library & Sealed Downward Imports ([MIN/REQ]) ]------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Core, Error & Metadata Downward Seams ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use std::collections::BTreeMap;                                                                                      // | || [O.2] USE_MAP   ||
use crate::auditors::framework::metadata::{METADATA_SEALED, MetadataFileKind};                                       // | || [O.2] USE_META  ||
use crate::core::{BodyTier, CORE_SEALED, GroupCoord, SubsectionCoord};                                               // | || [O.2] USE_CORE  ||
pub use crate::error::{                                                                                              // | || [O.2] USE_ERR0  ||
    DIAG_BODY_BANNER_MISSING, DIAG_BODY_CONTRACT_DRIFT, DIAG_BODY_GEOMETRY_DRIFT,                                    // | || [O.2] USE_ERR1  ||
    DIAG_BODY_CLASS_CONFLICT, DIAG_BODY_SELF_AUDIT_HALT, DIAG_BODY_TEST_LEAK,                                        // | || [O.2] USE_ERR2  ||
};                                                                                                                 // ==| || [O.2] USE_ERRE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Baton & Auditor Identity Pins | Z=0 PINS ]-----------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x01`, `BODY_AUDITOR_ID`, module ID & diagnostic count (`6`).              | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors compile-time calipers in Block 4 `A.1` and O(1) baton rollup inside `body/mod.rs`.          | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Public immutable scalars and string identifiers verified statically in Block 4 `A.1`.               | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Interface Revision, Baton Bit & Identity Constants ([MIN/REQ]) ]----------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Body Types Identity, Rev 5, Baton `0x01` & Code Count ] - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Canonical module identifier registered inside `ACTIVE_AUDITORS` for Block 3 Body.
 *
 * # Value & Invariants
 * Fixed non-empty dot-separated identifier pinned by Block 4 `body_types_static_proof`.
 *
 * # Diagnostic & DAR Codes
 * Empty identity fails Block 4 static proof with `[E-BODY-0306 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_AID   ||
pub const BODY_AUDITOR_ID: &str = "omnicode.track7.validator.omnicheck.auditors.body";                             // ==| || [PIN] AUD_ID    ||
/**
 * Canonical dot-separated leaf identifier matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Non-empty static string pinned by `can_commit_body_types` and re-exported as
 * `BODY_TYPES_CLOSING_ID`.
 *
 * # Diagnostic & DAR Codes
 * Empty identifier blocks leaf commit with `[E-BODY-0306 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_MOD   ||
pub const BODY_TYPES_MODULE_ID: &str =                                                                               // | || [O.3] MOD_0     ||
    "omnicode.track7.validator.omnicheck.auditors.framework.body.types";                                           // ==| || [PIN] MOD_ID    ||
/**
 * Interface revision pin for `body::types` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed at `5` matching Block 1 `@interface_rev Rev 5`; verified statically in Block 4.
 *
 * # Diagnostic & DAR Codes
 * Revision drift triggers `[E-BODY-0306 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const BODY_TYPES_REV: u32 = 5;                                                                                 // ==| || [PIN] REV=5     ||
/**
 * Intra-capsule leaf baton bit owned by `body::types` (`0x01`).
 *
 * # Value & Invariants
 * Bit `0` (`0x01`) of `BODY_FULL_MASK` (`0x07`); released strictly by
 * [`commit_body_types_baton`].
 *
 * # Diagnostic & DAR Codes
 * Missing baton bit surfaces as `[E-BODY-0306 | Tryte5 243/0xF3 Halt]` inside `body::mod`.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const BODY_TYPES_BATON_BIT: u32 = 0x01;                                                                        // ==| || [PIN] BIT=0x01  ||
/**
 * Count of canonical `DIAG_BODY_0301..0306` diagnostic presets registered in `crate::error`.
 *
 * # Value & Invariants
 * Fixed at `6`; pinned by Block 4 `A.1` assertions and Block 5 `can_commit_body_types`.
 *
 * # Diagnostic & DAR Codes
 * Mismatch with `6` trips `[E-BODY-0306 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_CNT   ||
pub const BODY_DIAG_CODE_COUNT: u8 = 6;                                                                            // ==| || [PIN] DIAGS=6   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Body Contract Profile, Assessment, Status & 12B/16B PODs | Z=0 ONTOLOGY ]------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `BodyContractProfile`, `BodyAssessment`, `BodyTypesStatus`, 12B & 16B `#[repr(C)]` PODs.    | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Preserves 100% of existing Block 3 fields while adding Shell/JSON/JSONC telemetry & proof PODs.     | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Plain Rust data structs plus exact `#[repr(C)]` 12B FlightCard & 16B ProofSheet verified in `A.1`.  | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Body Contract Profile, Assessment & Quad-State PODs ([MIN/REQ]) ]---------------------------------- | || [O.4.1] STRUCTS ||
// || | - - [ Group O.4.1.a: `BodyContractProfile`, `BodyAssessment` & Fixed C-ABI PODs ] - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Deterministic structural and contract profile extracted from Block 3 (`BODY`) across all
 * 16 [`MetadataFileKind`] formats and 4 `FrameworkGrain` skins.
 *
 * # Fields
 * Captures `@body_contract` promises, Block 3 frame/border geometry, `B.0..B.N` rooms and
 * 4-level coordinates, language/manifest observations, leakage faults, and contradictions.
 *
 * # Invariants
 * Default instance (`BodyContractProfile::default()`) has zero faults, zero leakage, and no
 * declared contract (`has_hard_scan_faults() == false`).
 *
 * # Diagnostic & DAR Codes
 * - `frame_geometry_errors` maps to `[E-BODY-0302 | Tryte5 249/0xF9 TrapBounds]`.
 * - `contradictions` maps to `[E-BODY-0303 | Tryte5 251/0xFB TrapParityCrc]`.
 * - `leakage_violations` maps to `[E-BODY-0304 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [O.4] DOC_BCP   ||
#[derive(Debug, Clone, Default, PartialEq, Eq)]                                                                      // | || [O.4] BCP_DRV   ||
pub struct BodyContractProfile {                                                                                     // | || [O.4] BCP_DEF   ||
    /**
     * Declared `@body_contract` or JSON `"body_contract"` key-value promises (lowercased).
     */                                                                                                              // | || [O.4] BCP_D01   ||
    pub declared_contract: BTreeMap<String, String>,                                                                 // | || [O.4] BCP_F01   ||
    /**
     * True when `BLOCK 3:` banner or `"block_3_body"` root key exists in the buffer.
     */                                                                                                              // | || [O.4] BCP_D02   ||
    pub has_block3_banner: bool,                                                                                     // | || [O.4] BCP_F02   ||
    /**
     * True when `BLOCK 3:` opens a Sovereign (`143`/`140`-col) or Open-Border Body Card.
     */                                                                                                              // | || [O.4] BCP_D03   ||
    pub has_140_frame: bool,                                                                                         // | || [O.4] BCP_F03   ||
    /**
     * Detected width of the Body Card (`143`, `140`, `100`, or `0`).
     */                                                                                                              // | || [O.4] BCP_D04   ||
    pub detected_vault_cols: usize,                                                                                  // | || [O.4] BCP_F04   ||
    /**
     * True when `[B.0]` / `B.0:` / `T.0:` / `"b0_order_map"` navigation map appears.
     */                                                                                                              // | || [O.4] BCP_D05   ||
    pub has_org_chart: bool,                                                                                         // | || [O.4] BCP_F05   ||
    /**
     * Ordered `(room_idx, shape_class)` pairs parsed from `B.0` (e.g. `B.1..B.N`).
     */                                                                                                              // | || [O.4] BCP_D06   ||
    pub org_chart_rooms: Vec<(usize, Option<String>)>,                                                               // | || [O.4] BCP_F06   ||
    /**
     * Detected ordered room indices (`1..=N`) declared via `B.1..B.N` below `B.0`.
     */                                                                                                              // | || [O.4] BCP_D07   ||
    pub rooms_found: Vec<usize>,                                                                                     // | || [O.4] BCP_F07   ||
    /**
     * Working `Z=0` subsystem rooms (`B.1..B.K-1`) excluding `Z=-1` Sanctuary rooms.
     */                                                                                                              // | || [O.4] BCP_D08   ||
    pub working_rooms: Vec<usize>,                                                                                   // | || [O.4] BCP_F08   ||
    /**
     * Shape classifications observed directly on `B.1..B.N` headings below `B.0`.
     */                                                                                                              // | || [O.4] BCP_D09   ||
    pub room_shapes: BTreeMap<usize, Option<String>>,                                                                // | || [O.4] BCP_F09   ||
    /**
     * Ordered two-level subsection indices `(section, subsection)` seen below `B.0`.
     */                                                                                                              // | || [O.4] BCP_D10   ||
    pub subsections_found: Vec<(usize, usize)>,                                                                      // | || [O.4] BCP_F10   ||
    /**
     * Extracted 3-level `Subsection` coordinates (`B.y.z`) inside Block 3.
     */                                                                                                              // | || [O.4] BCP_D11   ||
    pub hierarchy_subsections_found: Vec<SubsectionCoord>,                                                           // | || [O.4] BCP_F11   ||
    /**
     * Extracted 4-level `Group` coordinates (`B.y.z.<g>`) inside Block 3.
     */                                                                                                              // | || [O.4] BCP_D12   ||
    pub groups_found: Vec<GroupCoord>,                                                                               // | || [O.4] BCP_F12   ||
    /**
     * `Z=0` working rooms missing complete `DOC: WHAT / WHY / HOW` co-located triads.
     */                                                                                                              // | || [O.4] BCP_D13   ||
    pub working_rooms_missing_doc: Vec<usize>,                                                                       // | || [O.4] BCP_F13   ||
    /**
     * `Z=0` working rooms containing zero `B.x.y` internal subsections.
     */                                                                                                              // | || [O.4] BCP_D14   ||
    pub working_rooms_missing_subsections: Vec<usize>,                                                               // | || [O.4] BCP_F14   ||
    /**
     * Line numbers carrying forbidden blank right-hand outer gutters.
     */                                                                                                              // | || [O.4] BCP_D15   ||
    pub blank_gutter_lines: Vec<usize>,                                                                              // | || [O.4] BCP_F15   ||
    /**
     * Non-Cargo tables placed inside Cargo-strict Block 3 (`class=cargo_body`).
     */                                                                                                              // | || [O.4] BCP_D16   ||
    pub cargo_body_forbidden_tables: Vec<(usize, String)>,                                                           // | || [O.4] BCP_F16   ||
    /**
     * Detected `Z=+1`, `Z=0`, `Z=-1` markers inside Block 3.
     */                                                                                                              // | || [O.4] BCP_D17   ||
    pub z_markers_found: Vec<String>,                                                                                // | || [O.4] BCP_F17   ||
    /**
     * True when canonical `[PROTO]` + `BODY --> AUDIT` flow gate appears.
     */                                                                                                              // | || [O.4] BCP_D18   ||
    pub has_proto_flow: bool,                                                                                        // | || [O.4] BCP_F18   ||
    /**
     * True when legacy `[EXEC]` + `BODY --> AUDIT` flow marker appears without `[PROTO]`.
     */                                                                                                              // | || [O.4] BCP_D19   ||
    pub has_legacy_exec_flow: bool,                                                                                  // | || [O.4] BCP_F19   ||
    /**
     * True when either canonical `[PROTO]` or legacy `[EXEC]` `BODY --> AUDIT` appears.
     */                                                                                                              // | || [O.4] BCP_D20   ||
    pub has_flow_gate: bool,                                                                                         // | || [O.4] BCP_F20   ||
    /**
     * True when minimal/skeleton marker (`@archetype skeleton` / `@body_skeleton`) appears.
     */                                                                                                              // | || [O.4] BCP_D21   ||
    pub has_skeleton_marker: bool,                                                                                   // | || [O.4] BCP_F21   ||
    /**
     * True when unframed Block 3 holds active legacy code/tables or `Sub-Assembly 3.x`.
     */                                                                                                              // | || [O.4] BCP_D22   ||
    pub has_legacy_active_code: bool,                                                                                // | || [O.4] BCP_F22   ||
    /**
     * True when dual-audience Block 3 rationale (`Everyday` + `Systems`/`Architect`) appears.
     */                                                                                                              // | || [O.4] BCP_D23   ||
    pub has_dual_audience: bool,                                                                                     // | || [O.4] BCP_F23   ||
    /**
     * True when tri-audience Block 3 rationale (`Everyday` + `Intermediate` + `Senior`) appears.
     */                                                                                                              // | || [O.4] BCP_D24   ||
    pub has_tri_audience: bool,                                                                                      // | || [O.4] BCP_F24   ||
    /**
     * True when Block 3 carries non-empty structural or operational content.
     */                                                                                                              // | || [O.4] BCP_D25   ||
    pub has_content: bool,                                                                                           // | || [O.4] BCP_F25   ||
    /**
     * Observed downward architectural layers (`name`, `rank`, `allowed_dependencies`).
     */                                                                                                              // | || [O.4] BCP_D26   ||
    pub observed_layers: Vec<(String, u8, Vec<String>)>,                                                             // | || [O.4] BCP_F26   ||
    /**
     * Observed required elastic surfaces count from `[surfaces]` / `+==[ surfaces ]`.
     */                                                                                                              // | || [O.4] BCP_D27   ||
    pub observed_surfaces: usize,                                                                                    // | || [O.4] BCP_F27   ||
    /**
     * Observed architectural data records (`[[registers]]` / `[[sentinels]]` / table rows).
     */                                                                                                              // | || [O.4] BCP_D28   ||
    pub observed_records: usize,                                                                                     // | || [O.4] BCP_F28   ||
    /**
     * Observed declared elasticity tiers (`[[tiers]]` / `[TIER N]`) inside Block 3.
     */                                                                                                              // | || [O.4] BCP_D29   ||
    pub observed_tiers: usize,                                                                                       // | || [O.4] BCP_F29   ||
    /**
     * Observed `[lib]` / `[ [lib] ]` count inside Block 3.
     */                                                                                                              // | || [O.4] BCP_D30   ||
    pub observed_lib: usize,                                                                                         // | || [O.4] BCP_F30   ||
    /**
     * Observed `[[test]]` / `[ [[test]] ]` count inside Block 3.
     */                                                                                                              // | || [O.4] BCP_D31   ||
    pub observed_tests: usize,                                                                                       // | || [O.4] BCP_F31   ||
    /**
     * Observed `[[bin]]` / `[ [[bin]] ]` count inside Block 3.
     */                                                                                                              // | || [O.4] BCP_D32   ||
    pub observed_bins: usize,                                                                                        // | || [O.4] BCP_F32   ||
    /**
     * Observed `[alias]` entries inside Cargo config Block 3 (`portable_aliases`).
     */                                                                                                              // | || [O.4] BCP_D33   ||
    pub observed_aliases: usize,                                                                                     // | || [O.4] BCP_F33   ||
    /**
     * True when strict Rust / Clippy lint tables appear inside Cargo/slate Block 3.
     */                                                                                                              // | || [O.4] BCP_D34   ||
    pub observed_strict_lints: bool,                                                                                 // | || [O.4] BCP_F34   ||
    /**
     * True when strict `-Werror` / `OMNI_BEDROCK_STRICT_FLAGS` wiring appears in Block 3.
     */                                                                                                              // | || [O.4] BCP_D35   ||
    pub observed_strict_link: bool,                                                                                  // | || [O.4] BCP_F35   ||
    /**
     * CMake `function(...)` or `.slate` `[ [cmake.cogs] ]` cog identifiers seen in Block 3.
     */                                                                                                              // | || [O.4] BCP_D36   ||
    pub observed_factories: Vec<String>,                                                                             // | || [O.4] BCP_F36   ||
    /**
     * True when heap allocator calls (`malloc`, `free`, etc.) appear in Block 3.
     */                                                                                                              // | || [O.4] BCP_D37   ||
    pub observed_has_heap_alloc: bool,                                                                               // | || [O.4] BCP_F37   ||
    /**
     * True when active Block 3 C code uses raw `NULL` instead of `OMNI_NULL`.
     */                                                                                                              // | || [O.4] BCP_D38   ||
    pub observed_c_raw_null: bool,                                                                                   // | || [O.4] BCP_F38   ||
    /**
     * Count of `static inline` C/C++ definitions found directly in Block 3.
     */                                                                                                              // | || [O.4] BCP_D39   ||
    pub observed_c_inline_fns: usize,                                                                                // | || [O.4] BCP_F39   ||
    /**
     * True when Block 3 C/C++ active code performs `#include` or `_MASK`/`_NEED_` routing.
     */                                                                                                              // | || [O.4] BCP_D40   ||
    pub observed_c_include_or_mask: bool,                                                                            // | || [O.4] BCP_F40   ||
    /**
     * Count of `pub fn` / `pub const fn` Rust definitions found directly in Block 3.
     */                                                                                                              // | || [O.4] BCP_D41   ||
    pub observed_rust_pub_fns: usize,                                                                                // | || [O.4] BCP_F41   ||
    /**
     * True when active Block 3 Rust code imports `std::` / `alloc::`.
     */                                                                                                              // | || [O.4] BCP_D42   ||
    pub observed_rust_std_import: bool,                                                                              // | || [O.4] BCP_F42   ||
    /**
     * True when active Block 3 Rust code uses standalone `unsafe`.
     */                                                                                                              // | || [O.4] BCP_D43   ||
    pub observed_rust_unsafe: bool,                                                                                  // | || [O.4] BCP_F43   ||
    /**
     * True when active Block 3 Go code imports `"C"` (CGO).
     */                                                                                                              // | || [O.4] BCP_D44   ||
    pub observed_go_cgo: bool,                                                                                       // | || [O.4] BCP_F44   ||
    /**
     * True when active Block 3 Go code imports an external dotted module path.
     */                                                                                                              // | || [O.4] BCP_D45   ||
    pub observed_go_external_import: bool,                                                                           // | || [O.4] BCP_F45   ||
    /**
     * Jurisdiction leakage findings (Block 2/4/5 sections or tests placed inside Block 3).
     */                                                                                                              // | || [O.4] BCP_D46   ||
    pub leakage_violations: Vec<(usize, String)>,                                                                    // | || [O.4] BCP_F46   ||
    /**
     * Hard geometry or monotonic ordering errors on a declared Body Image or JSON/JSONC.
     */                                                                                                              // | || [O.4] BCP_D47   ||
    pub frame_geometry_errors: Vec<(usize, String)>,                                                                 // | || [O.4] BCP_F47   ||
    /**
     * Direct contradictions between declared `@body_contract` and live Block 3 code.
     */                                                                                                              // | || [O.4] BCP_D48   ||
    pub contradictions: Vec<String>,                                                                                 // | || [O.4] BCP_F48   ||
    /**
     * True when Block 3 uses modern `100`-col tagged open-border ceilings/floors.
     */                                                                                                              // | || [O.4] BCP_D49   ||
    pub is_open_border_doc: bool,                                                                                    // | || [O.4] BCP_F49   ||
    /**
     * True when Block 3 contains legacy floating `+ - [ DOC: ... ] - +` sub-boxes.
     */                                                                                                              // | || [O.4] BCP_D50   ||
    pub has_detached_doc_subbox: bool,                                                                               // | || [O.4] BCP_F50   ||
    /**
     * Count of non-trivial bare numeric magic literals detected inside C/C++ Block 3 code.
     */                                                                                                              // | || [O.4] BCP_D51   ||
    pub observed_c_magic_literals: usize,                                                                            // | || [O.4] BCP_F51   ||
    /**
     * True when Block 3 was extracted from a pure RFC-8259 `"block_3_body"` JSON object.
     */                                                                                                              // | || [O.4] BCP_D52   ||
    pub is_structured_json: bool,                                                                                    // | || [O.4] BCP_F52   ||
    /**
     * True when Block 3 uses inside-root `100`-col `//` open-border JSONC beams.
     */                                                                                                              // | || [O.4] BCP_D53   ||
    pub observed_jsonc_open_border: bool,                                                                            // | || [O.4] BCP_F53   ||
    /**
     * Count of Shell functions (`fn_name() {`) observed inside Block 3.
     */                                                                                                              // | || [O.4] BCP_D54   ||
    pub observed_shell_fn_count: usize,                                                                              // | || [O.4] BCP_F54   ||
}                                                                                                                    // | || [O.4] BCP_END   ||
/**
 * Complete quad-state Block 3 Body assessment outcome for a single audited file.
 *
 * # Fields
 * `tier`, `profile`, and `gaps`.
 *
 * # Invariants
 * When `tier == BodyTier::Standard`, `gaps` is empty and `profile.has_hard_scan_faults()` is
 * `false`.
 *
 * # Diagnostic & DAR Codes
 * `BodyTier::Misaligned` correlates with one or more `[E-BODY-0301..0305]` DAR tickets.
 */                                                                                                                  // | || [O.4] DOC_BA    ||
#[derive(Debug, Clone)]                                                                                              // | || [O.4] BA_DRV    ||
pub struct BodyAssessment {                                                                                          // | || [O.4] BA_DEF    ||
    /**
     * Final quad-state classification (`Standard`, `Minimal`, `AlignedOutdated`, `Misaligned`).
     */                                                                                                              // | || [O.4] BA_D1     ||
    pub tier: BodyTier,                                                                                              // | || [O.4] BA_F1     ||
    /**
     * Extracted cogs, DAG topology, leakage checks, and contract profile.
     */                                                                                                              // | || [O.4] BA_D2     ||
    pub profile: BodyContractProfile,                                                                                // | || [O.4] BA_F2     ||
    /**
     * Itemized upgrade debt reasons when `tier != Standard`.
     */                                                                                                              // | || [O.4] BA_D3     ||
    pub gaps: Vec<String>,                                                                                           // | || [O.4] BA_F3     ||
}                                                                                                                    // | || [O.4] BA_END    ||
/**
 * Quad-state T4 outcome for `body::types` taxonomy evaluation (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed = 1`: dedicated Block 3 profile/kind maps deterministically.
 * - `Await = 0`: `Generic` fallback or standby `None` probe resting cleanly.
 * - `Rollback = -1`: Block 3 contract or leakage taxonomy anomaly.
 * - `Halt = -2`: Rung-3/6A interlock or self-audit trip.
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` single-byte signed discriminant carried directly inside `BodyTypesFlightCard`.
 *
 * # Invariants
 * Discriminants map strictly to Track 0 quad-state signs (`+1`, `0`, `-1`, `-2`).
 *
 * # Diagnostic & DAR Codes
 * - `Rollback (-1)`: `[E-BODY-0303 | Tryte5 251/0xFB TrapParityCrc]`.
 * - `Halt (-2)`: `[E-BODY-0306 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum BodyTypesStatus {                                                                                           // | || [O.4] ST_DEF    ||
    /**
     * Block 3 profile schema and DAR taxonomy verified cleanly (`+1:PROCEED`).
     */                                                                                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Generic fallback or standby probe resting cleanly (`0:AWAIT`).
     */                                                                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Block 3 contract or leakage anomaly caught (`[E-BODY-0303 | Tryte5 251/0xFB]`).
     */                                                                                                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Lower-rung interlock or self-audit failure (`[E-BODY-0306 | Tryte5 243/0xF3 Halt]`).
     */                                                                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding `body::types` Flight Card POD emitted in Block 5.
 *
 * # Fields
 * `diag_count`, `shape_count`, `macro_cpi`, `micro_si`, `rev_pin`, and `reserved`.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact `12` bytes, alignment `4`, zero hidden padding:
 * `u32 (4B) + u32 (4B) + i8 (1B) + i8 (1B) + u8 (1B) + u8 (1B) = 12B`.
 *
 * # Invariants
 * Synthesized once (`1x`) from [`body_types_proof_sheet`]; `reserved` must remain `0`.
 *
 * # Diagnostic & DAR Codes
 * Projected via [`project_body_types_diag_tag`] onto `"CLEAR"`,
 * `[E-BODY-0303 | Tryte5 251/0xFB TrapParityCrc]`, or `[E-BODY-0306 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct BodyTypesFlightCard {                                                                                     // | || [O.4] FC_DEF    ||
    /**
     * Active `DIAG_BODY_*` preset count (`6`).
     */                                                                                                              // | || [O.4] FC_D1     ||
    pub diag_count: u32,                                                                                             // | || [POD] DIAGS     ||
    /**
     * Canonical cog shape count (`Square`, `Triangle`, `Circle` = `3`).
     */                                                                                                              // | || [O.4] FC_D2     ||
    pub shape_count: u32,                                                                                            // | || [POD] SHAPES    ||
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
 * Fixed 16-byte `#[repr(C)]` zero-padding `body::types` Proof Sheet POD synthesized in `A.5`.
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
 * Interlocks downward on `CORE_SEALED == 1` and `METADATA_SEALED == 1`, locking `earned_baton`
 * non-zero (`0x01` in high 16 bits) strictly when `validity > 0` and `t4_verdict >= 0`.
 *
 * # Diagnostic & DAR Codes
 * Encodes `escalation_code = 306` (`[E-BODY-0306 | Tryte5 243/0xF3 Halt]`) on halt or `303`
 * (`[E-BODY-0303 | Tryte5 251/0xFB TrapParityCrc]`) on rollback.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct BodyTypesProofSheet {                                                                                     // | || [O.4] PS_DEF    ||
    /**
     * Earned baton word (`BODY_TYPES_BATON_BIT = 0x01` in high 16 bits, else `0`).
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
// ||   : For Everyday Builders: Gives every file's main workshop room one clear profile before grading logic runs.     : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Separates `BodyContractProfile`, `BodyAssessment`, `DIAG_BODY_0301..0306` and    : || [O.5] INTERMED  ||
// ||   :   12B/16B PODs cleanly from Block 3 scanning (`scan.rs`) and policy verification (`verify.rs`).               : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-6C (`0x01`) pure data leaf downward over `core`, `error` &         : || [O.5] ENGINE    ||
// ||   :   `metadata` with zero upward dependencies and exact 12B/16B `#[repr(C)]` C-ABI proof telemetry.              : || [O.5] ENGINE+   ||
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
// || +---[ B.0: Internal Order & Body Types Map (class=rust_body.lib | B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 MAP ]---+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Profile Queries    : `has_hard_scan_faults`, `has_complete_contract` & `declared_class`.     | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Assessment Queries : `is_passing_tier` & `is_standard` predicates on `BodyAssessment`.       | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Types Evaluator    : `eval_body_types_status` mapping file kinds onto T4 states.             | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Aud WHY & Gate : Strict zero-`#[test]` Body boundary + `@body_contract`.                 | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] BodyContractProfile Inspection Queries | Z=0 QUERIES ]----------------------------------------+ || [B.1] PROFILE   ||
// || | DOC: WHAT - Exposes pure read-only predicates over `BodyContractProfile` for scanner, verifier & tests.         | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates duplicated fault/contract checks across `body::scan`, `body::verify` & `framework`.      | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Non-mutating `&self` methods (`zero_unsafe`, zero I/O) with full multi-line docstrings.             | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Fault, Contract & Class Queries on `BodyContractProfile` ([MIN/REQ]) ]----------------------------- | || [B.1.1] QUERIES ||
// || | - - [ Group B.1.1.a: `has_hard_scan_faults`, `has_complete_contract` & `declared_class` ] - - - - - - - - - -   | || [GRP] B.1.1.a   ||
impl BodyContractProfile {                                                                                           // | || [B.1] IMP_BCP   ||
    /**
     * Returns `true` when extraction recorded any Block 3 frame geometry fault, forbidden
     * Cargo table, leakage violation, or `@body_contract` contradiction.
     *
     * # Arguments
     * - `&self`: Extracted [`BodyContractProfile`] under inspection.
     *
     * # Returns
     * `true` if any of `frame_geometry_errors`, `cargo_body_forbidden_tables`,
     * `leakage_violations`, or `contradictions` is non-empty, otherwise `false`.
     *
     * # Panics & Invariants
     * Pure non-mutating inspection with zero heap allocation; never panics.
     *
     * # Diagnostic & DAR Codes
     * - `frame_geometry_errors` maps to `[E-BODY-0302 | Tryte5 249/0xF9 TrapBounds]`.
     * - `contradictions` maps to `[E-BODY-0303 | Tryte5 251/0xFB TrapParityCrc]`.
     * - `leakage_violations` and Cargo faults map to `[E-BODY-0304 | Tryte5 244/0xF4 Rollback]`.
     */                                                                                                              // | || [B.1] DOC_HF    ||
    #[must_use]                                                                                                      // | || [B.1] MU_HF     ||
    pub fn has_hard_scan_faults(&self) -> bool {                                                                     // | || [B.1] FN_HF     ||
        !self.frame_geometry_errors.is_empty()                                                                       // | || [B.1] HF_1      ||
            || !self.cargo_body_forbidden_tables.is_empty()                                                          // | || [B.1] HF_2      ||
            || !self.leakage_violations.is_empty()                                                                   // | || [B.1] HF_3      ||
            || !self.contradictions.is_empty()                                                                     // ==| || [B.1] HF_RET    ||
    }                                                                                                                // | || [B.1] FN_HFE    ||
    /**
     * Returns `true` when Block 3 declared a non-empty `@body_contract` or JSON
     * `"body_contract"` map with zero contradictions and zero leakage violations.
     *
     * # Arguments
     * - `&self`: Extracted [`BodyContractProfile`] under inspection.
     *
     * # Returns
     * `true` when `declared_contract` is non-empty and both `contradictions` and
     * `leakage_violations` are empty, otherwise `false`.
     *
     * # Panics & Invariants
     * Pure read-only predicate with zero allocation; never panics.
     *
     * # Diagnostic & DAR Codes
     * Returns `false` whenever `[E-BODY-0303 | Tryte5 251/0xFB TrapParityCrc]` or
     * `[E-BODY-0304 | Tryte5 244/0xF4 Rollback]` faults exist.
     */                                                                                                              // | || [B.1] DOC_CC    ||
    #[must_use]                                                                                                      // | || [B.1] MU_CC     ||
    pub fn has_complete_contract(&self) -> bool {                                                                    // | || [B.1] FN_CC     ||
        !self.declared_contract.is_empty()                                                                           // | || [B.1] CC_1      ||
            && self.contradictions.is_empty()                                                                        // | || [B.1] CC_2      ||
            && self.leakage_violations.is_empty()                                                                  // ==| || [B.1] CC_RET    ||
    }                                                                                                                // | || [B.1] FN_CCE    ||
    /**
     * Returns the lowercased `class` token declared inside `@body_contract` or JSON
     * `"body_contract"`, if present (e.g., `"rust_body.lib"`, `"shell_body.script"`).
     *
     * # Arguments
     * - `&self`: Extracted [`BodyContractProfile`] under inspection.
     *
     * # Returns
     * `Some(&str)` containing the declared class identifier, or `None` when absent.
     *
     * # Panics & Invariants
     * Pure borrowed lookup into `declared_contract`; never panics.
     *
     * # Diagnostic & DAR Codes
     * Missing or invalid dotted subclasses feed `[E-BODY-0303 | Tryte5 251/0xFB TrapParityCrc]`
     * and `[E-BODY-0305 | Tryte5 244/0xF4 Rollback]` in `body::verify`.
     */                                                                                                              // | || [B.1] DOC_DC    ||
    #[must_use]                                                                                                      // | || [B.1] MU_DC     ||
    pub fn declared_class(&self) -> Option<&str> {                                                                   // | || [B.1] FN_DC     ||
        self.declared_contract.get("class").map(String::as_str)                                                    // ==| || [B.1] DC_RET    ||
    }                                                                                                                // | || [B.1] FN_DCE    ||
}                                                                                                                    // | || [B.1] IMP_BCPE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> BodyAssessment Tier Predicates | Z=0 ASSESSMENT ]-------------------------------------------+ || [B.2] ASSESS    ||
// || | DOC: WHAT - Classifies `BodyAssessment` pass/standard status for downstream callers and `framework/mod.rs`.     | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps quad-state tier checks uniform across Block 3 verification and unified 5-Block evaluation.    | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` / `&self` predicates matching `BodyTier` variants cleanly.                          | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Tier Passing & Standard Predicates ([MIN/REQ]) ]--------------------------------------------------- | || [B.2.1] TIERS   ||
// || | - - [ Group B.2.1.a: `is_passing_tier` & `is_standard` ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
impl BodyAssessment {                                                                                                // | || [B.2] IMP_BA    ||
    /**
     * Returns `true` when this Block 3 assessment cleared with zero hard errors
     * (`Standard`, `Minimal`, or `AlignedOutdated`).
     *
     * # Arguments
     * - `&self`: Graded [`BodyAssessment`] under inspection.
     *
     * # Returns
     * `true` for every [`BodyTier`] except `BodyTier::Misaligned`.
     *
     * # Panics & Invariants
     * Pure `const fn` matcher; never panics.
     *
     * # Diagnostic & DAR Codes
     * Returns `false` strictly when `BodyTier::Misaligned` emitted `[E-BODY-0301..0305]`.
     */                                                                                                              // | || [B.2] DOC_PT    ||
    #[must_use]                                                                                                      // | || [B.2] MU_PT     ||
    pub const fn is_passing_tier(&self) -> bool {                                                                    // | || [B.2] FN_PT     ||
        !matches!(self.tier, BodyTier::Misaligned)                                                                 // ==| || [B.2] PT_RET    ||
    }                                                                                                                // | || [B.2] FN_PTE    ||
    /**
     * Returns `true` strictly when this file achieved full `+1:STANDARD` Block 3 compliance
     * with zero upgrade debt gaps.
     *
     * # Arguments
     * - `&self`: Graded [`BodyAssessment`] under inspection.
     *
     * # Returns
     * `true` when `self.tier == BodyTier::Standard` and `self.gaps.is_empty()`, else `false`.
     *
     * # Panics & Invariants
     * Pure read-only predicate; never panics.
     *
     * # Diagnostic & DAR Codes
     * Confirms `+1:STANDARD` closure with zero `[E-BODY-0301..0305]` faults and zero gaps.
     */                                                                                                              // | || [B.2] DOC_ST    ||
    #[must_use]                                                                                                      // | || [B.2] MU_ST     ||
    pub fn is_standard(&self) -> bool {                                                                              // | || [B.2] FN_ST     ||
        self.tier == BodyTier::Standard && self.gaps.is_empty()                                                    // ==| || [B.2] ST_RET    ||
    }                                                                                                                // | || [B.2] FN_STE    ||
}                                                                                                                    // | || [B.2] IMP_BAE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Types Evaluator | Z=0 PROTOCOL SURFACE ]--------------------------------------+ || [B.3] EVAL      ||
// || | DOC: WHAT - Evaluates an optional [`MetadataFileKind`] into [`BodyTypesStatus`] cleanly.                        | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 4 proof sheets and Block 5 projectors deterministic T4 semantics over Block 3 types.    | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - `None` or `Generic` -> `Await`, dedicated formats -> `Proceed` (`const fn`).                        | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Stack-Only Body Types Evaluator ([STD]) ]---------------------------------------------------------- | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_body_types_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Evaluates an optional [`MetadataFileKind`] into its quad-state [`BodyTypesStatus`].
 *
 * # Arguments
 * - `kind`: Optional [`MetadataFileKind`] under Block 3 taxonomy routing.
 *
 * # Returns
 * `BodyTypesStatus::Proceed` for dedicated format kinds, or `BodyTypesStatus::Await` for
 * `None` and `MetadataFileKind::Generic`.
 *
 * # Panics & Invariants
 * Pure `const fn` zero-heap total matcher; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Dedicated format kinds (`Adoc..Jsonc`) -> `BodyTypesStatus::Proceed` (`+1:PROCEED`).
 * - `None` or [`MetadataFileKind::Generic`] -> `BodyTypesStatus::Await` (`0:AWAIT`).
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_body_types_status(kind: Option<MetadataFileKind>) -> BodyTypesStatus {                             // | || [B.3] FN_EV     ||
    match kind {                                                                                                     // | || [B.3] EV_MT     ||
        None | Some(MetadataFileKind::Generic) => BodyTypesStatus::Await,                                            // | || [B.3] EV_AW     ||
        Some(_) => BodyTypesStatus::Proceed,                                                                       // ==| || [B.3] EV_PR     ||
    }                                                                                                                // | || [B.3] EV_MTE    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Exposes simple pass/standard checks over every file's main Block 3 Body workshop.      : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Centralizes `BodyContractProfile` and `BodyAssessment` query methods so          : || [B.4] INTERMED  ||
// ||   :   `body::scan`, `body::verify`, and `framework/mod.rs` never duplicate fault or leakage checks.               : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-6C (`0x01`) `rust_body.lib` leaf (`no_leak=true`)         : || [B.4] ENGINE    ||
// ||   :   strictly downward over `core`, `error`, and `metadata` with zero test leakage or upward imports.            : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true | zero_unsafe=true : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT BLOCK | [V-SPACE] +1 VERITAS | BODY --> AUDIT | Body Types Proof & Self-Audit       | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Proofs: [A.0] Index | [A.1] VERIFY | [A.2] VALIDATE | [A.3] ASSERT | [A.4] EMERGE | [A.5] PROOF | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: AUDIT INDEX (class=rust_audit.lib | 4x4 Fractal DAR | BODY --> AUDIT) | Z=0 INDEX ]--------------------+ || [A.0] INDEX     ||
// || | - [class] rust_audit.lib  : Rung-6C (`0x01`) static ABI calipers, taxonomy self-audit & 16B Proof Sheet.        | || [A.0] CLASS     ||
// || | - [A.1] [VERIFY]   [MIN/REQ] Static Calipers  : 12B FlightCard, 16B ProofSheet, Rev 5, baton `0x01`, 6 codes.   | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] [STD]     Self-Audit Probe : `body_types_self_audit` + `DIAG_BODY_0301..0306` uniqueness.    | || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   [STD]     Triad Gate & DAR : `body_types_triad_gate` (`const fn`) + 4-row DAR table.         | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   [STD]     Inline 4-Sec Mod : Zero-heap `#[cfg(test)]` tests for profile & tier predicates.   | || [A.0] ITEM_4    ||
// || | - [A.5] [PROOF]    [STD]     16B Proof Sheet  : `body_types_proof_sheet` releasing leaf baton `0x01`.           | || [A.0] ITEM_5    ||
// || | - [A.6] [WHY]      [MIN/REQ] Audit Contract   : Tri-Audience WHY + `@audit_contract`.                           | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Compile-Time ABI & Diagnostic Calipers | Z=0 STATIC ]-----------------------------------------+ || [A.1] STATIC    ||
// || | DOC: WHAT - Pins exact 12B FlightCard, 16B ProofSheet, Rev 5, baton `0x01` & 6 `DIAG_BODY_*` subcodes.          | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Catches POD padding drift or lower-rung interlock breaks at compile time with zero runtime cost.    | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - `const _: () = assert!(...)` plus `pub const fn body_types_static_proof() -> bool`.                 | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Compile-Time Size, Interlock & Diagnostic Subcode Pins ([MIN/REQ]) ]------------------------------- | || [A.1.1] CALIPER ||
// || | - - [ Group A.1.1.a: ABI Size, Downward Seals & `DIAG_BODY_0301..0306` Assertions ] - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(core::mem::size_of::<BodyTypesFlightCard>() == 12);                                            // | || [A.1] SZ_FC     ||
const _: () = assert!(core::mem::align_of::<BodyTypesFlightCard>() == 4);                                            // | || [A.1] AL_FC     ||
const _: () = assert!(core::mem::size_of::<BodyTypesProofSheet>() == 16);                                            // | || [A.1] SZ_PS     ||
const _: () = assert!(core::mem::align_of::<BodyTypesProofSheet>() == 4);                                            // | || [A.1] AL_PS     ||
const _: () = assert!(                                                                                               // | || [A.1] PIN_REV0  ||
    BODY_TYPES_REV == 5 && BODY_TYPES_BATON_BIT == 0x01 && BODY_DIAG_CODE_COUNT == 6                                 // | || [A.1] PIN_REV   ||
);                                                                                                                   // | || [A.1] PIN_REV1  ||
const _: () = assert!(CORE_SEALED == 1 && METADATA_SEALED == 1);                                                     // | || [A.1] PIN_DWN   ||
const _: () = assert!(                                                                                               // | || [A.1] PIN_D12A  ||
    DIAG_BODY_BANNER_MISSING.subcode == 301 && DIAG_BODY_GEOMETRY_DRIFT.subcode == 302                               // | || [A.1] PIN_D12   ||
);                                                                                                                   // | || [A.1] PIN_D12B  ||
const _: () = assert!(                                                                                               // | || [A.1] PIN_D34A  ||
    DIAG_BODY_CONTRACT_DRIFT.subcode == 303 && DIAG_BODY_TEST_LEAK.subcode == 304                                    // | || [A.1] PIN_D34   ||
);                                                                                                                   // | || [A.1] PIN_D34B  ||
const _: () = assert!(                                                                                               // | || [A.1] PIN_D56A  ||
    DIAG_BODY_CLASS_CONFLICT.subcode == 305 && DIAG_BODY_SELF_AUDIT_HALT.subcode == 306                              // | || [A.1] PIN_D56   ||
);                                                                                                                   // | || [A.1] PIN_D56B  ||
/**
 * Compile-time `const` proof certifying Rung-6C (`0x01`) `body::types` ABI sizes, downward
 * seals (`CORE_SEALED`, `METADATA_SEALED`), and all 6 `DIAG_BODY_0301..0306` presets.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `true` when 12B/16B POD sizes, `Rev 5`, baton `0x01`, downward seals, non-empty auditor ID,
 * and `BODY_DIAG_CODE_COUNT == 6` all hold.
 *
 * # Panics & Invariants
 * Pure `const fn` zero-heap static caliper paired with Block 4 compile-time asserts; never
 * panics.
 *
 * # Diagnostic & DAR Codes
 * Returning `false` drives [`body_types_self_audit`] and [`body_types_proof_sheet`] into
 * `[E-BODY-0306 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn body_types_static_proof() -> bool {                                                                     // | || [A.1] FN_SP     ||
    core::mem::size_of::<BodyTypesFlightCard>() == 12                                                                // | || [A.1] SP_FC     ||
        && core::mem::size_of::<BodyTypesProofSheet>() == 16                                                         // | || [A.1] SP_PS     ||
        && BODY_TYPES_REV == 5                                                                                       // | || [A.1] SP_REV    ||
        && BODY_TYPES_BATON_BIT == 0x01                                                                              // | || [A.1] SP_BTN    ||
        && CORE_SEALED == 1                                                                                          // | || [A.1] SP_CR     ||
        && METADATA_SEALED == 1                                                                                      // | || [A.1] SP_MT     ||
        && !BODY_AUDITOR_ID.is_empty()                                                                               // | || [A.1] SP_ID     ||
        && BODY_DIAG_CODE_COUNT == 6                                                                               // ==| || [A.1] SP_CNT    ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Live Taxonomy Self-Audit Probe | Z=0 VALIDATE ]---------------------------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies static calipers, profile defaults, assessment tiers & diagnostic code distinctness.        | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Feeds `body/mod.rs` a crisp `Result<(), &'static str>` before `body::scan` runs.                    | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure stack probe exercising `BodyContractProfile`, `BodyAssessment` & `eval_body_types_status`.     | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Runtime Taxonomy Self-Audit ([STD]) ]-------------------------------------------------------------- | || [A.2.1] SELF    ||
// || | - - [ Group A.2.1.a: `body_types_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Runs a zero-I/O self-audit over `body::types` ABI calipers, `DIAG_BODY_0301..0306` codes,
 * and [`eval_body_types_status`] routing across dedicated and generic file kinds.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `Ok(())` when static calipers, clean default profile predicates, and dedicated vs generic
 * status routing all pass cleanly.
 *
 * # Errors
 * Returns `Err("E-BODY-0306")` if any ABI invariant, seal, or taxonomy probe fails.
 *
 * # Panics & Invariants
 * Pure in-memory probe with zero filesystem I/O; never panics.
 *
 * # Diagnostic & DAR Codes
 * Escalates any taxonomy or ABI caliper drift to `[E-BODY-0306 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn body_types_self_audit() -> Result<(), &'static str> {                                                         // | || [A.2] FN_SA     ||
    if !body_types_static_proof() { return Err("E-BODY-0306"); }                                                     // | || [A.2] SA_SP     ||
    let empty = BodyContractProfile::default();                                                                      // | || [A.2] SA_DEF    ||
    if empty.has_hard_scan_faults()                                                                                  // | || [A.2] SA_CHK0   ||
        || empty.has_complete_contract()                                                                             // | || [A.2] SA_CHK0B  ||
        || empty.declared_class().is_some()                                                                          // | || [A.2] SA_CHK0C  ||
    {                                                                                                                // | || [A.2] SA_CHK0D  ||
        return Err("E-BODY-0306");                                                                                   // | || [A.2] SA_CHK1   ||
    }                                                                                                                // | || [A.2] SA_CHKE   ||
    if eval_body_types_status(Some(MetadataFileKind::Rust)) != BodyTypesStatus::Proceed                              // | || [A.2] SA_EV0    ||
        || eval_body_types_status(Some(MetadataFileKind::Shell)) != BodyTypesStatus::Proceed                         // | || [A.2] SA_EV1    ||
        || eval_body_types_status(Some(MetadataFileKind::Json)) != BodyTypesStatus::Proceed                          // | || [A.2] SA_EV2    ||
        || eval_body_types_status(Some(MetadataFileKind::Jsonc)) != BodyTypesStatus::Proceed                         // | || [A.2] SA_EV3    ||
        || eval_body_types_status(Some(MetadataFileKind::Generic)) != BodyTypesStatus::Await                         // | || [A.2] SA_EV4    ||
        || eval_body_types_status(None) != BodyTypesStatus::Await                                                    // | || [A.2] SA_EV5    ||
    { return Err("E-BODY-0306"); }                                                                                   // | || [A.2] SA_EVE    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Triad Gate & DAR Diagnostic Table | Z=0 ASSERT ]----------------------------------------------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Enforces stack-only `body_types_triad_gate` (`const fn`) and documents DAR routes cleanly.          | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives `body::types` O(1) const gating before `body_types_proof_sheet` releases baton `0x01`.        | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Checks `body_types_static_proof()` then maps optional `MetadataFileKind` onto `BodyTypesStatus`.    | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Triad Gate & DAR Coordinate Mapping ([STD]) ]------------------------------------------------------ | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `body_types_triad_gate` & 4-Row DAR Fault Table ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// || | DAR_ROW_1 | +1:PROCEED  | Tryte5 246 (0xF6) | CLEAR       | Dedicated Block 3 kind + static ABI pins clear.     | || [A.3] DAR_1     ||
// || | DAR_ROW_2 |  0:AWAIT    | Tryte5 245 (0xF5) | CLEAR       | Standby `None` or `Generic` fallback rests cleanly. | || [A.3] DAR_2     ||
// || | DAR_ROW_3 | -1:ROLLBACK | Tryte5 244 (0xF4) | E-BODY-0303 | Profile taxonomy / contract anomaly isolated.       | || [A.3] DAR_3     ||
// || | DAR_ROW_4 | NULL:HALT   | Tryte5 243 (0xF3) | E-BODY-0306 | Broken ABI caliper or downward seal halts leaf.     | || [A.3] DAR_4     ||
/**
 * Stack-only `const` triad gate pairing [`body_types_static_proof`] with
 * [`eval_body_types_status`].
 *
 * # Arguments
 * - `kind`: Optional [`MetadataFileKind`] evaluated after static calipers hold.
 *
 * # Returns
 * `BodyTypesStatus::Halt` if [`body_types_static_proof`] fails, otherwise the status returned
 * by [`eval_body_types_status`].
 *
 * # Panics & Invariants
 * Pure `const fn` zero-heap gate enforcing fail-closed behavior; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Static proof failure -> `Halt` (`[E-BODY-0306 | Tryte5 243/0xF3 Halt]`).
 * - Dedicated kind -> `Proceed (+1)`; `None` / `Generic` -> `Await (0)`.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub const fn body_types_triad_gate(kind: Option<MetadataFileKind>) -> BodyTypesStatus {                              // | || [A.3] FN_TG     ||
    if !body_types_static_proof() { return BodyTypesStatus::Halt; }                                                  // | || [A.3] TG_H      ||
    eval_body_types_status(kind)                                                                                   // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Inline 4-Section Unit Tests | Z=0 EMERGE ]----------------------------------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Runs 4 inline unit tests over `BodyContractProfile`, `BodyAssessment`, ProofSheet & FlightCard.     | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms `body::types` stays exact whenever fields or diagnostics change underneath.                | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test leakage into Block 3.                             | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline Unit Tests ([STD]) ]----------------------------------------------------------- | || [A.4.1] UNIT    ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    /**
     * Section 1 (`Always Pass`) inline test verifying clean profile and `Standard` assessment.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when a clean `shell_body.script` profile and `BodyTier::Standard` pass all queries.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` if profile or assessment predicates regress.
     *
     * # Diagnostic & DAR Codes
     * Confirms clean profile triggers zero `[E-BODY-0302..0304]` scan-fault predicates.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_body_types_sec1_always_pass_profile_and_assessment() {                                                   // | || [A.4] SEC1_PASS ||
        let mut p = BodyContractProfile::default();                                                                  // | || [A.4] T1_P      ||
        p.declared_contract.insert("class".into(), "shell_body.script".into());                                      // | || [A.4] T1_CLS    ||
        assert!(!p.has_hard_scan_faults());                                                                          // | || [A.4] T1_HF     ||
        assert!(p.has_complete_contract());                                                                          // | || [A.4] T1_CC     ||
        assert_eq!(p.declared_class(), Some("shell_body.script"));                                                   // | || [A.4] T1_DC     ||
        let a = BodyAssessment { tier: BodyTier::Standard, profile: p, gaps: Vec::new() };                           // | || [A.4] T1_A      ||
        assert!(a.is_passing_tier() && a.is_standard());                                                             // | || [A.4] T1_OK     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test confirming leakage faults mark `Misaligned`.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when a leaked profile triggers `has_hard_scan_faults` and fails `is_passing_tier`.
     *
     * # Panics & Invariants
     * Panics via `assert!` if leakage or misalignment detection silently passes.
     *
     * # Diagnostic & DAR Codes
     * Exercises `[E-BODY-0304 | Tryte5 244/0xF4 Rollback]` leakage fault signaling.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_body_types_sec2_never_fail_fault_and_misaligned() {                                                      // | || [A.4] SEC2_FAIL ||
        let mut p = BodyContractProfile::default();                                                                  // | || [A.4] T2_P      ||
        p.leakage_violations.push((42, "test leaked".into()));                                                       // | || [A.4] T2_LK     ||
        assert!(p.has_hard_scan_faults());                                                                           // | || [A.4] T2_HF     ||
        assert!(!p.has_complete_contract());                                                                         // | || [A.4] T2_CC     ||
        let a = BodyAssessment { tier: BodyTier::Misaligned, profile: p, gaps: vec!["g".into()] };                   // | || [A.4] T2_A      ||
        assert!(!a.is_passing_tier() && !a.is_standard());                                                           // | || [A.4] T2_BAD    ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test pinning triad routing and `DIAG_BODY` subcodes.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when JSON/JSONC yield `Proceed`, `Generic` yields `Await`, and `301`/`306` match.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if triad routing or diagnostic subcodes drift.
     *
     * # Diagnostic & DAR Codes
     * Pins `[E-BODY-0301 | Tryte5 244/0xF4 Rollback]` and `[E-BODY-0306 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_body_types_sec3_invariants_triad_and_diag_codes() {                                                      // | || [A.4] SEC3_INV  ||
        assert_eq!(body_types_triad_gate(Some(MetadataFileKind::Json)), BodyTypesStatus::Proceed);                   // | || [A.4] T3_JS     ||
        assert_eq!(body_types_triad_gate(Some(MetadataFileKind::Jsonc)), BodyTypesStatus::Proceed);                  // | || [A.4] T3_JC     ||
        assert_eq!(body_types_triad_gate(Some(MetadataFileKind::Generic)), BodyTypesStatus::Await);                  // | || [A.4] T3_GN     ||
        assert_eq!(DIAG_BODY_BANNER_MISSING.subcode, 301);                                                           // | || [A.4] T3_D1     ||
        assert_eq!(DIAG_BODY_SELF_AUDIT_HALT.subcode, 306);                                                          // | || [A.4] T3_D6     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying Proof Sheet synthesis and `0x01` commit.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `body_types_proof_sheet` packs `0x01`, self-audit passes, and commit succeeds.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` if Proof Sheet baton or Commit Law regresses.
     *
     * # Diagnostic & DAR Codes
     * Confirms `+1:PROCEED` `0x01` release without `[E-BODY-0306 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_body_types_sec4_emergence_proof_sheet_and_commit() {                                                     // | || [A.4] SEC4_EMER ||
        let ps = body_types_proof_sheet(Some(MetadataFileKind::Shell));                                              // | || [A.4] T4_PS     ||
        let card = body_types_flight_card(Some(MetadataFileKind::Shell));                                            // | || [A.4] T4_FC     ||
        assert!(body_types_self_audit().is_ok());                                                                    // | || [A.4] T4_SA     ||
        assert_eq!(ps.validity, 1);                                                                                  // | || [A.4] T4_V      ||
        assert_eq!(ps.soundness, 1);                                                                                 // | || [A.4] T4_S      ||
        assert_eq!(ps.earned_baton >> 16, BODY_TYPES_BATON_BIT);                                                     // | || [A.4] T4_BTN    ||
        assert_eq!(commit_body_types_baton(&card), Ok(BODY_TYPES_BATON_BIT));                                        // | || [A.4] T4_CMT    ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16B Body Types Proof Sheet Synthesizer | Z=0 PROOF ]--------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `BodyTypesProofSheet` once (`1x`) releasing leaf baton `0x01`.                      | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Supplies `body/mod.rs` O(1) earned-baton rollup for Rung-6C leaf 1 without redundant loops.         | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Sec 1..4 meet-semilattice and packs `BODY_TYPES_BATON_BIT` into high 16 bits.             | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `body_types_proof_sheet` & Baton `0x01` ] - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates Rung-6C (`0x01`) `body::types` calipers and self-audit once (`1x`), returning a
 * fixed 16-byte [`BodyTypesProofSheet`] packing `BODY_TYPES_BATON_BIT` (`0x01`).
 *
 * # Arguments
 * - `kind`: Optional [`MetadataFileKind`] evaluated by [`body_types_triad_gate`] for Section 3.
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`BodyTypesProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x01` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 306` (`[E-BODY-0306 | Tryte5 243/0xF3 Halt]`) on halt or `303`
 *   (`[E-BODY-0303 | Tryte5 251/0xFB TrapParityCrc]`) on rollback.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn body_types_proof_sheet(kind: Option<MetadataFileKind>) -> BodyTypesProofSheet {                               // | || [A.5] FN_PS     ||
    let sec1: i8 = if body_types_static_proof() { 1 } else { -2 };                                                   // | || [A.5] PS_S1     ||
    let sec2: i8 = if body_types_self_audit().is_ok() { 1 } else { -2 };                                             // | || [A.5] PS_S2     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 { body_types_triad_gate(kind) as i8 } else { -2 };                        // | || [A.5] PS_S3     ||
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
        (BODY_TYPES_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                   // | || [A.5] PS_B1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_BE     ||
    BodyTypesProofSheet {                                                                                            // | || [A.5] PS_LIT    ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_L1     ||
        sec1_verify: sec1, sec2_validate: sec2,                                                                      // | || [A.5] PS_L1B    ||
        sec3_triad: sec3, sec4_emerge: sec4, validity, soundness, t4_verdict: t4, reserved: 0,                       // | || [A.5] PS_L2     ||
    }                                                                                                              // ==| || [A.5] PS_RET    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms the Block 3 profile schema and fault buckets stay crisp before scan runs.     : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pins 12B/16B POD sizes, 6 `DIAG_BODY_0301..0306` codes & `body_types_proof_sheet`: || [A.6] INTERMED  ||
// ||   :   with 4 inline unit tests verifying dedicated, Shell, JSON, JSONC & Generic status routing.                  : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-6C (`0x01`) `rust_audit.lib` bench downward over `core`,  : || [A.6] ENGINE    ||
// ||   :   `error` & `metadata` releasing leaf baton `0x01` cleanly into `body::scan` & `body/mod.rs`.                 : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.lib | archetype=rust_auditor_qa | domain=toolchain | verify=true             : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ t4_tripwires=true | four_sections=true | live_assertions=true | proof_sheet=true             : || [A.6] CONTR_2   ||
// ||   : @audit_contract+ dar_table=true | non_destructive=true | zero_heap=false | no_leak=true | audience=tri        : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ validate=true | schema_tier=standard | subsections=5 | groups=5                              : || [A.6] CONTR_4   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [PROTO] SYNTYNE | AUDIT --> CLOSING | Body Types Leaf Port                | [Z:+1] CLOSING || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | AUDIT --> CLOSING) | Z=0 INDEX ]-------------------------------+ || [C.0] INDEX     ||
// || | - [class] rust_closing.lib : Rung-6C (`0x01`) Block 3 taxonomy closing port (PLAY..WITNESS).                    | || [C.0] CLASS     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Leaf Flight & Ready: `body_types_flight_card` & `is_body_types_ready`.              | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [STD]     Rail/Diag/Tryte5   : Zero-heap `const fn` projectors over `BodyTypesFlightCard`.    | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [MIN/REQ] Joint Baton Pin    : Compile-time `BODY_TYPES_SEALED = 1` pin.                      | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Atomic Leaf Gate   : `can_commit_body_types` & `commit_body_types_baton` (`0x01`).  | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd Key : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.    | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Zero-Heap Flight Card & Readiness Probe | Z=0 EXEC ]-------------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Synthesizes 12B `BodyTypesFlightCard` from `body_types_proof_sheet` once (`1x`) & reports ready.    | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Feeds `body/mod.rs` zero-heap leaf telemetry for Rung-6C (`0x01`) without re-running checks.        | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `body_types_proof_sheet(kind)` once and projects its T4 status into 12B POD.              | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Leaf Flight Card & Readiness Probe ([MIN/REQ]) ]---------------------------------------------- | || [C.1.1] PLAY_FN ||
// || | - - [ Group C.1.1.a: `body_types_flight_card` & `is_body_types_ready` ] - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes a 12-byte [`BodyTypesFlightCard`] from [`body_types_proof_sheet`] once (`1x`).
 *
 * # Arguments
 * - `kind`: Optional [`MetadataFileKind`] passed once into [`body_types_proof_sheet`].
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`BodyTypesFlightCard`] packing `diag_count = 6`,
 * `shape_count = 3`, `rev_pin = 5`, and both CPI-/SI rails.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation with no duplicate self-audit runs; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Dedicated format kind -> `macro_cpi = +1`, `micro_si = +1` (`CLEAR:PROCEED`).
 * - Standby `None` or `Generic` -> `micro_si = 0` (`CLEAR:AWAIT`).
 * - Broken ABI caliper or self-audit -> `-2` (`[E-BODY-0306 | Tryte5 243/0xF3 Halt]`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn body_types_flight_card(kind: Option<MetadataFileKind>) -> BodyTypesFlightCard {                               // | || [C.1] FN_FC     ||
    let ps = body_types_proof_sheet(kind);                                                                           // | || [C.1] FC_PS     ||
    BodyTypesFlightCard {                                                                                            // | || [C.1] FC_LIT    ||
        diag_count: u32::from(BODY_DIAG_CODE_COUNT),                                                                 // | || [C.1] FC_L1     ||
        shape_count: 3,                                                                                              // | || [C.1] FC_L2     ||
        macro_cpi: if ps.sec1_verify > 0 && ps.sec2_validate > 0 { 1 } else { -2 },                                  // | || [C.1] FC_L3     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_L4     ||
        rev_pin: BODY_TYPES_REV as u8,                                                                               // | || [C.1] FC_L5     ||
        reserved: 0,                                                                                                 // | || [C.1] FC_L6     ||
    }                                                                                                              // ==| || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `body::types` passes its ABI caliper and taxonomy self-audit cleanly.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `true` if [`body_types_self_audit`] returns `Ok(())`, otherwise `false`.
 *
 * # Panics & Invariants
 * Zero-I/O leaf readiness gate consumed by `body::mod`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Returns `false` whenever `[E-BODY-0306 | Tryte5 243/0xF3 Halt]` triggers inside self-audit.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_body_types_ready() -> bool { body_types_self_audit().is_ok() }                                           // ==| || [C.1] FN_RDY    ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for Rung-6C `body::types` leaf readiness telemetry.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `"READY"` when [`is_body_types_ready`] holds, otherwise `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * Static label projector over [`is_body_types_ready`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * `"UNAVAILABLE"` reflects `[E-BODY-0306 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn body_types_status() -> &'static str {                                                                         // | || [C.1] FN_STS    ||
    if is_body_types_ready() { "READY" } else { "UNAVAILABLE" }                                                    // ==| || [C.1] STS_RET   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Zero-Heap Rail, Diag Tag & Tryte5 Projectors | Z=0 PROJECT ]---------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `BodyTypesFlightCard` onto Double-Rail label, DAR tag & Tryte5 sentinel byte.              | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Supplies O(1) zero-heap fault routing from `body::types` into `body/mod.rs` and `framework/`.       | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const functions inspecting `macro_cpi`, `micro_si`, `diag_count` & `rev_pin`.                       | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live Projectors ([MIN/REQ]) ]----------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Zero-Heap Const Projectors ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Dedicated Block 3 kind + 6 DAR codes verified; baton 0x01 released )                | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Standby None or Generic fallback rests cleanly at Tryte5 245 )                      | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Profile contract anomaly isolated E-BODY-0303 -> Closing <-- Audit )                | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken ABI pin or self-audit E-BODY-0306 locks leaf closed )                        | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects [`BodyTypesFlightCard`] onto its CPI-SI Double-Rail closing label.
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`BodyTypesFlightCard`] synthesized in Block 5.
 *
 * # Returns
 * Static rail label `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Pure `const fn` zero-heap matcher over `(macro_cpi, micro_si)`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `"TRIP:HALT"` aligns with `[E-BODY-0306 | Tryte5 243/0xF3 Halt]`.
 * - `"THROW:ROLLBACK"` aligns with `[E-BODY-0303 | Tryte5 251/0xFB TrapParityCrc]`.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_body_types_rail(card: &BodyTypesFlightCard) -> &'static str {                                   // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { "TRIP:HALT" }                                                    // | || [C.2] PRL_H     ||
    else if card.micro_si == -1 { "THROW:ROLLBACK" }                                                                 // | || [C.2] PRL_R     ||
    else if card.micro_si == 0 { "CLEAR:AWAIT" }                                                                     // | || [C.2] PRL_A     ||
    else { "CLEAR:PROCEED" }                                                                                       // ==| || [C.2] PRL_P     ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects [`BodyTypesFlightCard`] onto its canonical static DAR diagnostic tag string.
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`BodyTypesFlightCard`] under inspection.
 *
 * # Returns
 * `"CLEAR"`, `"E-BODY-0303"`, or `"E-BODY-0306"`.
 *
 * # Panics & Invariants
 * Pure `const fn` zero-heap diagnostic projector; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `"E-BODY-0306"` (`[E-BODY-0306 | Tryte5 243/0xF3 Halt]`): halt or `diag_count != 6`.
 * - `"E-BODY-0303"` (`[E-BODY-0303 | Tryte5 251/0xFB TrapParityCrc]`): rollback status.
 * - `"CLEAR"`: healthy proceed or await status.
 */                                                                                                                  // | || [C.2] DOC_TAG   ||
#[must_use]                                                                                                          // | || [C.2] MU_TAG    ||
pub const fn project_body_types_diag_tag(card: &BodyTypesFlightCard) -> &'static str {                               // | || [C.2] FN_TAG    ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 || card.diag_count != 6 { "E-BODY-0306" }                          // | || [C.2] TAG_1     ||
    else if card.micro_si == -1 { "E-BODY-0303" }                                                                    // | || [C.2] TAG_2     ||
    else { "CLEAR" }                                                                                               // ==| || [C.2] TAG_OK    ||
}                                                                                                                    // | || [C.2] FN_TAGE   ||
/**
 * Projects [`BodyTypesFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`BodyTypesFlightCard`] under inspection.
 *
 * # Returns
 * `243` (`Halt`), `244` (`Rollback`), `245` (`Await`), or `246` (`Proceed`).
 *
 * # Panics & Invariants
 * Pure `const fn` total mapping onto `crate::error::Tryte5Trunk` bytes; never panics.
 *
 * # Diagnostic & DAR Codes
 * Aligns leaf telemetry with Track 0 Tryte5 trunks (`243..=246`) for `[E-BODY-0301..0306]`.
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_body_types_tryte5(card: &BodyTypesFlightCard) -> u8 {                                           // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { crate::error::Tryte5Trunk::Halt.as_u8() }                        // | || [C.2] PT5_H     ||
    else if card.micro_si == -1 { crate::error::Tryte5Trunk::Rollback.as_u8() }                                      // | || [C.2] PT5_R     ||
    else if card.micro_si == 0 { crate::error::Tryte5Trunk::Await.as_u8() }                                          // | || [C.2] PT5_A     ||
    else { crate::error::Tryte5Trunk::Proceed.as_u8() }                                                            // ==| || [C.2] PT5_P     ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Compile-Time Joint Baton Seal | Z=0 RECORD ]--------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `BODY_TYPES_SEALED = 1` proving Block 3 taxonomy closure at compile time.                 | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Consumed in `const` assertions by `body::scan`, `body::verify` & `body/mod.rs`.                     | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Scalar `pub const u32 = 1` anchored alongside `BODY_TYPES_MODULE_ID` from Block 2 `O.3`.            | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Compile-Time Leaf Seal Pin ([MIN/REQ]) ]----------------------------------------------------------- | || [C.3.1] REC_PIN ||
// || | - - [ Group C.3.1.a: `BODY_TYPES_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/**
 * Earned compile-time joint baton certifying Rung-6C leaf 1 (`body::types`) closure (`1`).
 *
 * # Value & Invariants
 * Fixed at `1`; verified statically by `body::scan`, `body::verify`, and `body::mod`.
 *
 * # Diagnostic & DAR Codes
 * Drift from `1` halts downstream Block 3 leaves via `[E-BODY-0306 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const BODY_TYPES_SEALED: u32 = 1;                                                                              // ==| || [C.3] SEALED    ||
/**
 * Block 5 closing alias pinning `BODY_TYPES_MODULE_ID` for `@closing_contract` `module_id=true`.
 *
 * # Value & Invariants
 * Mirrors `BODY_TYPES_MODULE_ID`
 * (`"omnicode.track7.validator.omnicheck.auditors.framework.body.types"`).
 *
 * # Diagnostic & DAR Codes
 * Empty closing identity refuses commit with `[E-BODY-0306 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_CID   ||
pub const BODY_TYPES_CLOSING_ID: &str = BODY_TYPES_MODULE_ID;                                                      // ==| || [C.3] CLOSE_ID  ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Leaf Baton Commit Gate & @closing_contract | Z=0 COMMIT ]------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in `const fn` (`can_commit_body_types` & `commit_body_types_baton`).            | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases leaf baton `0x01` ONLY when `macro_cpi > 0`, `micro_si >= 0` & ABI pins match.             | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` checks over `BodyTypesFlightCard` returning `Result<u32, &'static str>`.            | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Baton Releaser ([STD]) ]--------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: `can_commit_body_types` & `commit_body_types_baton` ] - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release leaf baton `0x01`.
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`BodyTypesFlightCard`] under commit review.
 *
 * # Returns
 * `true` when seal, non-empty module ID, `diag_count == 6`, `shape_count == 3`,
 * `macro_cpi > 0`, `micro_si >= Await`, `rev_pin == 5`, and `reserved == 0` all hold.
 *
 * # Panics & Invariants
 * Pure `const fn` zero-heap gate enforcing fail-closed Commit Law; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal routes [`commit_body_types_baton`] onto `[E-BODY-0303 | Tryte5 251/0xFB]` or
 * `[E-BODY-0306 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_body_types(card: &BodyTypesFlightCard) -> bool {                                             // | || [C.4] FN_CAN    ||
    BODY_TYPES_SEALED == 1                                                                                           // | || [C.4] CAN_SLD   ||
        && !BODY_TYPES_MODULE_ID.is_empty()                                                                          // | || [C.4] CAN_ID    ||
        && card.diag_count == 6                                                                                      // | || [C.4] CAN_DG    ||
        && card.shape_count == 3                                                                                     // | || [C.4] CAN_SH    ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (BodyTypesStatus::Await as i8)                                                           // | || [C.4] CAN_MS    ||
        && card.rev_pin == (BODY_TYPES_REV as u8)                                                                    // | || [C.4] CAN_RV    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_body_types`] before releasing leaf baton `0x01`.
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`BodyTypesFlightCard`] validated against Commit Law.
 *
 * # Returns
 * `Ok(BODY_TYPES_BATON_BIT)` (`0x01`) when Commit Law holds cleanly.
 *
 * # Errors
 * Returns `Err("E-BODY-0306")` or `Err("E-BODY-0303")` from [`project_body_types_diag_tag`]
 * whenever [`can_commit_body_types`] returns `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate with zero heap allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal emits `[E-BODY-0303 | Tryte5 251/0xFB TrapParityCrc]` or
 * `[E-BODY-0306 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_body_types_baton(card: &BodyTypesFlightCard) -> Result<u32, &'static str> {                      // | || [C.4] FN_CMT    ||
    if !can_commit_body_types(card) { return Err(project_body_types_diag_tag(card)); }                               // | || [C.4] CMT_CHK   ||
    Ok(BODY_TYPES_BATON_BIT)                                                                                       // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to Block 1 ruler.      | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.lib | archetype=operational | lifecycle=fn_exec | flight_card=true         | || [C.4] CONTRACT  ||
// || | @closing_contract+ readiness_probe=true | module_id=true | t4_state=+1:PROCEED | t4_positions=4                 | || [C.4] CONTRACT+ ||
// || | @closing_contract+ double_rail=true | triple_rail=true | proof_bound=true | commit_mode=pass_on                 | || [C.4] CONTR_3   ||
// || | @closing_contract+ witness_states=4 | third_key=true | zero_heap=true | no_leak=true | audience=tri             | || [C.4] CONTR_4   ||
// || | @closing_contract+ schema_tier=standard | subsections=4 | groups=4                                              | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes Block 3's data schema cleanly so scan & verify speak one shared vocabulary.     : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `body_types_flight_card`, `BODY_TYPES_SEALED = 1` & `0x01` commit      : || [C.5] INTERMED  ||
// ||   :   gate linking all 6 `DIAG_BODY_0301..0306` codes directly into `body::scan` & `body::verify`.                : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Rung-6C (`0x01`) closing port bridging 12B/16B C-ABI PODs     : || [C.5] ENGINE    ||
// ||   :   into `body/mod.rs` with O(1) `BODY_TYPES_SEALED == 1` & ALGO-02 V2 3rd key witness.                         : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Dedicated Block 3 kind + 6 DAR codes pass; leaf baton 0x01 released.       : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Standby None or Generic fallback rests cleanly at 0:AWAIT.                 : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Profile contract anomaly isolated E-BODY-0303 -> Closing <-- Audit.        : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken ABI caliper or downward seal E-BODY-0306 locks leaf closed.         : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Job 28:12 (open:WEB) [C55.154[0++-0]]                                                    : || [C.5] 3RD_KEY   ||
// ||   :   "But where shall wisdom be found? Where is the place of understanding?"                                     : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
