// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Rung 6E Closing Types & DAR Codes       | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/framework/closing/types.rs                                      | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.framework.closing.types                             | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.framework                                                    | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 6E - Block 5 Closing Tier, Summary Structs & DIAG_CLOS_0501..0505 DAR Codes         | || [M.2] LAYER     ||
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
// || | @role          Define ClosingTier, ClosingSummary, C.0..C.5 Witness Models & DIAG_CLOS_0501..0505 DAR Codes     | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-6E Types Leaf)                               | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(1) Block 5 taxonomy & POD construction across all 17 file kinds & 4 grains                     | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0:MINIMAL | IDEAL=+1:STANDARD | MAX=All Track Artifacts                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: closing/mod.rs | below: error, common, core, rules, metadata | out: scan.rs, verify.rs   | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Strict downward DAG: zero upward imports into `fmt`, `languages`, `track`, or `cli`.          | || [M.6] INVAR 2   ||
// || |                3. Preserves exact `ClosingTier` & `ClosingSummary` APIs while exposing `DIAG_CLOS_0501..0505`.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Daniel 9:24                                                                                    : || [Z:-1] KJV (0)  ||
// ||   :   "Seventy weeks are determined upon thy people and upon thy holy city, to finish the transgression, and to   : || [Z:-1] KJV_TXT  ||
// ||   :    make an end of sins... and to seal up the vision and prophecy..."                                          : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web John 5:36                                                                                      : || [Z:-1] WEB (+1) ||
// ||   :   "But the testimony which I have is greater than that of John, for the works which the Father gave me to     : || [Z:-1] WEB_TXT  ||
// ||   :    accomplish, the very works that I do, testify about me..."                                                 : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C90.142[0+-+0]] (Daniel 9:24) | [C108.2[----+]] (John 5:36) dual-witness coordinates          : || [Z:-1] ANCHOR   ||
// ||   : @principle     Finished works bear truthful testimony through Block 5 closing types and DAR exit verdicts     : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:2d7ca44856252ff97313fbeb:73da4d021e6eeb9980edd2c52f0be71a22086c40c5007a3c      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Defines clear Closing grades so every file ends with an honest readiness seal, clear : || [M.8] HUMAN     ||
// ||   :     stop conditions, and a verified witness record.                                                           : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Houses `ClosingTier`, `ClosingSummary`, `DIAG_CLOS_0501..0505` & 12B/16B PODs  : || [M.8] INTERMED  ||
// ||   :     cleanly apart from Block 5 scanning (`scan.rs`) and policy verification (`verify.rs`).                    : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Rung-6E (`0x01`) types leaf enforcing Z:+1 Closing witness & commit   : || [M.8] ENGINE    ||
// ||   :     taxonomy across Option A, Open-Border, Pure JSON, and Generic files with zero external dependencies.      : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Block 5 ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.           : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Closing Types, Profile & DAR      | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Rustdoc | O.2 Imports | O.3 Pins | O.4 Profile & PODs | O.5 Model | O.6 Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Block 5 Taxonomy Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Rung-6E (`0x01`) Block 5 Closing profile, assessment & `DIAG_CLOS_0501..0506`.    | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc      : Closed `/*! ... */` docs mapping `DIAG_CLOS_0501..0506` & 4 grains.  | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Imports    : Strictly below (`error`, `core`, `metadata..audit`, `rules`).        | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable Pins      : Rev 5, baton `0x01`, `CLOSING_AUDITOR_ID` & `CLOSING_DIAG_COUNT=6`.  | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Profile & PODs      : `ClosingContractProfile`, `ClosingAssessment`, 12B & 16B PODs.       | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module-Level Multi-Line Rustdoc Header | Z=0 THRESHOLD ]-----------------------------------------------+ || [O.1] DOC_STD   ||
// || | DOC: WHAT - Documents Rung-6E (`0x01`) Block 5 Closing contract profile, assessment & `DIAG_CLOS_0501..0506`.   | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Block 5 data models cleanly isolated from multi-grain scanning (`scan`) & verification.       | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A multi-line `/*! ... */` window (`<= 96` interior cols, zero rail pollution).        | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_HDR ||
// || | - - [ Group O.1.1.a: Tri-Audience Closing Types Overview & DAR Diagnostic Map ] - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Rung-6E (`0x01`) Block 5 Closing contract profile, assessment structs & `DIAG_CLOS_0501..0506`.
 *
 * # Diagnostic & DAR Codes (Re-Exported from Rung 1 `crate::error`)
 * - `[E-CLOS-0501 | Tryte5 244/0xF4 Rollback]`: Missing Block 5 Closing banner or JSON key.
 * - `[E-CLOS-0502 | Tryte5 249/0xF9 TrapBounds]`: Block 5 port/open-border/JSON comment drift.
 * - `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]`: `@closing_contract` honesty contradiction.
 * - `[E-CLOS-0504 | Tryte5 244/0xF4 Rollback]`: Block 1..4 leakage or Commit Law violation.
 * - `[E-CLOS-0505 | Tryte5 244/0xF4 Rollback]`: Unknown or conflicting Block 5 class/subclass.
 * - `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`: Block 5 capsule self-audit or commit law tripwire.
 *
 * # For Everyday Builders & Non-Programmers
 * Holds the structured closing dock profile for Block 5 so every file ends with clear stop
 * states, honest readiness gates, and verified witness lines.
 *
 * # For Systems Programmers & Crate Architects
 * Rung-6E (`0x01`) pure data leaf strictly downward over `error`, `core`, `metadata`, `opening`,
 * `body`, and `audit` with fixed 12B FlightCard and 16B ProofSheet `#[repr(C)]` PODs.
 */                                                                                                                  // | || [O.1] DOC_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward-DAG Import Firewall | Z=0 FIREWALL ]----------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits std `BTreeMap`/`BTreeSet` plus downward `core`, `error`, and `metadata..audit` seals.        | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves strict downward DAG (`Rungs 1..6D -> closing::types -> scan -> verify`).                  | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports plus re-export of canonical `DIAG_CLOS_0501..0506` from Rung 1 `error`.      | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library & Sealed Downward Imports ([MIN/REQ]) ]------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Core, Error & Lower Capsule Downward Seams ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::collections::{BTreeMap, BTreeSet};                                                                          // | || [O.2] USE_MAP   ||
use crate::auditors::framework::audit::AUDIT_SEALED;                                                                 // | || [O.2] USE_AUD   ||
use crate::auditors::framework::body::BODY_SEALED;                                                                   // | || [O.2] USE_BDY   ||
use crate::auditors::framework::metadata::{METADATA_SEALED, MetadataFileKind};                                       // | || [O.2] USE_META  ||
use crate::auditors::framework::opening::OPENING_SEALED;                                                             // | || [O.2] USE_OPN   ||
use crate::core::{CORE_SEALED, ClosingTier, GroupCoord, SubsectionCoord};                                            // | || [O.2] USE_CORE  ||
pub use crate::error::{                                                                                              // | || [O.2] USE_ERR0  ||
    DIAG_CLOS_BANNER_MISSING, DIAG_CLOS_CLASS_CONFLICT, DIAG_CLOS_CONTRACT_DRIFT,                                    // | || [O.2] USE_ERR1  ||
    DIAG_CLOS_GEOMETRY_DRIFT, DIAG_CLOS_LEAK_OR_COMMIT, DIAG_CLOS_SELF_AUDIT_HALT,                                   // | || [O.2] USE_ERR2  ||
};                                                                                                                 // ==| || [O.2] USE_ERRE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Baton & Auditor Identity Pins | Z=0 PINS ]-----------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x01`, `CLOSING_AUDITOR_ID`, module ID & diagnostic count (`6`).           | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors compile-time calipers in Block 4 `A.1` and O(1) baton rollup inside `closing/mod.rs`.       | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Public immutable scalars and string identifiers verified statically in Block 4 `A.1`.               | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Interface Revision, Baton Bit & Identity Constants ([MIN/REQ]) ]----------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Closing Types Identity, Rev 5, Baton `0x01` & Code Count ] - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/**
 * Canonical module identifier registered inside `ACTIVE_AUDITORS` for Block 5 Closing.
 *
 * # Value & Invariants
 * Fixed ASCII path `"omnicode.track7.validator.omnicheck.auditors.closing"`, matching
 * `closing/mod.rs` Block 1 `@id` and verified non-empty in `closing_types_static_proof`.
 *
 * # Diagnostic & DAR Codes
 * Empty or drifted ID trips `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_AID   ||
pub const CLOSING_AUDITOR_ID: &str = "omnicode.track7.validator.omnicheck.auditors.closing";                       // ==| || [PIN] AUD_ID    ||
/**
 * Canonical dot-separated leaf identifier matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Fixed ASCII path `"omnicode.track7.validator.omnicheck.auditors.framework.closing.types"`,
 * re-exported as Block 5 `C.3` `CLOSING_TYPES_CLOSING_ID`.
 *
 * # Diagnostic & DAR Codes
 * Missing or empty ID fails Commit Law under `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_MOD   ||
pub const CLOSING_TYPES_MODULE_ID: &str =                                                                            // | || [O.3] MOD_0     ||
    "omnicode.track7.validator.omnicheck.auditors.framework.closing.types";                                        // ==| || [PIN] MOD_ID    ||
/**
 * Interface revision pin for `closing::types` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed scalar `5`, locked statically in Block 4 `A.1` calipers and packed into
 * [`ClosingTypesFlightCard::rev_pin`].
 *
 * # Diagnostic & DAR Codes
 * Revision drift fails `closing_types_static_proof` under `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const CLOSING_TYPES_REV: u32 = 5;                                                                              // ==| || [PIN] REV=5     ||
/**
 * Intra-capsule leaf baton bit owned by `closing::types` (`0x01`).
 *
 * # Value & Invariants
 * Disjoint bit `0x01` inside Block 5 `CLOSING_FULL_MASK` (`0x01 | 0x02 | 0x04 == 0x07`),
 * packed into high 16 bits of [`ClosingTypesProofSheet::earned_baton`].
 *
 * # Diagnostic & DAR Codes
 * Released strictly by `commit_closing_types_baton`; refused under
 * `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]` or `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const CLOSING_TYPES_BATON_BIT: u32 = 0x01;                                                                     // ==| || [PIN] BIT=0x01  ||
/**
 * Count of canonical `DIAG_CLOS_0501..0506` diagnostic presets registered in `crate::error`.
 *
 * # Value & Invariants
 * Fixed scalar `6`, pinned statically in Block 4 `A.1` alongside every `DIAG_CLOS_*` subcode.
 *
 * # Diagnostic & DAR Codes
 * Mismatch with `ClosingTypesFlightCard::diag_count` trips `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_CNT   ||
pub const CLOSING_DIAG_CODE_COUNT: u8 = 6;                                                                         // ==| || [PIN] DIAGS=6   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Closing Contract Profile, Assessment & 12B/16B Proof PODs | Z=0 ONTOLOGY ]-----------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `ClosingContractProfile`, `ClosingAssessment`, `ClosingTypesStatus`, 12B & 16B PODs.        | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Decouples Block 5 closing taxonomy across all 4 grains from scanning (`scan`) and grading.          | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Plain Rust structs plus fixed-size `#[repr(C)]` PODs verified statically in Block 4 `A.1`.          | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Closing Contract Profile, Assessment & Quad-State PODs ([MIN/REQ]) ]------------------------------- | || [O.4.1] STRUCTS ||
// || | - - [ Group O.4.1.a: `ClosingContractProfile`, `ClosingAssessment`, Status, 12B & 16B PODs ] - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Deterministic Block 5 vector extracted from `C.0..C.N` output ports, `T4` switch positions,
 * profiles, Shell/JSON/JSONC closing gates, and 3rd-key witnesses for `@closing_contract`.
 *
 * # Fields
 * Tracks declared contract key-values, `C.0..C.N` rooms, `Z` relief markers, quad-state `T4`
 * positions, Cargo/TOML closing tables, reverse-walk rails, Proof Sheet binding, witness states,
 * C/C++/Rust/Go/Shell/JSON/JSONC signals, geometry faults, and honesty contradictions.
 *
 * # Invariants
 * `Default` initializes a zero-fault, zero-leak empty profile; populated strictly by
 * `closing::scan` and consumed read-only by `closing::verify`.
 *
 * # Diagnostic & DAR Codes
 * - `frame_geometry_errors` -> `[E-CLOS-0502 | Tryte5 249/0xF9 TrapBounds]`.
 * - `contradictions` -> `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]` or `[E-CLOS-0505]`.
 * - `has_block_leakage` -> `[E-CLOS-0504 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [O.4] DOC_CCP   ||
#[derive(Debug, Clone, Default, PartialEq, Eq)]                                                                      // | || [O.4] CCP_DRV   ||
pub struct ClosingContractProfile {                                                                                  // | || [O.4] CCP_DEF   ||
    /**
     * Declared `@closing_contract` or JSON `"closing_contract"` key-value promises (lowercased).
     */                                                                                                              // | || [O.4] CCP_D01   ||
    pub declared_contract: BTreeMap<String, String>,                                                                 // | || [O.4] CCP_F01   ||
    /**
     * Detected `C.1..C.N` closing room declarations inside Block 5 (`C.<N>`).
     */                                                                                                              // | || [O.4] CCP_D02   ||
    pub rooms_found: Vec<String>,                                                                                    // | || [O.4] CCP_F02   ||
    /**
     * Numeric `C.1..C.N` chamber indices in declaration order (`1..=N`).
     */                                                                                                              // | || [O.4] CCP_D03   ||
    pub room_numbers: Vec<usize>,                                                                                    // | || [O.4] CCP_F03   ||
    /**
     * Chamber indices listed inside the `C.0` Closing Index box.
     */                                                                                                              // | || [O.4] CCP_D04   ||
    pub closing_index_rooms: Vec<usize>,                                                                             // | || [O.4] CCP_F04   ||
    /**
     * Detected `Z=+1`, `Z=0`, `Z=-1` structural relief markers inside Block 5.
     */                                                                                                              // | || [O.4] CCP_D05   ||
    pub z_markers_found: Vec<String>,                                                                                // | || [O.4] CCP_F05   ||
    /**
     * Detected quad-state `T4` switch roles (`proceed`, `await`, `rollback`, `halt`).
     */                                                                                                              // | || [O.4] CCP_D06   ||
    pub observed_t4_positions: BTreeSet<&'static str>,                                                               // | || [O.4] CCP_F06   ||
    /**
     * True when a `BLOCK 5:` banner line or JSON `"block_5_closing"` root key exists.
     */                                                                                                              // | || [O.4] CCP_D07   ||
    pub has_block5_banner: bool,                                                                                     // | || [O.4] CCP_F07   ||
    /**
     * True when Block 5 opens a Sovereign Closing Frame (`143`/`140`) or Open-Border (`100`).
     */                                                                                                              // | || [O.4] CCP_D08   ||
    pub has_140_frame: bool,                                                                                         // | || [O.4] CCP_F08   ||
    /**
     * Detected width of the Block 5 Closing Frame (`143`, `140`, `100`, or `0`).
     */                                                                                                              // | || [O.4] CCP_D09   ||
    pub detected_vault_cols: usize,                                                                                  // | || [O.4] CCP_F09   ||
    /**
     * True when the file declares `@archetype ... skeleton` or `@closing_skeleton`.
     */                                                                                                              // | || [O.4] CCP_D10   ||
    pub has_skeleton_marker: bool,                                                                                   // | || [O.4] CCP_F10   ||
    /**
     * True when unframed Block 5 contains legacy Rev 5 directives/sections/code.
     */                                                                                                              // | || [O.4] CCP_D11   ||
    pub has_legacy_active_code: bool,                                                                                // | || [O.4] CCP_F11   ||
    /**
     * True when Block 5 explicitly marks an optional chamber as `[OMITTED]` / `[RESERVED]`.
     */                                                                                                              // | || [O.4] CCP_D12   ||
    pub has_omitted_marker: bool,                                                                                    // | || [O.4] CCP_F12   ||
    /**
     * True when Block 5 declares `C.0` (`Closing Index`) or JSON `"c0_closing_ledger"`.
     */                                                                                                              // | || [O.4] CCP_D13   ||
    pub has_closing_map: bool,                                                                                       // | || [O.4] CCP_F13   ||
    /**
     * True when Block 5 contains non-empty rooms or active output code.
     */                                                                                                              // | || [O.4] CCP_D14   ||
    pub has_content: bool,                                                                                           // | || [O.4] CCP_F14   ||
    /**
     * True when Block 5 flow markers (`AUDIT`, `CLOSING`, `T4`, `-->`) appear.
     */                                                                                                              // | || [O.4] CCP_D15   ||
    pub has_flow_gate: bool,                                                                                         // | || [O.4] CCP_F15   ||
    /**
     * True when dual-audience Block 5 WHY rationale appears (`Everyday` + `Systems`).
     */                                                                                                              // | || [O.4] CCP_D16   ||
    pub has_dual_audience: bool,                                                                                     // | || [O.4] CCP_F16   ||
    /**
     * True when tri-audience (`Everyday` + `Intermediate` + `Senior/Systems/CPI-SI`) appears.
     */                                                                                                              // | || [O.4] CCP_D17   ||
    pub has_tri_audience: bool,                                                                                      // | || [O.4] CCP_F17   ||
    /**
     * True when upstream Block 1-4 tables or build defs leaked into Block 5.
     */                                                                                                              // | || [O.4] CCP_D18   ||
    pub has_block_leakage: bool,                                                                                     // | || [O.4] CCP_F18   ||
    /**
     * True when `[profile.dev]` or `[[profile.dev]]` is declared in Block 5.
     */                                                                                                              // | || [O.4] CCP_D19   ||
    pub has_profile_dev: bool,                                                                                       // | || [O.4] CCP_F19   ||
    /**
     * True when `[profile.release]` or `[[profile.release]]` appears in Block 5.
     */                                                                                                              // | || [O.4] CCP_D20   ||
    pub has_profile_release: bool,                                                                                   // | || [O.4] CCP_F20   ||
    /**
     * True when `[profile.bench]` or `[[profile.bench]]` appears in Block 5.
     */                                                                                                              // | || [O.4] CCP_D21   ||
    pub has_profile_bench: bool,                                                                                     // | || [O.4] CCP_F21   ||
    /**
     * True when a `[closing]` or `[closing.*]` TOML table appears in Block 5.
     */                                                                                                              // | || [O.4] CCP_D22   ||
    pub has_closing_table: bool,                                                                                     // | || [O.4] CCP_F22   ||
    /**
     * True when `[package.metadata.closing]` or `[package.metadata.closing.*]` appears.
     */                                                                                                              // | || [O.4] CCP_D23   ||
    pub has_pkg_closing_table: bool,                                                                                 // | || [O.4] CCP_F23   ||
    /**
     * True when a Cargo `[term]` table appears in Block 5.
     */                                                                                                              // | || [O.4] CCP_D24   ||
    pub has_cargo_term_table: bool,                                                                                  // | || [O.4] CCP_F24   ||
    /**
     * True when Double-Rail reverse walk evidence (`double_rail`/`reverse_walk`/`<--`) appears.
     */                                                                                                              // | || [O.4] CCP_D25   ||
    pub has_double_rail_reverse_walk: bool,                                                                          // | || [O.4] CCP_F25   ||
    /**
     * True when Triple-Rail reverse walk evidence (`triple_rail`/`<--Body`) appears.
     */                                                                                                              // | || [O.4] CCP_D26   ||
    pub has_triple_rail_reverse_walk: bool,                                                                          // | || [O.4] CCP_F26   ||
    /**
     * True when Block 5 explicitly binds to Block 4 Proof Sheet (`proof_sheet` / `[PROOF]`).
     */                                                                                                              // | || [O.4] CCP_D27   ||
    pub has_proof_sheet_binding: bool,                                                                               // | || [O.4] CCP_F27   ||
    /**
     * Observed `t4_verdict` from Block 4 Proof Sheet (`lines[..b5_idx]`) when present.
     */                                                                                                              // | || [O.4] CCP_D28   ||
    pub block4_t4_verdict: Option<String>,                                                                           // | || [O.4] CCP_F28   ||
    /**
     * Observed C.5 state witness identifiers (`proceed`, `await`, `rollback`, `halt`).
     */                                                                                                              // | || [O.4] CCP_D29   ||
    pub observed_witness_states: BTreeSet<&'static str>,                                                             // | || [O.4] CCP_F29   ||
    /**
     * Count of downstream consumers in `baton_consumers` when declared.
     */                                                                                                              // | || [O.4] CCP_D30   ||
    pub observed_baton_consumers: Option<usize>,                                                                     // | || [O.4] CCP_F30   ||
    /**
     * Observed `t4_state` string value when declared inside Block 5.
     */                                                                                                              // | || [O.4] CCP_D31   ||
    pub observed_t4_state: Option<String>,                                                                           // | || [O.4] CCP_F31   ||
    /**
     * Observed `role` scalar inside `[closing.handoff]` or `[package.metadata.closing]`.
     */                                                                                                              // | || [O.4] CCP_D32   ||
    pub observed_closing_role: Option<String>,                                                                       // | || [O.4] CCP_F32   ||
    /**
     * True when Block 5 carries legacy `@scripture_web_echo` / `[SCRIPTURE:WEB:ECHO]`.
     */                                                                                                              // | || [O.4] CCP_D33   ||
    pub has_web_echo: bool,                                                                                          // | || [O.4] CCP_F33   ||
    /**
     * True when Block 5 carries triadic V2 `@scripture_third_key` / `[SCRIPTURE:THIRD:KEY]`.
     */                                                                                                              // | || [O.4] CCP_D34   ||
    pub has_third_key: bool,                                                                                         // | || [O.4] CCP_F34   ||
    /**
     * True when active C Block 5 defines an `OMNI_` or `OMNICODE_` seal macro.
     */                                                                                                              // | || [O.4] CCP_D35   ||
    pub observed_c_seal_macro: bool,                                                                                 // | || [O.4] CCP_F35   ||
    /**
     * True when active C Block 5 closes a header guard (`#endif`).
     */                                                                                                              // | || [O.4] CCP_D36   ||
    pub observed_c_guard_close: bool,                                                                                // | || [O.4] CCP_F36   ||
    /**
     * True when active C Block 5 closes `extern "C"` (`#ifdef __cplusplus` + `}`).
     */                                                                                                              // | || [O.4] CCP_D37   ||
    pub observed_c_extern_c_close: bool,                                                                             // | || [O.4] CCP_F37   ||
    /**
     * True when active C/C++ Block 5 exposes `is_ready()` / `*_is_ready()`.
     */                                                                                                              // | || [O.4] CCP_D38   ||
    pub observed_c_readiness_probe: bool,                                                                            // | || [O.4] CCP_F38   ||
    /**
     * True when Block 5 synthesizes or declares a live Flight Card (`*_flight_card`).
     */                                                                                                              // | || [O.4] CCP_D39   ||
    pub observed_flight_card: bool,                                                                                  // | || [O.4] CCP_F39   ||
    /**
     * True when active C++ Block 5 closes an outer Block 2 namespace (`}` > `{`).
     */                                                                                                              // | || [O.4] CCP_D40   ||
    pub observed_cpp_namespace_close: bool,                                                                          // | || [O.4] CCP_F40   ||
    /**
     * True when active C++ Block 5 defines a `constexpr` module/unit ID constant.
     */                                                                                                              // | || [O.4] CCP_D41   ||
    pub observed_cpp_module_id: bool,                                                                                // | || [O.4] CCP_F41   ||
    /**
     * True when active C Block 5 uses raw `NULL` instead of `OMNI_NULL`.
     */                                                                                                              // | || [O.4] CCP_D42   ||
    pub observed_c_raw_null: bool,                                                                                   // | || [O.4] CCP_F42   ||
    /**
     * True when active C++ Block 5 uses forbidden exceptions or RTTI tokens.
     */                                                                                                              // | || [O.4] CCP_D43   ||
    pub observed_cpp_exception_or_rtti: bool,                                                                        // | || [O.4] CCP_F43   ||
    /**
     * Count of Option A `143`-col lines ending with an empty right-rail gutter.
     */                                                                                                              // | || [O.4] CCP_D44   ||
    pub blank_gutter_lines: usize,                                                                                   // | || [O.4] CCP_F44   ||
    /**
     * True when Block 5 uses legacy detached `+ - [ DOC:` sub-boxes.
     */                                                                                                              // | || [O.4] CCP_D45   ||
    pub has_detached_doc_box: bool,                                                                                  // | || [O.4] CCP_F45   ||
    /**
     * True when Block 5 working chambers carry welded `DOC: WHAT/WHY/HOW` lines.
     */                                                                                                              // | || [O.4] CCP_D46   ||
    pub has_room_doc: bool,                                                                                          // | || [O.4] CCP_F46   ||
    /**
     * Count of `---[ C.x.y:` sub-room dividers observed inside Block 5.
     */                                                                                                              // | || [O.4] CCP_D47   ||
    pub subroom_count: usize,                                                                                        // | || [O.4] CCP_F47   ||
    /**
     * Extracted 3-level `Subsection` coordinates (`---[ C.y.z: ... ]---`) inside Block 5.
     */                                                                                                              // | || [O.4] CCP_D48   ||
    pub subsections_found: Vec<SubsectionCoord>,                                                                     // | || [O.4] CCP_F48   ||
    /**
     * Extracted 4-level `Group` coordinates (`- - [ Group C.y.z.<g>: ... ] - -`) inside Block 5.
     */                                                                                                              // | || [O.4] CCP_D49   ||
    pub groups_found: Vec<GroupCoord>,                                                                               // | || [O.4] CCP_F49   ||
    /**
     * True when forbidden heap allocator calls appear in active Block 5 code.
     */                                                                                                              // | || [O.4] CCP_D50   ||
    pub observed_has_heap_alloc: bool,                                                                               // | || [O.4] CCP_F50   ||
    /**
     * True when active Rust Block 5 exposes `is_*_ready()` and `*_status()`.
     */                                                                                                              // | || [O.4] CCP_D51   ||
    pub observed_rust_readiness_probe: bool,                                                                         // | || [O.4] CCP_F51   ||
    /**
     * True when active Rust Block 5 declares a `pub const *_MODULE_ID` / `*_ID`.
     */                                                                                                              // | || [O.4] CCP_D52   ||
    pub observed_rust_module_id: bool,                                                                               // | || [O.4] CCP_F52   ||
    /**
     * True when active Go Block 5 exposes `Is*Ready()` and `*Status*()`.
     */                                                                                                              // | || [O.4] CCP_D53   ||
    pub observed_go_readiness_probe: bool,                                                                           // | || [O.4] CCP_F53   ||
    /**
     * True when active Go Block 5 declares a `const *ModuleID` / `*_ID`.
     */                                                                                                              // | || [O.4] CCP_D54   ||
    pub observed_go_module_id: bool,                                                                                 // | || [O.4] CCP_F54   ||
    /**
     * Hard geometry faults observed inside a declared Closing Frame or JSON/JSONC.
     */                                                                                                              // | || [O.4] CCP_D55   ||
    pub frame_geometry_errors: Vec<(usize, String)>,                                                                 // | || [O.4] CCP_F55   ||
    /**
     * Direct contradictions between `@closing_contract` and live Block 5 code.
     */                                                                                                              // | || [O.4] CCP_D56   ||
    pub contradictions: Vec<String>,                                                                                 // | || [O.4] CCP_F56   ||
    /**
     * True when Block 5 uses modern `100`-col tagged open-border ceilings/floors.
     */                                                                                                              // | || [O.4] CCP_D57   ||
    pub is_open_border_doc: bool,                                                                                    // | || [O.4] CCP_F57   ||
    /**
     * True when Block 5 was extracted from a pure RFC-8259 `"block_5_closing"` JSON object.
     */                                                                                                              // | || [O.4] CCP_D58   ||
    pub is_structured_json: bool,                                                                                    // | || [O.4] CCP_F58   ||
    /**
     * True when Block 5 uses inside-root `100`-col `//` open-border JSONC beams.
     */                                                                                                              // | || [O.4] CCP_D59   ||
    pub observed_jsonc_open_border: bool,                                                                            // | || [O.4] CCP_F59   ||
    /**
     * True when active Shell Block 5 defines a `*_is_ready()` readiness gate.
     */                                                                                                              // | || [O.4] CCP_D60   ||
    pub observed_shell_readiness_probe: bool,                                                                        // | || [O.4] CCP_F60   ||
    /**
     * True when active Shell Block 5 hosts `main`, `runner_main`, or `exec` dispatch.
     */                                                                                                              // | || [O.4] CCP_D61   ||
    pub observed_shell_main_or_exec: bool,                                                                           // | || [O.4] CCP_F61   ||
}                                                                                                                    // | || [O.4] CCP_END   ||
/**
 * Complete quad-state Block 5 Closing assessment outcome for a single audited file.
 *
 * # Fields
 * - `tier`: final [`ClosingTier`] (`Standard`, `Minimal`, `AlignedOutdated`, `Misaligned`).
 * - `profile`: extracted [`ClosingContractProfile`] truth vector.
 * - `gaps`: itemized non-blocking upgrade debt descriptions (`empty` when `Standard`).
 *
 * # Invariants
 * `is_standard()` requires both `tier == ClosingTier::Standard` and `gaps.is_empty()`.
 *
 * # Diagnostic & DAR Codes
 * `ClosingTier::Misaligned` corresponds to one or more `[E-CLOS-0501..0505]` DAR tickets
 * pushed onto `CheckReport`.
 */                                                                                                                  // | || [O.4] DOC_CA    ||
#[derive(Debug, Clone)]                                                                                              // | || [O.4] CA_DRV    ||
pub struct ClosingAssessment {                                                                                       // | || [O.4] CA_DEF    ||
    /**
     * Final quad-state classification (`Standard`, `Minimal`, `AlignedOutdated`, `Misaligned`).
     */                                                                                                              // | || [O.4] CA_D1     ||
    pub tier: ClosingTier,                                                                                           // | || [O.4] CA_F1     ||
    /**
     * Extracted Block 5 output rooms, `T4` positions, and contract honesty profile.
     */                                                                                                              // | || [O.4] CA_D2     ||
    pub profile: ClosingContractProfile,                                                                             // | || [O.4] CA_F2     ||
    /**
     * Itemized upgrade debt gaps when `tier != Standard`.
     */                                                                                                              // | || [O.4] CA_D3     ||
    pub gaps: Vec<String>,                                                                                           // | || [O.4] CA_F3     ||
}                                                                                                                    // | || [O.4] CA_END    ||
/**
 * Quad-state T4 outcome for `closing::types` taxonomy evaluation (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: dedicated Block 5 format kind maps deterministically.
 * - `Await (0)`: `Generic` fallback or standby `None` probe resting cleanly.
 * - `Rollback (-1)`: Block 5 contract or witness taxonomy anomaly.
 * - `Halt (-2)`: Rung-3/6D interlock or self-audit trip.
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` single-byte scalar matching Track 0 T4 ordering (`1, 0, -1, -2`).
 *
 * # Invariants
 * Non-negative values (`>= 0`) satisfy Commit Law; negative values refuse leaf baton `0x01`.
 *
 * # Diagnostic & DAR Codes
 * - `Proceed (+1)` -> `[Tryte5 246/0xF6 Proceed]` (`CLEAR`).
 * - `Await (0)` -> `[Tryte5 245/0xF5 Await]` (`CLEAR`).
 * - `Rollback (-1)` -> `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]`.
 * - `Halt (-2)` -> `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum ClosingTypesStatus {                                                                                        // | || [O.4] ST_DEF    ||
    /**
     * Block 5 profile schema and DAR taxonomy verified cleanly (`+1:PROCEED`).
     */                                                                                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Generic fallback or standby probe resting cleanly (`0:AWAIT`).
     */                                                                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Block 5 contract or taxonomy anomaly caught (`-1:ROLLBACK`).
     */                                                                                                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Lower-rung interlock or self-audit failure stops closed (`NULL:HALT`).
     */                                                                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding `closing::types` Flight Card POD emitted in Block 5.
 *
 * # Fields
 * - `diag_count`: active `DIAG_CLOS_*` preset count (`6`).
 * - `witness_slots`: canonical quad-state witness slot count (`4`: proceed..halt).
 * - `macro_cpi`: Macro CPI- ground clarity (`+1` clear, `-2` trip).
 * - `micro_si`: Micro -SI verdict (`+1/0/-1/-2`).
 * - `rev_pin`: pinned interface revision (`5`).
 * - `reserved`: explicit zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact `12` bytes, alignment `4`, zero hidden padding (pinned in Block 4 `A.1`).
 *
 * # Invariants
 * `can_commit_closing_types` requires `diag_count == 6`, `rev_pin == 5`, `macro_cpi > 0`,
 * `micro_si >= 0`, and `reserved == 0`.
 *
 * # Diagnostic & DAR Codes
 * Projected via `project_closing_types_diag_tag` onto `"E-CLOS-0506"`, `"E-CLOS-0503"`,
 * or `"CLEAR"`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct ClosingTypesFlightCard {                                                                                  // | || [O.4] FC_DEF    ||
    /**
     * Active `DIAG_CLOS_*` preset count (`6`).
     */                                                                                                              // | || [O.4] FC_D1     ||
    pub diag_count: u32,                                                                                             // | || [POD] DIAGS     ||
    /**
     * Canonical quad-state witness slot count (`4`: proceed..halt).
     */                                                                                                              // | || [O.4] FC_D2     ||
    pub witness_slots: u32,                                                                                          // | || [POD] WITS      ||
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
 * Fixed 16-byte `#[repr(C)]` zero-padding `closing::types` Proof Sheet POD synthesized in `A.5`.
 *
 * # Fields
 * - `earned_baton`: packs `CLOSING_TYPES_BATON_BIT` (`0x01`) in high 16 bits when valid, else `0`.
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
 * Interlocks downward on `CORE_SEALED..AUDIT_SEALED`; `earned_baton` is non-zero strictly
 * when `validity > 0` and `t4_verdict >= 0`.
 *
 * # Diagnostic & DAR Codes
 * - `escalation_code == 503`: `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]`.
 * - `escalation_code == 506`: `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct ClosingTypesProofSheet {                                                                                  // | || [O.4] PS_DEF    ||
    /**
     * Earned baton word (`CLOSING_TYPES_BATON_BIT = 0x01` in high 16 bits, else `0`).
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
// ||   : For Everyday Builders: Gives every file's Block 5 shipping dock one clear schema before grading runs.         : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Separates `ClosingContractProfile`, `ClosingAssessment`, `DIAG_CLOS_0501..0506`  : || [O.5] INTERMED  ||
// ||   :   & 12B/16B PODs cleanly from Block 5 scanning (`scan.rs`) and policy verification (`verify.rs`).             : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-6E (`0x01`) pure data leaf downward over `core`, `error` &         : || [O.5] ENGINE    ||
// ||   :   `metadata..audit` with zero upward dependencies and exact 12B/16B `#[repr(C)]` C-ABI proof telemetry.       : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Closing Profile Queries & Evaluator       | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Profile Queries | [B.2] Assessment Queries | [B.3] Eval | [B.4] WHY/Contract  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Closing Types Map (class=rust_body.lib | B.1..B.3 -> B.4 | BODY --> AUDIT) ]----------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Profile Queries    : `has_hard_scan_faults`, `has_complete_contract` & `declared_class`.     | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Assessment Queries : `is_passing_tier` & `is_standard` predicates on `ClosingAssessment`.    | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Types Evaluator    : `eval_closing_types_status` mapping file kinds onto T4 states.          | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Aud WHY & Gate : Strict zero-`#[test]` Body boundary + `@body_contract`.                 | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] ClosingContractProfile Inspection Queries | Z=0 QUERIES ]-------------------------------------+ || [B.1] PROFILE   ||
// || | DOC: WHAT - Exposes pure read-only predicates over `ClosingContractProfile` for scanner, verifier & tests.      | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates duplicated fault/leak checks across `closing::scan`, `closing::verify` & `framework`.    | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Non-mutating `&self` methods (`zero_unsafe`, zero I/O) with full multi-line docstrings.             | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Fault, Contract & Class Queries on `ClosingContractProfile` ([MIN/REQ]) ]-------------------------- | || [B.1.1] QUERIES ||
// || | - - [ Group B.1.1.a: `has_hard_scan_faults`, `has_complete_contract` & `declared_class` ] - - - - - - - - - -   | || [GRP] B.1.1.a   ||
impl ClosingContractProfile {                                                                                        // | || [B.1] IMP_CCP   ||
    /**
     * Returns `true` when extraction recorded any Block 5 geometry fault, Block 1..4 leakage,
     * C++ exception/RTTI violation, or `@closing_contract` contradiction.
     *
     * # Arguments
     * - `&self`: Borrowed [`ClosingContractProfile`] produced by `closing::scan`.
     *
     * # Returns
     * `true` if any hard scan fault vector or hazard flag is set, else `false`.
     *
     * # Panics & Invariants
     * Never panics; pure read-only predicate with zero allocation or I/O.
     *
     * # Diagnostic & DAR Codes
     * - `frame_geometry_errors` maps to `[E-CLOS-0502 | Tryte5 249/0xF9 TrapBounds]`.
     * - `contradictions` maps to `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]`.
     * - `has_block_leakage` maps to `[E-CLOS-0504 | Tryte5 244/0xF4 Rollback]`.
     */                                                                                                              // | || [B.1] DOC_HF    ||
    #[must_use]                                                                                                      // | || [B.1] MU_HF     ||
    pub fn has_hard_scan_faults(&self) -> bool {                                                                     // | || [B.1] FN_HF     ||
        !self.frame_geometry_errors.is_empty()                                                                       // | || [B.1] HF_1      ||
            || self.has_block_leakage                                                                                // | || [B.1] HF_2      ||
            || self.observed_cpp_exception_or_rtti                                                                   // | || [B.1] HF_3      ||
            || !self.contradictions.is_empty()                                                                     // ==| || [B.1] HF_RET    ||
    }                                                                                                                // | || [B.1] FN_HFE    ||
    /**
     * Returns `true` when Block 5 declared a non-empty `@closing_contract` or JSON
     * `"closing_contract"` map with zero contradictions and zero Block 1..4 leakage.
     *
     * # Arguments
     * - `&self`: Borrowed [`ClosingContractProfile`] under inspection.
     *
     * # Returns
     * `true` when contract keys exist and both `contradictions` and `has_block_leakage` are clear.
     *
     * # Panics & Invariants
     * Never panics; pure read-only check.
     *
     * # Diagnostic & DAR Codes
     * Returns `false` whenever `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]` or
     * `[E-CLOS-0504 | Tryte5 244/0xF4 Rollback]` faults exist or the contract is absent.
     */                                                                                                              // | || [B.1] DOC_CC    ||
    #[must_use]                                                                                                      // | || [B.1] MU_CC     ||
    pub fn has_complete_contract(&self) -> bool {                                                                    // | || [B.1] FN_CC     ||
        !self.declared_contract.is_empty()                                                                           // | || [B.1] CC_1      ||
            && self.contradictions.is_empty()                                                                        // | || [B.1] CC_2      ||
            && !self.has_block_leakage                                                                             // ==| || [B.1] CC_RET    ||
    }                                                                                                                // | || [B.1] FN_CCE    ||
    /**
     * Returns the lowercased `class` token declared inside `@closing_contract` or JSON
     * `"closing_contract"`, if present (e.g., `"rust_closing.lib"`, `"shell_closing.script"`).
     *
     * # Arguments
     * - `&self`: Borrowed [`ClosingContractProfile`] holding declared contract keys.
     *
     * # Returns
     * `Some(&str)` for the `"class"` key when present, otherwise `None`.
     *
     * # Panics & Invariants
     * Never panics; O(log N) lookup inside `BTreeMap`.
     *
     * # Diagnostic & DAR Codes
     * Validated downstream against `[E-CLOS-0505 | Tryte5 244/0xF4 Rollback]` for class drift.
     */                                                                                                              // | || [B.1] DOC_DC    ||
    #[must_use]                                                                                                      // | || [B.1] MU_DC     ||
    pub fn declared_class(&self) -> Option<&str> {                                                                   // | || [B.1] FN_DC     ||
        self.declared_contract.get("class").map(String::as_str)                                                    // ==| || [B.1] DC_RET    ||
    }                                                                                                                // | || [B.1] FN_DCE    ||
}                                                                                                                    // | || [B.1] IMP_CCPE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> ClosingAssessment Tier Predicates | Z=0 ASSESSMENT ]----------------------------------------+ || [B.2] ASSESS    ||
// || | DOC: WHAT - Classifies `ClosingAssessment` pass/standard status for downstream callers and `framework/mod.rs`.  | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps quad-state tier checks uniform across Block 5 verification and unified 5-Block evaluation.    | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` / `&self` predicates matching `ClosingTier` variants cleanly.                       | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Tier Passing & Standard Predicates ([MIN/REQ]) ]--------------------------------------------------- | || [B.2.1] TIERS   ||
// || | - - [ Group B.2.1.a: `is_passing_tier` & `is_standard` ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
impl ClosingAssessment {                                                                                             // | || [B.2] IMP_CA    ||
    /**
     * Returns `true` when this Block 5 assessment cleared with zero hard errors
     * (`Standard`, `Minimal`, or `AlignedOutdated`).
     *
     * # Arguments
     * - `&self`: Borrowed [`ClosingAssessment`] produced by `closing::verify`.
     *
     * # Returns
     * `true` for every tier except [`ClosingTier::Misaligned`].
     *
     * # Panics & Invariants
     * Never panics; pure zero-heap `const fn`.
     *
     * # Diagnostic & DAR Codes
     * Returns `false` strictly when `[E-CLOS-0501..0505]` hard errors forced `Misaligned`.
     */                                                                                                              // | || [B.2] DOC_PT    ||
    #[must_use]                                                                                                      // | || [B.2] MU_PT     ||
    pub const fn is_passing_tier(&self) -> bool {                                                                    // | || [B.2] FN_PT     ||
        !matches!(self.tier, ClosingTier::Misaligned)                                                              // ==| || [B.2] PT_RET    ||
    }                                                                                                                // | || [B.2] FN_PTE    ||
    /**
     * Returns `true` strictly when this file achieved full `+1:STANDARD` Block 5 compliance
     * with zero upgrade debt gaps.
     *
     * # Arguments
     * - `&self`: Borrowed [`ClosingAssessment`] produced by `closing::verify`.
     *
     * # Returns
     * `true` iff `self.tier == ClosingTier::Standard && self.gaps.is_empty()`.
     *
     * # Panics & Invariants
     * Never panics; enforces both tier and zero-gap invariants simultaneously.
     *
     * # Diagnostic & DAR Codes
     * `true` corresponds to `[Tryte5 246/0xF6 Proceed]` (`CLEAR`, zero `[E-CLOS-0501..0505]`).
     */                                                                                                              // | || [B.2] DOC_ST    ||
    #[must_use]                                                                                                      // | || [B.2] MU_ST     ||
    pub fn is_standard(&self) -> bool {                                                                              // | || [B.2] FN_ST     ||
        self.tier == ClosingTier::Standard && self.gaps.is_empty()                                                 // ==| || [B.2] ST_RET    ||
    }                                                                                                                // | || [B.2] FN_STE    ||
}                                                                                                                    // | || [B.2] IMP_CAE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Types Evaluator | Z=0 PROTOCOL SURFACE ]--------------------------------------+ || [B.3] EVAL      ||
// || | DOC: WHAT - Evaluates an optional [`MetadataFileKind`] into [`ClosingTypesStatus`] cleanly.                     | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 4 proof sheets and Block 5 projectors deterministic T4 semantics over Block 5 types.    | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - `None` or `Generic` -> `Await`, dedicated formats -> `Proceed` (`const fn`).                        | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Stack-Only Closing Types Evaluator ([STD]) ]------------------------------------------------------- | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_closing_types_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Evaluates an optional [`MetadataFileKind`] into its quad-state [`ClosingTypesStatus`].
 *
 * # Arguments
 * - `kind`: Optional [`MetadataFileKind`] to classify (`None` for standby).
 *
 * # Returns
 * [`ClosingTypesStatus::Proceed`] for dedicated format kinds and [`ClosingTypesStatus::Await`]
 * for `None` or [`MetadataFileKind::Generic`].
 *
 * # Panics & Invariants
 * Never panics; pure zero-heap `const fn`.
 *
 * # Diagnostic & DAR Codes
 * - Dedicated format kinds (`Adoc..Jsonc`) -> `ClosingTypesStatus::Proceed`
 *   (`[Tryte5 246/0xF6 Proceed]`).
 * - `None` or [`MetadataFileKind::Generic`] -> `ClosingTypesStatus::Await`
 *   (`[Tryte5 245/0xF5 Await]`).
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_closing_types_status(kind: Option<MetadataFileKind>) -> ClosingTypesStatus {                       // | || [B.3] FN_EV     ||
    match kind {                                                                                                     // | || [B.3] EV_MT     ||
        None | Some(MetadataFileKind::Generic) => ClosingTypesStatus::Await,                                         // | || [B.3] EV_AW     ||
        Some(_) => ClosingTypesStatus::Proceed,                                                                    // ==| || [B.3] EV_PR     ||
    }                                                                                                                // | || [B.3] EV_MTE    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Exposes simple pass/standard checks over every file's Block 5 shipping dock.           : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Centralizes `ClosingContractProfile` and `ClosingAssessment` query methods so    : || [B.4] INTERMED  ||
// ||   :   `closing::scan`, `closing::verify`, and `framework/mod.rs` never duplicate witness or leak checks.          : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-6E (`0x01`) `rust_body.lib` leaf (`no_leak=true`)         : || [B.4] ENGINE    ||
// ||   :   strictly downward over `core`, `error`, and `metadata..audit` with zero test leakage or upward imports.     : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true | zero_unsafe=true : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT BLOCK | [V-SPACE] +1 VERITAS | BODY --> AUDIT | Closing Types Proof & Self-Audit    | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Proofs: [A.0] Index | [A.1] VERIFY | [A.2] VALIDATE | [A.3] ASSERT | [A.4] EMERGE | [A.5] PROOF | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: AUDIT INDEX (class=rust_audit.lib | 4x4 Fractal DAR | BODY --> AUDIT) | Z=0 INDEX ]--------------------+ || [A.0] INDEX     ||
// || | - [class] rust_audit.lib  : Rung-6E (`0x01`) static ABI calipers, taxonomy self-audit & 16B Proof Sheet.        | || [A.0] CLASS     ||
// || | - [A.1] [VERIFY]   [MIN/REQ] Static Calipers  : 12B FlightCard, 16B ProofSheet, Rev 5, baton `0x01`, 6 codes.   | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] [STD]     Self-Audit Probe : `closing_types_self_audit` + `DIAG_CLOS_0501..0506` checks.     | || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   [STD]     Triad Gate & DAR : `closing_types_triad_gate` (`const fn`) + 4-row DAR table.      | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   [STD]     Inline 4-Sec Mod : Zero-heap `#[cfg(test)]` tests for profile & tier predicates.   | || [A.0] ITEM_4    ||
// || | - [A.5] [PROOF]    [STD]     16B Proof Sheet  : `closing_types_proof_sheet` releasing leaf baton `0x01`.        | || [A.0] ITEM_5    ||
// || | - [A.6] [WHY]      [MIN/REQ] Audit Contract   : Tri-Audience WHY + `@audit_contract`.                           | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Compile-Time ABI & Diagnostic Calipers | Z=0 STATIC ]-----------------------------------------+ || [A.1] STATIC    ||
// || | DOC: WHAT - Pins exact 12B FlightCard, 16B ProofSheet, Rev 5, baton `0x01` & 6 `DIAG_CLOS_*` subcodes.          | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Catches POD padding drift or lower-rung interlock breaks at compile time with zero runtime cost.    | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - `const _: () = assert!(...)` plus `pub const fn closing_types_static_proof() -> bool`.              | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Compile-Time Size, Interlock & Diagnostic Subcode Pins ([MIN/REQ]) ]------------------------------- | || [A.1.1] CALIPER ||
// || | - - [ Group A.1.1.a: ABI Size, Downward Seals & `DIAG_CLOS_0501..0506` Assertions ] - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(core::mem::size_of::<ClosingTypesFlightCard>() == 12);                                         // | || [A.1] SZ_FC     ||
const _: () = assert!(core::mem::align_of::<ClosingTypesFlightCard>() == 4);                                         // | || [A.1] AL_FC     ||
const _: () = assert!(core::mem::size_of::<ClosingTypesProofSheet>() == 16);                                         // | || [A.1] SZ_PS     ||
const _: () = assert!(core::mem::align_of::<ClosingTypesProofSheet>() == 4);                                         // | || [A.1] AL_PS     ||
const _: () = assert!(                                                                                               // | || [A.1] PIN_REV0  ||
    CLOSING_TYPES_REV == 5 && CLOSING_TYPES_BATON_BIT == 0x01 && CLOSING_DIAG_CODE_COUNT == 6                        // | || [A.1] PIN_REV   ||
);                                                                                                                   // | || [A.1] PIN_REV1  ||
const _: () = assert!(CORE_SEALED == 1 && METADATA_SEALED == 1 && OPENING_SEALED == 1);                              // | || [A.1] PIN_DWN1  ||
const _: () = assert!(BODY_SEALED == 1 && AUDIT_SEALED == 1);                                                        // | || [A.1] PIN_DWN2  ||
const _: () = assert!(                                                                                               // | || [A.1] PIN_D12A  ||
    DIAG_CLOS_BANNER_MISSING.subcode == 501 && DIAG_CLOS_GEOMETRY_DRIFT.subcode == 502                               // | || [A.1] PIN_D12   ||
);                                                                                                                   // | || [A.1] PIN_D12B  ||
const _: () = assert!(                                                                                               // | || [A.1] PIN_D34A  ||
    DIAG_CLOS_CONTRACT_DRIFT.subcode == 503 && DIAG_CLOS_LEAK_OR_COMMIT.subcode == 504                               // | || [A.1] PIN_D34   ||
);                                                                                                                   // | || [A.1] PIN_D34B  ||
const _: () = assert!(                                                                                               // | || [A.1] PIN_D56A  ||
    DIAG_CLOS_CLASS_CONFLICT.subcode == 505 && DIAG_CLOS_SELF_AUDIT_HALT.subcode == 506                              // | || [A.1] PIN_D56   ||
);                                                                                                                   // | || [A.1] PIN_D56B  ||
/**
 * Compile-time `const` proof certifying Rung-6E (`0x01`) `closing::types` ABI sizes, downward
 * seals (`CORE_SEALED..AUDIT_SEALED`), and all 6 `DIAG_CLOS_0501..0506` presets.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `true` when `ClosingTypesFlightCard` (`12` B), `ClosingTypesProofSheet` (`16` B), Rev `5`,
 * baton `0x01`, downward seals, non-empty `CLOSING_AUDITOR_ID`, and `6` DAR codes all hold.
 *
 * # Panics & Invariants
 * Never panics; pure `const fn` backed by compile-time `const _: () = assert!(...)` pins.
 *
 * # Diagnostic & DAR Codes
 * A `false` return trips `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]` inside `closing_types_self_audit`.
 */                                                                                                                  // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn closing_types_static_proof() -> bool {                                                                  // | || [A.1] FN_SP     ||
    core::mem::size_of::<ClosingTypesFlightCard>() == 12                                                             // | || [A.1] SP_FC     ||
        && core::mem::size_of::<ClosingTypesProofSheet>() == 16                                                      // | || [A.1] SP_PS     ||
        && CLOSING_TYPES_REV == 5                                                                                    // | || [A.1] SP_REV    ||
        && CLOSING_TYPES_BATON_BIT == 0x01                                                                           // | || [A.1] SP_BTN    ||
        && CORE_SEALED == 1                                                                                          // | || [A.1] SP_CR     ||
        && METADATA_SEALED == 1                                                                                      // | || [A.1] SP_MT     ||
        && OPENING_SEALED == 1                                                                                       // | || [A.1] SP_OP     ||
        && BODY_SEALED == 1                                                                                          // | || [A.1] SP_BD     ||
        && AUDIT_SEALED == 1                                                                                         // | || [A.1] SP_AD     ||
        && !CLOSING_AUDITOR_ID.is_empty()                                                                            // | || [A.1] SP_ID     ||
        && CLOSING_DIAG_CODE_COUNT == 6                                                                            // ==| || [A.1] SP_CNT    ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Live Taxonomy Self-Audit Probe | Z=0 VALIDATE ]---------------------------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies static calipers, profile defaults, assessment tiers & diagnostic code distinctness.        | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Feeds `closing/mod.rs` a crisp `Result<(), &'static str>` before `closing::scan` runs.              | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure stack probe exercising `ClosingContractProfile`, `ClosingAssessment` & `eval_closing_*`.       | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Runtime Taxonomy Self-Audit ([STD]) ]-------------------------------------------------------------- | || [A.2.1] SELF    ||
// || | - - [ Group A.2.1.a: `closing_types_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Runs a zero-I/O self-audit over `closing::types` ABI calipers, `DIAG_CLOS_0501..0506` codes,
 * and [`eval_closing_types_status`] routing across dedicated and generic file kinds.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `Ok(())` when static calipers, empty-profile invariants, and kind routing all hold.
 *
 * # Errors
 * Returns `Err("E-CLOS-0506")` if any ABI invariant, seal, or taxonomy probe fails.
 *
 * # Panics & Invariants
 * Never panics; executes strictly in memory over stack values with zero filesystem I/O.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`: broken caliper or taxonomy self-audit failure.
 * - Pins `[E-CLOS-0501..0506]` subcode integrity before `closing::scan` and `closing::verify`.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn closing_types_self_audit() -> Result<(), &'static str> {                                                      // | || [A.2] FN_SA     ||
    if !closing_types_static_proof() { return Err("E-CLOS-0506"); }                                                  // | || [A.2] SA_SP     ||
    let empty = ClosingContractProfile::default();                                                                   // | || [A.2] SA_DEF    ||
    if empty.has_hard_scan_faults()                                                                                  // | || [A.2] SA_CHK0   ||
        || empty.has_complete_contract()                                                                             // | || [A.2] SA_CHK0B  ||
        || empty.declared_class().is_some()                                                                          // | || [A.2] SA_CHK0C  ||
    {                                                                                                                // | || [A.2] SA_CHK0D  ||
        return Err("E-CLOS-0506");                                                                                   // | || [A.2] SA_CHK1   ||
    }                                                                                                                // | || [A.2] SA_CHKE   ||
    if eval_closing_types_status(Some(MetadataFileKind::Rust)) != ClosingTypesStatus::Proceed                        // | || [A.2] SA_EV0    ||
        || eval_closing_types_status(Some(MetadataFileKind::Shell)) != ClosingTypesStatus::Proceed                   // | || [A.2] SA_EV1    ||
        || eval_closing_types_status(Some(MetadataFileKind::Json)) != ClosingTypesStatus::Proceed                    // | || [A.2] SA_EV2    ||
        || eval_closing_types_status(Some(MetadataFileKind::Jsonc)) != ClosingTypesStatus::Proceed                   // | || [A.2] SA_EV3    ||
        || eval_closing_types_status(Some(MetadataFileKind::Generic)) != ClosingTypesStatus::Await                   // | || [A.2] SA_EV4    ||
        || eval_closing_types_status(None) != ClosingTypesStatus::Await                                              // | || [A.2] SA_EV5    ||
    { return Err("E-CLOS-0506"); }                                                                                   // | || [A.2] SA_EVE    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Triad Gate & DAR Diagnostic Table | Z=0 ASSERT ]----------------------------------------------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Enforces stack-only `closing_types_triad_gate` (`const fn`) and documents DAR routes cleanly.       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives `closing::types` O(1) const gating before `closing_types_proof_sheet` releases baton `0x01`.  | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Checks `closing_types_static_proof()` then maps optional `MetadataFileKind` onto status.            | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Triad Gate & DAR Coordinate Mapping ([STD]) ]------------------------------------------------------ | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `closing_types_triad_gate` & 4-Row DAR Fault Table ] - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
// || | DAR_ROW_1 | +1:PROCEED  | Tryte5 246 (0xF6) | CLEAR       | Dedicated Block 5 kind + static ABI pins clear.     | || [A.3] DAR_1     ||
// || | DAR_ROW_2 |  0:AWAIT    | Tryte5 245 (0xF5) | CLEAR       | Standby `None` or `Generic` fallback rests cleanly. | || [A.3] DAR_2     ||
// || | DAR_ROW_3 | -1:ROLLBACK | Tryte5 244 (0xF4) | E-CLOS-0503 | Profile taxonomy / contract anomaly isolated.       | || [A.3] DAR_3     ||
// || | DAR_ROW_4 | NULL:HALT   | Tryte5 243 (0xF3) | E-CLOS-0506 | Broken ABI caliper or downward seal halts leaf.     | || [A.3] DAR_4     ||
/**
 * Stack-only `const` triad gate pairing [`closing_types_static_proof`] with
 * [`eval_closing_types_status`].
 *
 * # Arguments
 * - `kind`: Optional [`MetadataFileKind`] to classify (`None` for standby).
 *
 * # Returns
 * [`ClosingTypesStatus::Halt`] when static calipers fail; otherwise the
 * [`eval_closing_types_status`] verdict (`Proceed` for dedicated kinds, `Await` for standby).
 *
 * # Panics & Invariants
 * Never panics; pure zero-heap `const fn`.
 *
 * # Diagnostic & DAR Codes
 * - `Proceed (+1)`: `[Tryte5 246/0xF6 Proceed]` (`CLEAR`).
 * - `Await (0)`: `[Tryte5 245/0xF5 Await]` (`CLEAR`, standby `None`/`Generic`).
 * - `Rollback (-1)`: `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]` (contract anomaly).
 * - `Halt (-2)`: `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]` (broken caliper/seal).
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub const fn closing_types_triad_gate(kind: Option<MetadataFileKind>) -> ClosingTypesStatus {                        // | || [A.3] FN_TG     ||
    if !closing_types_static_proof() { return ClosingTypesStatus::Halt; }                                            // | || [A.3] TG_H      ||
    eval_closing_types_status(kind)                                                                                // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Inline 4-Section Unit Tests | Z=0 EMERGE ]----------------------------------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Runs 4 inline unit tests over `ClosingContractProfile`, `ClosingAssessment`, ProofSheet & Card.     | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms `closing::types` stays exact whenever fields or diagnostics change underneath.             | || [A.4] DOC_WHY   ||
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
     * `()` when `declared_class`, `has_complete_contract`, and `ClosingAssessment` pass cleanly.
     *
     * # Panics & Invariants
     * Panics via `assert!`/`assert_eq!` if clean taxonomy predicates drift.
     *
     * # Diagnostic & DAR Codes
     * Proves clean profile yields zero `[E-CLOS-0501..0506]` faults (`Tryte5 246/0xF6`).
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_closing_types_sec1_always_pass_profile_and_assessment() {                                                // | || [A.4] SEC1_PASS ||
        let mut p = ClosingContractProfile::default();                                                               // | || [A.4] T1_P      ||
        p.declared_contract.insert("class".into(), "shell_closing.script".into());                                   // | || [A.4] T1_CLS    ||
        assert!(!p.has_hard_scan_faults() && p.has_complete_contract());                                             // | || [A.4] T1_HF     ||
        assert_eq!(p.declared_class(), Some("shell_closing.script"));                                                // | || [A.4] T1_DC     ||
        let a = ClosingAssessment { tier: ClosingTier::Standard, profile: p, gaps: Vec::new() };                     // | || [A.4] T1_A      ||
        assert!(a.is_passing_tier() && a.is_standard());                                                             // | || [A.4] T1_OK     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (Never Fail) inline unit test verifying Block 1..4 leakage & `Misaligned` checks.
     *
     * # Arguments
     * None.
     *
     * # Returns
     * `()` when `has_block_leakage` flags hard faults and `Misaligned` fails tier helpers.
     *
     * # Panics & Invariants
     * Panics via `assert!` if leakage or `Misaligned` predicates fail to trip.
     *
     * # Diagnostic & DAR Codes
     * Guards `[E-CLOS-0504 | Tryte5 244/0xF4 Rollback]` leakage classification on profiles.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_closing_types_sec2_never_fail_leakage_and_misaligned() {                                                 // | || [A.4] SEC2_FAIL ||
        let p = ClosingContractProfile { has_block_leakage: true, ..Default::default() };                            // | || [A.4] T2_P      ||
        assert!(p.has_hard_scan_faults() && !p.has_complete_contract());                                             // | || [A.4] T2_HF     ||
        let a = ClosingAssessment {                                                                                  // | || [A.4] T2_A0     ||
            tier: ClosingTier::Misaligned, profile: p, gaps: vec!["g".into()],                                       // | || [A.4] T2_A      ||
        };                                                                                                           // | || [A.4] T2_A1     ||
        assert!(!a.is_passing_tier() && !a.is_standard());                                                           // | || [A.4] T2_BAD    ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (Invariants) inline unit test verifying triad routing and `DIAG_CLOS_*` pins.
     *
     * # Arguments
     * None.
     *
     * # Returns
     * `()` when `Json`/`Jsonc` route to `Proceed`, `Generic` to `Await`, and subcodes match.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if triad routing or subcodes `501`/`506` shift.
     *
     * # Diagnostic & DAR Codes
     * Pins `[E-CLOS-0501 | Tryte5 244/0xF4 Rollback]` and
     * `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]` subcode invariants.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_closing_types_sec3_invariants_triad_and_diag_codes() {                                                   // | || [A.4] SEC3_INV  ||
        assert_eq!(                                                                                                  // | || [A.4] T3_JSA    ||
            closing_types_triad_gate(Some(MetadataFileKind::Json)),                                                  // | || [A.4] T3_JS     ||
            ClosingTypesStatus::Proceed                                                                              // | || [A.4] T3_JSB    ||
        );                                                                                                           // | || [A.4] T3_JSC    ||
        assert_eq!(                                                                                                  // | || [A.4] T3_JCA    ||
            closing_types_triad_gate(Some(MetadataFileKind::Jsonc)),                                                 // | || [A.4] T3_JC     ||
            ClosingTypesStatus::Proceed                                                                              // | || [A.4] T3_JCB    ||
        );                                                                                                           // | || [A.4] T3_JCC    ||
        assert_eq!(                                                                                                  // | || [A.4] T3_GNA    ||
            closing_types_triad_gate(Some(MetadataFileKind::Generic)),                                               // | || [A.4] T3_GN     ||
            ClosingTypesStatus::Await                                                                                // | || [A.4] T3_GNB    ||
        );                                                                                                           // | || [A.4] T3_GNC    ||
        assert_eq!(DIAG_CLOS_BANNER_MISSING.subcode, 501);                                                           // | || [A.4] T3_D1     ||
        assert_eq!(DIAG_CLOS_SELF_AUDIT_HALT.subcode, 506);                                                          // | || [A.4] T3_D6     ||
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
     * Certifies zero `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]` failures on leaf baton `0x01`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_closing_types_sec4_emergence_proof_sheet_and_commit() {                                                  // | || [A.4] SEC4_EMER ||
        let ps = closing_types_proof_sheet(Some(MetadataFileKind::Shell));                                           // | || [A.4] T4_PS     ||
        let card = closing_types_flight_card(Some(MetadataFileKind::Shell));                                         // | || [A.4] T4_FC     ||
        assert!(closing_types_self_audit().is_ok());                                                                 // | || [A.4] T4_SA     ||
        assert_eq!(ps.validity, 1);                                                                                  // | || [A.4] T4_V      ||
        assert_eq!(ps.soundness, 1);                                                                                 // | || [A.4] T4_S      ||
        assert_eq!(ps.earned_baton >> 16, CLOSING_TYPES_BATON_BIT);                                                  // | || [A.4] T4_BTN    ||
        assert_eq!(commit_closing_types_baton(&card), Ok(CLOSING_TYPES_BATON_BIT));                                  // | || [A.4] T4_CMT    ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16B Closing Types Proof Sheet Synthesizer | Z=0 PROOF ]-----------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `ClosingTypesProofSheet` once (`1x`) releasing leaf baton `0x01`.                   | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Supplies `closing/mod.rs` O(1) earned-baton rollup for Rung-6E leaf 1 without redundant loops.      | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Sec 1..4 meet-semilattice and packs `CLOSING_TYPES_BATON_BIT` into high 16 bits.          | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `closing_types_proof_sheet` & Baton `0x01` ] - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates Rung-6E (`0x01`) `closing::types` calipers and self-audit once (`1x`), returning a
 * fixed 16-byte [`ClosingTypesProofSheet`] packing `CLOSING_TYPES_BATON_BIT` (`0x01`).
 *
 * # Arguments
 * - `kind`: Optional [`MetadataFileKind`] passed into Section 3 [`closing_types_triad_gate`].
 *
 * # Returns
 * A 16-byte `#[repr(C)]` [`ClosingTypesProofSheet`] with monotone meet `t4_verdict`, validity,
 * soundness, escalation subcode, and `earned_baton` (`0x01 << 16` when valid and `t4 >= 0`).
 *
 * # Panics & Invariants
 * Never panics; deterministic single-pass (`1x`) synthesizer consumed by Block 5 FlightCard.
 *
 * # Diagnostic & DAR Codes
 * - `escalation_code == 0`: clean (`[Tryte5 246/0xF6 Proceed]` or `[Tryte5 245/0xF5 Await]`).
 * - `escalation_code == 503`: rollback (`[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]`).
 * - `escalation_code == 506`: halt (`[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`).
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn closing_types_proof_sheet(kind: Option<MetadataFileKind>) -> ClosingTypesProofSheet {                         // | || [A.5] FN_PS     ||
    let sec1: i8 = if closing_types_static_proof() { 1 } else { -2 };                                                // | || [A.5] PS_S1     ||
    let sec2: i8 = if closing_types_self_audit().is_ok() { 1 } else { -2 };                                          // | || [A.5] PS_S2     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 { closing_types_triad_gate(kind) as i8 } else { -2 };                     // | || [A.5] PS_S3     ||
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
        (CLOSING_TYPES_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                // | || [A.5] PS_B1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_BE     ||
    ClosingTypesProofSheet {                                                                                         // | || [A.5] PS_LIT    ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_L1     ||
        sec1_verify: sec1, sec2_validate: sec2,                                                                      // | || [A.5] PS_L1B    ||
        sec3_triad: sec3, sec4_emerge: sec4, validity, soundness, t4_verdict: t4, reserved: 0,                       // | || [A.5] PS_L2     ||
    }                                                                                                              // ==| || [A.5] PS_RET    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms Block 5's closing schema and witness flags stay crisp before scan runs.       : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pins 12B/16B POD sizes, 6 `DIAG_CLOS_0501..0506` codes & `closing_types_proof`   : || [A.6] INTERMED  ||
// ||   :   with 4 inline unit tests verifying dedicated, Shell, JSON, JSONC & Generic status routing.                  : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-6E (`0x01`) `rust_audit.lib` bench downward over `core`,  : || [A.6] ENGINE    ||
// ||   :   `error` & `metadata..audit` releasing leaf baton `0x01` cleanly into `closing::scan` & `closing/mod.rs`.    : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.lib | archetype=rust_auditor_qa | domain=toolchain | verify=true             : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ t4_tripwires=true | four_sections=true | live_assertions=true | proof_sheet=true             : || [A.6] CONTR_2   ||
// ||   : @audit_contract+ dar_table=true | non_destructive=true | zero_heap=false | no_leak=true | audience=tri        : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ validate=true | schema_tier=standard | subsections=5 | groups=5                              : || [A.6] CONTR_4   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [PROTO] SYNTYNE | AUDIT --> CLOSING | Closing Types Leaf Port             | [Z:+1] CLOSING || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | AUDIT --> CLOSING) | Z=0 INDEX ]-------------------------------+ || [C.0] INDEX     ||
// || | - [class] rust_closing.lib : Rung-6E (`0x01`) Block 5 taxonomy closing port (PLAY..WITNESS).                    | || [C.0] CLASS     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Leaf Flight & Ready: `closing_types_flight_card` & `is_closing_types_ready`.        | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [STD]     Rail/Diag/Tryte5   : Zero-heap `const fn` projectors over `ClosingTypesFlightCard`. | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [MIN/REQ] Joint Baton Pin    : Compile-time `CLOSING_TYPES_SEALED = 1` pin.                   | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Atomic Leaf Gate   : `can_commit_closing_types` & `commit_closing_types_baton`.     | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd Key : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.    | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Zero-Heap Flight Card & Readiness Probe | Z=0 EXEC ]-------------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Synthesizes 12B `ClosingTypesFlightCard` from `closing_types_proof_sheet` once (`1x`) & ready.      | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Feeds `closing/mod.rs` zero-heap leaf telemetry for Rung-6E (`0x01`) without re-running checks.     | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `closing_types_proof_sheet(kind)` once and projects its T4 status into 12B POD.           | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Leaf Flight Card & Readiness Probe ([MIN/REQ]) ]---------------------------------------------- | || [C.1.1] PLAY_FN ||
// || | - - [ Group C.1.1.a: `closing_types_flight_card` & `is_closing_types_ready` ] - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes a 12-byte [`ClosingTypesFlightCard`] from [`closing_types_proof_sheet`] once (`1x`).
 *
 * # Arguments
 * - `kind`: Optional [`MetadataFileKind`] forwarded once to [`closing_types_proof_sheet`].
 *
 * # Returns
 * A fixed 12-byte [`ClosingTypesFlightCard`] packing `diag_count = 6`, `witness_slots = 4`,
 * `macro_cpi`, `micro_si`, `rev_pin = 5`, and `reserved = 0`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation; invokes [`closing_types_proof_sheet`] strictly once (`1x`).
 *
 * # Diagnostic & DAR Codes
 * - Dedicated format kind -> `macro_cpi = +1`, `micro_si = +1` (`[Tryte5 246/0xF6 Proceed]`).
 * - Standby `None` or `Generic` -> `micro_si = 0` (`[Tryte5 245/0xF5 Await]`).
 * - Broken ABI caliper or self-audit -> `macro_cpi = -2`, `micro_si = -2`
 *   (`[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn closing_types_flight_card(kind: Option<MetadataFileKind>) -> ClosingTypesFlightCard {                         // | || [C.1] FN_FC     ||
    let ps = closing_types_proof_sheet(kind);                                                                        // | || [C.1] FC_PS     ||
    ClosingTypesFlightCard {                                                                                         // | || [C.1] FC_LIT    ||
        diag_count: u32::from(CLOSING_DIAG_CODE_COUNT),                                                              // | || [C.1] FC_L1     ||
        witness_slots: 4,                                                                                            // | || [C.1] FC_L2     ||
        macro_cpi: if ps.sec1_verify > 0 && ps.sec2_validate > 0 { 1 } else { -2 },                                  // | || [C.1] FC_L3     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_L4     ||
        rev_pin: CLOSING_TYPES_REV as u8,                                                                            // | || [C.1] FC_L5     ||
        reserved: 0,                                                                                                 // | || [C.1] FC_L6     ||
    }                                                                                                              // ==| || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `closing::types` passes its ABI caliper and taxonomy self-audit cleanly.
 *
 * # Arguments
 * Takes no arguments; delegates directly to [`closing_types_self_audit`].
 *
 * # Returns
 * `true` when [`closing_types_self_audit`] yields `Ok(())`, else `false`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation and zero filesystem I/O.
 *
 * # Diagnostic & DAR Codes
 * - `true` -> `[Tryte5 246/0xF6 Proceed]`.
 * - `false` -> `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_closing_types_ready() -> bool { closing_types_self_audit().is_ok() }                                     // ==| || [C.1] FN_RDY    ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for Rung-6E `closing::types` leaf readiness telemetry.
 *
 * # Arguments
 * Takes no arguments; inspects [`is_closing_types_ready`].
 *
 * # Returns
 * Static ASCII status label `"READY"` or `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * - `"READY"` -> `[Tryte5 246/0xF6 Proceed]`.
 * - `"UNAVAILABLE"` -> `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn closing_types_status() -> &'static str {                                                                      // | || [C.1] FN_STS    ||
    if is_closing_types_ready() { "READY" } else { "UNAVAILABLE" }                                                 // ==| || [C.1] STS_RET   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Zero-Heap Rail, Diag Tag & Tryte5 Projectors | Z=0 PROJECT ]---------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `ClosingTypesFlightCard` onto Double-Rail label, DAR tag & Tryte5 sentinel byte.           | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Supplies O(1) zero-heap fault routing from `closing::types` into `closing/mod.rs` and `framework/`. | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const functions inspecting `macro_cpi`, `micro_si`, `diag_count` & `rev_pin`.                       | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live Projectors ([MIN/REQ]) ]----------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Zero-Heap Const Projectors ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Dedicated Block 5 kind + 6 DAR codes verified; baton 0x01 released )                | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Standby None or Generic fallback rests cleanly at Tryte5 245 )                      | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Profile contract anomaly isolated E-CLOS-0503 -> Closing <-- Audit )                | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken ABI pin or self-audit E-CLOS-0506 locks leaf closed )                        | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects [`ClosingTypesFlightCard`] onto its CPI-SI Double-Rail closing label.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`ClosingTypesFlightCard`].
 *
 * # Returns
 * Static Double-Rail label: `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or
 * `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); evaluates safe-stop Halt precedence first.
 *
 * # Diagnostic & DAR Codes
 * - `"CLEAR:PROCEED"` -> `[Tryte5 246/0xF6 Proceed]`.
 * - `"CLEAR:AWAIT"` -> `[Tryte5 245/0xF5 Await]`.
 * - `"THROW:ROLLBACK"` -> `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]`.
 * - `"TRIP:HALT"` -> `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_closing_types_rail(card: &ClosingTypesFlightCard) -> &'static str {                             // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { "TRIP:HALT" }                                                    // | || [C.2] PRL_H     ||
    else if card.micro_si == -1 { "THROW:ROLLBACK" }                                                                 // | || [C.2] PRL_R     ||
    else if card.micro_si == 0 { "CLEAR:AWAIT" }                                                                     // | || [C.2] PRL_A     ||
    else { "CLEAR:PROCEED" }                                                                                       // ==| || [C.2] PRL_P     ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects [`ClosingTypesFlightCard`] onto its canonical static DAR diagnostic tag string.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`ClosingTypesFlightCard`].
 *
 * # Returns
 * `"E-CLOS-0506"` on halt or `diag_count != 6`, `"E-CLOS-0503"` on rollback, or `"CLEAR"`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); mirrors `project_closing_types_rail` safe-stop order.
 *
 * # Diagnostic & DAR Codes
 * - `"CLEAR"` -> `[Tryte5 246/0xF6 Proceed]` or `[Tryte5 245/0xF5 Await]`.
 * - `"E-CLOS-0503"` -> `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]`.
 * - `"E-CLOS-0506"` -> `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.2] DOC_TAG   ||
#[must_use]                                                                                                          // | || [C.2] MU_TAG    ||
pub const fn project_closing_types_diag_tag(card: &ClosingTypesFlightCard) -> &'static str {                         // | || [C.2] FN_TAG    ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 || card.diag_count != 6 { "E-CLOS-0506" }                          // | || [C.2] TAG_1     ||
    else if card.micro_si == -1 { "E-CLOS-0503" }                                                                    // | || [C.2] TAG_2     ||
    else { "CLEAR" }                                                                                               // ==| || [C.2] TAG_OK    ||
}                                                                                                                    // | || [C.2] FN_TAGE   ||
/**
 * Projects [`ClosingTypesFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`ClosingTypesFlightCard`].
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
pub const fn project_closing_types_tryte5(card: &ClosingTypesFlightCard) -> u8 {                                     // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { crate::error::Tryte5Trunk::Halt.as_u8() }                        // | || [C.2] PT5_H     ||
    else if card.micro_si == -1 { crate::error::Tryte5Trunk::Rollback.as_u8() }                                      // | || [C.2] PT5_R     ||
    else if card.micro_si == 0 { crate::error::Tryte5Trunk::Await.as_u8() }                                          // | || [C.2] PT5_A     ||
    else { crate::error::Tryte5Trunk::Proceed.as_u8() }                                                            // ==| || [C.2] PT5_P     ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Compile-Time Joint Baton Seal | Z=0 RECORD ]--------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `CLOSING_TYPES_SEALED = 1` proving Block 5 taxonomy closure at compile time.              | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Consumed in `const` assertions by `closing::scan`, `closing::verify` & `closing/mod.rs`.            | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Scalar `pub const u32 = 1` anchored alongside `CLOSING_TYPES_MODULE_ID` from Block 2 `O.3`.         | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Compile-Time Leaf Seal Pin ([MIN/REQ]) ]----------------------------------------------------------- | || [C.3.1] REC_PIN ||
// || | - - [ Group C.3.1.a: `CLOSING_TYPES_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Earned compile-time joint baton certifying Rung-6E leaf 1 (`closing::types`) closure (`1`).
 *
 * # Value & Invariants
 * Pinned strictly to `1`; asserted at compile time by `closing::scan`, `closing::verify`, and
 * `closing/mod.rs` before higher Block 5 rooms compile.
 *
 * # Diagnostic & DAR Codes
 * Any value other than `1` fails Commit Law under `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const CLOSING_TYPES_SEALED: u32 = 1;                                                                           // ==| || [C.3] SEALED    ||
/**
 * Block 5 closing alias pinning `CLOSING_TYPES_MODULE_ID` for `@closing_contract` `module_id=true`.
 *
 * # Value & Invariants
 * Aliases [`CLOSING_TYPES_MODULE_ID`]
 * (`"omnicode.track7.validator.omnicheck.auditors.framework.closing.types"`)
 * cleanly so Block 5 `[C.3]` identity checks stay synchronized with Block 2 `[O.3]`.
 *
 * # Diagnostic & DAR Codes
 * Empty identifier fails Commit Law under `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_CID   ||
pub const CLOSING_TYPES_CLOSING_ID: &str = CLOSING_TYPES_MODULE_ID;                                                // ==| || [C.3] CLOSE_ID  ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Leaf Baton Commit Gate & @closing_contract | Z=0 COMMIT ]------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in `const fn` (`can_commit_closing_types` & `commit_closing_types_baton`).      | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases leaf baton `0x01` ONLY when `macro_cpi > 0`, `micro_si >= 0` & ABI pins match.             | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` checks over `ClosingTypesFlightCard` returning `Result<u32, &'static str>`.         | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Baton Releaser ([STD]) ]--------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: `can_commit_closing_types` & `commit_closing_types_baton` ] - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release leaf baton `0x01`.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`ClosingTypesFlightCard`].
 *
 * # Returns
 * `true` strictly when `CLOSING_TYPES_SEALED == 1`, `diag_count == 6`, `rev_pin == 5`,
 * `macro_cpi > 0`, `micro_si >= Await`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); enforces Commit Law refusal for `-1:ROLLBACK` and
 * `NULL:HALT` cards.
 *
 * # Diagnostic & DAR Codes
 * - `true` -> baton `0x01` eligible under `[Tryte5 246/0xF6 Proceed]` or `245/0xF5 Await`.
 * - `false` -> rejected under `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]` or
 *   `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_closing_types(card: &ClosingTypesFlightCard) -> bool {                                       // | || [C.4] FN_CAN    ||
    CLOSING_TYPES_SEALED == 1                                                                                        // | || [C.4] CAN_SLD   ||
        && !CLOSING_TYPES_MODULE_ID.is_empty()                                                                       // | || [C.4] CAN_ID    ||
        && card.diag_count == CLOSING_DIAG_CODE_COUNT as u32                                                         // | || [C.4] CAN_DG    ||
        && card.rev_pin == CLOSING_TYPES_REV as u8                                                                   // | || [C.4] CAN_RV    ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (ClosingTypesStatus::Await as i8)                                                        // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_closing_types`] before releasing leaf baton `0x01`.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`ClosingTypesFlightCard`].
 *
 * # Returns
 * `Ok(CLOSING_TYPES_BATON_BIT)` (`0x01`) when [`can_commit_closing_types`] holds.
 *
 * # Errors
 * Returns `Err("E-CLOS-0506")` or `Err("E-CLOS-0503")` from [`project_closing_types_diag_tag`]
 * whenever Commit Law refuses baton release.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); atomic pass-or-reject gate with no partial release.
 *
 * # Diagnostic & DAR Codes
 * - `Ok(0x01)` -> `[Tryte5 246/0xF6 Proceed]` or `[Tryte5 245/0xF5 Await]`.
 * - `Err("E-CLOS-0503")` -> `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]`.
 * - `Err("E-CLOS-0506")` -> `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_closing_types_baton(                                                                             // | || [C.4] FN_CMT    ||
    card: &ClosingTypesFlightCard,                                                                                   // | || [C.4] FN_CMT1   ||
) -> Result<u32, &'static str> {                                                                                     // | || [C.4] FN_CMT2   ||
    if !can_commit_closing_types(card) { return Err(project_closing_types_diag_tag(card)); }                         // | || [C.4] CMT_CHK   ||
    Ok(CLOSING_TYPES_BATON_BIT)                                                                                    // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to Block 1 ruler.      | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.lib | archetype=operational | lifecycle=fn_exec | flight_card=true         | || [C.4] CONTRACT  ||
// || | @closing_contract+ readiness_probe=true | module_id=true | t4_state=+1:PROCEED | t4_positions=4                 | || [C.4] CONTRACT+ ||
// || | @closing_contract+ double_rail=true | triple_rail=true | proof_bound=true | commit_mode=pass_on                 | || [C.4] CONTR_3   ||
// || | @closing_contract+ witness_states=4 | third_key=true | zero_heap=true | no_leak=true | audience=tri             | || [C.4] CONTR_4   ||
// || | @closing_contract+ schema_tier=standard | subsections=4 | groups=4                                              | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms Block 5's closing schema and 6 DAR tags are ready for every file format.      : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `closing_types_flight_card`, `CLOSING_TYPES_SEALED = 1` & `0x01` gate  : || [C.5] INTERMED  ||
// ||   :   delivering stable `ClosingContractProfile` & `DIAG_CLOS_0501..0506` taxonomy cleanly into `closing::scan`.  : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Rung-6E (`0x01`) closing port bridging 12B/16B C-ABI PODs     : || [C.5] ENGINE    ||
// ||   :   into `closing/mod.rs` with O(1) `CLOSING_TYPES_SEALED == 1` & ALGO-02 V2 3rd key witness.                   : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Dedicated Block 5 kind + 6 DAR codes verified; baton 0x01 released.        : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Standby None or Generic fallback rests calmly at 0:AWAIT.                  : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Profile contract anomaly isolated E-CLOS-0503 -> Closing <-- Audit.        : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken ABI caliper or self-audit E-CLOS-0506 locks leaf closed.            : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Nehemiah 6:15 (open:WEB) [C51.25[--++0]]                                                 : || [C.5] 3RD_KEY   ||
// ||   :   "So the wall was finished in the twenty-fifth [day] of [the month] Elul, in fifty-two days."                : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+