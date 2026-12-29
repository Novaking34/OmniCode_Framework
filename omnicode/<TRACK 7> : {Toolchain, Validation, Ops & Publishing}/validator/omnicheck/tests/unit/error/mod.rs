// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 7 Tier-2 Error Unit Suite         | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, zero-dep unit harness chassis & seams.    | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Unit-Test Identity ] - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omnicheck/tests/unit/error/mod.rs                                                      | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.tests.unit.error                                             | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Verification Floor - Tier-2 Isolated 1:1 Unit Mirror for `src/error/`                    | || [M.2] LAYER     ||
// || | @archetype     rust_unit_test | verification_probe | std_only | zero_deps | zero_unsafe | tier_1_working        | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_unit_test ] | Option A 143+1 LF = 144 B | Rust 2024                        | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-24                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-25                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Unit-Suite Seams ([MIN/REQ]) ]------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Track 7 Structured Diagnostics (`omnicheck::error`)                                     | || [M.4] SYSTEM    ||
// || | @role          Lockstep 1:1 External Unit Verification of `src/error/` Codes, DAR Tickets, Logs & Proof Sheets  | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Tier-2 Unit Mirror)                               | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(1) isolated external API, Proof Sheet & earned-baton verification over `src/error/`            | || [M.5] SCALE     ||
// || | @format        rust_vault_unit_test                                                                             | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 (leaf) | IDEAL=4 (4-sec suite) | MAX=16B ProofSheet                       | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests class:rust_metadata.unit_test schema_tier:standard                                  | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         tests_unit_of: src/error/mod.rs | mounted_by: tests/unit/main.rs | audited_by: track_7           | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Zero external dev-dependencies, zero unsafe, and zero #[test] leakage outside Block 4.        | || [M.6] INVAR 2   ||
// || |                3. Verifies both nominal Proof Sheet baton release and fail-fast baton withholding (`0`).        | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Deuteronomy 19:18                                                                              : || [Z:-1] KJV (0)  ||
// ||   :   "And the judges shall make diligent inquisition: and, behold, if the witness be a false witness, and        : || [Z:-1] KJV_TXT  ||
// ||   :    hath testified falsely against his brother;"                                                               : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web 3 John 1:3                                                                                     : || [Z:-1] WEB (+1) ||
// ||   :   "For I rejoiced greatly, when brothers came and testified about your truth, even as you walk in truth."     : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C22.78[-+++-]] (Deuteronomy 19:18) | [C126.55[-+--0]] (3 John 1:3) dual-witness coordinates   : || [Z:-1] ANCHOR   ||
// ||   : @principle     Diligent inquiry exposes false witnesses and confirms every true Proof Sheet across the gates  : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:8425a2c083ac520d049765b7:491570ceb80d3b0402c50c10fe3693dccf9131818edee6b3      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Tests `omnicheck`'s error tags, repair tickets, and clean logs from outside the      : || [M.8] HUMAN     ||
// ||   :     crate so every diagnostic printed to users stays truthful, readable, and safe.                            : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Mirrors `src/error/` 1:1 under `tests/unit/main.rs`, keeping fixtures and      : || [M.8] INTERMED  ||
// ||   :     oracles in Block 3, 4-section `#[test]`s + `unit_error_proof_sheet` in Block 4, and closing gates in B5.  : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Lockstep Tier-2 `rust_*.unit_test` proving Rung-1 `0x0002` batons,    : || [M.8] ENGINE    ||
// ||   :     executable 16B `*ProofSheet` skip-ahead, downward fail-fast withholding, and Tryte5 `243..=255` parity.   : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.unit_test | modules=10 | tags=24 | seal=V2 | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, unit-test ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.         : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Tier-2 Error Unit-Suite Harness   | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Suite Doc | O.2 Imports | O.3 Pins | O.4 Card & Proof | O.5 Model | O.6 Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Tier-2 Error Unit Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.unit_test : External Tier-2 unit-test mirror exercising `omnicheck::error` public API.  | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Suite Rustdoc       : Multi-line `/*! ... */` header with suite diagnostic codes.          | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Crate Public Imports: Curated named imports from `omnicheck::error::*` (zero dev-deps).    | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Vector & Rung Pins  : Rev 5, Tryte5 bounds, `0x0002` baton, section count & fault codes.   | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Status, Card & Proof: `UnitErrorStatus`, 12B `UnitErrorFlightCard` & 16B ProofSheet POD.   | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Suite Multi-Line Rustdoc Header | Z=0 THRESHOLD ]------------------------------------------------------+ || [O.1] SUITE_DOC ||
// || | DOC: WHAT - Documents the Tier-2 `tests/unit/error/mod.rs` mirror and its DAR diagnostic codes via `/*! */`.    | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps external test suites self-describing for humans, IDEs, and CPI-SI DAR triage agents.          | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses Option A multi-line `/*! ... */` docstring window (`<= 100` cols, zero rail pollution).        | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Suite Documentation ([MIN/REQ]) ]------------------------------------------------ | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Tri-Audience Suite Header & Fault Codes ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Tier-2 external unit-test mirror for `omnicheck::error` (`src/error/`).
 *
 * # Diagnostic & DAR Suite Codes
 * - `[T-TEST-0400 | Tryte5 246/0xF6 Proceed    | +1:PROCEED]`: All 4 unit proof sections green.
 * - `[I-TEST-0400 | Tryte5 245/0xF5 Await      | 0:AWAIT   ]`: Optional test slot at calm rest.
 * - `[E-TEST-0401 | Tryte5 244/0xF4 Rollback   | -1:ROLLBACK]`: Oracle predicate or fixture drift.
 * - `[E-TEST-0402 | Tryte5 251/0xFB TrapParity | -1:ROLLBACK]`: Proof Sheet baton contract drift.
 * - `[E-TEST-0403 | Tryte5 243/0xF3 Halt       | NULL:HALT ]`: Suite self-audit or caliper halt.
 *
 * # For Everyday Builders & Non-Programmers
 * Proves numbered error codes, repair tiers, and ASCII/JSON logs behave truthfully from outside
 * the crate before any validator release ships.
 *
 * # For Systems Programmers & CPI-SI DAR Agents
 * Verifies Rung-1 (`0x0002`) `CodesProofSheet`, `DarTicketProofSheet`, `LogMsgProofSheet`, and
 * `ErrorHubProofSheet` across both nominal baton release and downward fail-fast withholding.
 */                                                                                                                  // | || [O.1] DOC_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-Dep Public Crate Import Firewall | Z=0 FIREWALL ]-------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Imports strictly the public `omnicheck::error` API surface with zero external test dependencies.    | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees external callers and Tier-2 suites bind only to curated public symbols in `error/mod`.   | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Confined strictly to `O.2.1` so zero `use` statements leak into Blocks 3, 4, or 5.                  | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Curated `omnicheck::error` Public Bindings ([MIN/REQ]) ]------------------------------------------- | || [O.2.1] TARGET  ||
// || | - - [ Group O.2.1.a: Codes, DAR Tickets, Logs & Proof Sheet API Imports ] - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use omnicheck::error::{                                                                                              // | || [O.2] USE_0     ||
    CODES_BATON_BIT, DAR_TICKET_BATON_BIT, DIAG_BUILD_BAD_SUFFIX, DIAG_BUILD_DIR_COLLIDE,                            // | || [O.2] USE_1     ||
    DIAG_BUILD_MODA_PROCEED, DIAG_BUILD_MODB_AWAIT, DIAG_BUILD_PATH_TRAVERSAL,                                       // | || [O.2] USE_2     ||
    DIAG_BUILD_PREFLIGHT_HALT, DIAG_DAR_EMPTY_HINT, DarRepairTicket, DarRepairTier, DiagCoord,                       // | || [O.2] USE_3     ||
    DiagDomain, DiagLevel, ERROR_CRATE_BATON_RUNG1, ERROR_FULL_MASK, ERROR_MODULE_ID,                                // | || [O.2] USE_4     ||
    ERROR_SEALED, LOG_MSG_BATON_BIT, OmniDiagCode, StructuredLogRecord, TRYTE5_TRUNK_MAX,                            // | || [O.2] USE_5     ||
    TRYTE5_TRUNK_MIN, Tryte5Trunk, can_commit_codes_card, can_commit_dar_card,                                       // | || [O.2] USE_6     ||
    can_commit_error_hub, can_commit_log_card, codes_flight_card, codes_proof_sheet,                                 // | || [O.2] USE_7     ||
    codes_static_proof, commit_dar_ticket, commit_diag_tag, commit_error_rung_baton,                                 // | || [O.2] USE_8     ||
    commit_log_ascii, commit_log_json, dar_ticket_flight_card, dar_ticket_proof_sheet,                               // | || [O.2] USE_9     ||
    error_active_mask, error_flight_card, error_proof_sheet, error_self_audit, error_status,                         // | || [O.2] USE_10    ||
    escape_json_ascii, is_error_ready, is_valid_block_index, is_valid_tryte5_trunk,                                  // | || [O.2] USE_11    ||
    log_msg_flight_card, log_msg_proof_sheet, project_codes_diag_tag, project_dar_diag_tag,                          // | || [O.2] USE_12    ||
    project_error_hub_rail, project_log_diag_tag,                                                                    // | || [O.2] USE_13    ||
};                                                                                                                 // ==| || [O.2] USE_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Deterministic Test Vector & Baton Pins | Z=0 PINS ]----------------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, section counts, static caliper counts, expected Tryte5 bounds & Tier-2 baton bit.      | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Named vector constants keep Block 3 oracles, Block 4 calipers, and Block 5 Flight Cards in sync.    | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified statically by compile-time assertions in Block 4 `A.1` before any `#[test]` executes.      | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Suite Revision, Section Count & Baton Pins ([MIN/REQ]) ]------------------------------------------- | || [O.3.1] VECTORS ||
// || | - - [ Group O.3.1.a: Immutable Tier-2 Unit Suite Constants ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Suite interface revision pin matching `src/error/` (`Rev 5`).
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const UNIT_ERROR_REV: u32 = 5;                                                                                 // ==| || [PIN] REV=5     ||
/**
 * Earned Tier-2 unit-suite verification baton bit mirroring Rung-1 (`0x0002`).
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const UNIT_ERROR_BATON_BIT: u32 = ERROR_CRATE_BATON_RUNG1;                                                       // | || [PIN] BATON=02  ||
/**
 * Expected count of Block 4 static assertions pinned in this unit suite (`6`).
 */                                                                                                                  // | || [O.3] DOC_SA    ||
pub const UNIT_ERROR_STATIC_ASSERTS: u32 = 6;                                                                        // | || [PIN] ASSERTS=6 ||
/**
 * Expected count of ontological 4-section `#[test]` cases in Block 4 (`4`).
 */                                                                                                                  // | || [O.3] DOC_UT    ||
pub const UNIT_ERROR_TEST_COUNT: u32 = 4;                                                                            // | || [PIN] TESTS=4   ||
/**
 * Expected count of proof sections covered (`4`: Always Pass, Never Fail, Invariants, Emerge).
 */                                                                                                                  // | || [O.3] DOC_SEC   ||
pub const UNIT_ERROR_SECTIONS: u8 = 4;                                                                               // | || [PIN] SECS=4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Quad-State Status, 12B Flight Card & 16B Proof Sheet POD | Z=0 ONTOLOGY ]------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `UnitErrorStatus`, 12B `UnitErrorFlightCard` & 16B `UnitErrorProofSheet` POD records.       | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Aligns Tier-2 external unit suites with the exact same Proof Sheet -> Flight Card contract as src/. | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Both `#[repr(C)]` PODs are statically pinned to `12` and `16` bytes in Block 4 `A.1`.               | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Suite T4 Enum, 12B Flight Card & 16B Proof Sheet ([STD]) ]----------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Quad-State Verdict, Flight Card & Zero-Padding Proof Sheet ] - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 verdict governing `tests/unit/error/mod.rs` oracle and Proof Sheet checks.
 *
 * # Diagnostic & DAR Codes
 * - `Proceed (+1)`: `[T-TEST-0400 | Tryte5 246]` all unit oracles and Proof Sheets cleared.
 * - `Await (0)`: `[I-TEST-0400 | Tryte5 245]` optional slot at rest.
 * - `Rollback (-1)`: `[E-TEST-0401 | Tryte5 244]` / `[E-TEST-0402 | Tryte5 251]` oracle drift.
 * - `Halt (-2)`: `[E-TEST-0403 | Tryte5 243]` caliper or self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum UnitErrorStatus {                                                                                           // | || [O.4] ST_DEF    ||
    /** All 4 error unit oracles and Proof Sheet baton interlocks passed (`+1:PROCEED`). */                          // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Optional unit slot resting cleanly without error (`0:AWAIT`). */                                             // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** Oracle assertion or Proof Sheet baton contract regressed (`-1:ROLLBACK`). */                                 // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Suite static caliper or self-audit tripped fail-closed (`NULL:HALT`). */                                     // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Tier-2 Unit Suite Flight Card POD.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct UnitErrorFlightCard {                                                                                     // | || [O.4] FC_DEF    ||
    /** Count of static calipers pinned in Block 4 `A.1` (`6`). */                                                   // | || [O.4] FC_F1     ||
    pub static_asserts: u32,                                                                                         // | || [POD] ASSERTS   ||
    /** Count of 4-section `#[test]` functions in Block 4 `A.4` (`4`). */                                            // | || [O.4] FC_F2     ||
    pub unit_tests: u32,                                                                                             // | || [POD] TESTS     ||
    /** Macro CPI- ground clarity from Block 4 `A.5` Proof Sheet (`+1` or `-2`). */                                  // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /** Micro -SI suite verdict from Block 4 `A.5` Proof Sheet (`+1`, `0`, `-1`, or `-2`). */                        // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /** Count of ontological proof sections verified (`4`). */                                                       // | || [O.4] FC_F5     ||
    pub sections: u8,                                                                                                // | || [POD] SECS      ||
    /** Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`). */                                      // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Tier-2 Unit Proof Sheet POD synthesized in `A.5`.
 *
 * Evaluates suite static seals, `src/error/` self-audit, external oracles, and Proof Sheet baton
 * interlocks once (`1x`), releasing `earned_baton != 0` strictly when `validity > 0` and
 * `t4_verdict >= 0`.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct UnitErrorProofSheet {                                                                                     // | || [O.4] PS_DEF    ||
    /** Earned Tier-2 unit baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`). */                         // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across `A.1..A.4` (`0x000F` when all 4 sections hold). */                                 // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else suite DAR subcode (`401`, `402`, or `403`). */                                         // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 (`A.1` static seals and calipers) T4 verdict (`+1` or `-2`). */                                    // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 (`A.2` suite self-audit oracle check) T4 verdict (`+1` or `-2`). */                                // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 (`A.3` triad oracle verdict) T4 verdict (`+1`, `0`, `-1`, or `-2`). */                             // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /** Section 4 (`A.4` emergent hub baton interlock) T4 verdict (`+1`, `0`, `-1`, or `-2`). */                     // | || [O.4] PS_F7     ||
    pub sec4_emerge: i8,                                                                                             // | || [POD] PS_S4     ||
    /** Formal validity (`+1` VALID, `-1` INVALID, `-2` CONFUSED). */                                                // | || [O.4] PS_F8     ||
    pub validity: i8,                                                                                                // | || [POD] PS_VAL    ||
    /** Live soundness (`+1` SOUND, `0` AWAIT, `-1` UNSOUND). */                                                     // | || [O.4] PS_F9     ||
    pub soundness: i8,                                                                                               // | || [POD] PS_SND    ||
    /** Monotone meet (`min`) across `sec1_verify..sec4_emerge`. */                                                  // | || [O.4] PS_F10    ||
    pub t4_verdict: i8,                                                                                              // | || [POD] PS_T4     ||
    /** Explicit zero alignment tail locking exact 16-byte C-ABI size (`0`). */                                      // | || [O.4] PS_F11    ||
    pub reserved: u8,                                                                                                // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Sets up clean test fixtures and expected limits upfront before any error test runs.    : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Keeps curated `omnicheck::error` imports, vector pins, 12B `UnitErrorFlightCard`,: || [O.5] INTERMED  ||
// ||   :   and 16B `UnitErrorProofSheet` strictly in Block 2 before Block 3 builds fixtures and oracle predicates.     : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep, zero-unsafe Tier-2 `rust_opening.unit_test` enforcing         : || [O.5] ENGINE    ||
// ||   :   lockstep 1:1 parity with sealed Rung-1 (`0x0002`) `src/error/{codes,dar_ticket,log_msg,mod}.rs`.            : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.unit_test | zero_deps=true | zero_unsafe=true | repr_c=true                : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Error Suite Fixtures & Proof Oracles      | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Fixtures | [B.2] Fault Vectors | [B.3] Proof Oracles | [B.4] WHY/Contract    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] rust_body.unit_test : Pure fixture builders & oracle predicates (zero `#[test]` leaked in Block 3).   | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   build_canonical_error_record : Builds canonical coded `StructuredLogRecord` + DAR ticket.    | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> build_corrupted_vectors      : Builds hostile out-of-band Tryte5 & empty-hint fault inputs.  | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   verify_*_oracle              : Evaluates codes, DAR tickets, logs & Proof Sheet batons.      | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY             : Strict zero-`#[test]` Body boundary + `@body_contract`.       | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Canonical Nominal Error Fixture Builder | Z=0 FIXTURES ]--------------------------------------+ || [B.1] FIXTURES  ||
// || | DOC: WHAT - Builds repeatable canonical `OmniDiagCode`, `DarRepairTicket`, and `StructuredLogRecord` fixtures.  | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Grounded nominal fixtures keep Always-Pass and Emergence tests synchronized without copy-paste.     | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Pure constructors calling only the public `omnicheck::error` API with zero filesystem mutation.     | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Nominal Code, DAR Ticket & Structured Log Builders ([MIN/REQ]) ]----------------------------------- | || [B.1.1] NOM_FNS ||
// || | - - [ Group B.1.1.a: Canonical Body-Room Diagnostic Fixture ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Builds the canonical coded [`StructuredLogRecord`] with attached [`DarRepairTicket`].
 *
 * Seeds `E-BODY-0302` (`Tryte5 244 Rollback`), `[B3:B.1]` at line `55`, `Tier2Semantic`, and an
 * exact `omnicheck body -v <file>` verification command for external Tier-2 testing.
 */                                                                                                                  // | || [B.1] DOC_REC   ||
#[must_use]                                                                                                          // | || [B.1] MU_REC    ||
pub fn build_canonical_error_record() -> StructuredLogRecord {                                                       // | || [B.1] FN_REC    ||
    let code = OmniDiagCode::error(DiagDomain::Body, 302);                                                           // | || [B.1] REC_CD    ||
    let ticket = DarRepairTicket::new(                                                                               // | || [B.1] REC_T1    ||
        code,                                                                                                        // | || [B.1] REC_T2    ||
        DiagCoord {                                                                                                  // | || [B.1] REC_C1    ||
            block: Some(3),                                                                                          // | || [B.1] REC_C2    ||
            room: Some("B.1".to_string()),                                                                           // | || [B.1] REC_C3    ||
            line: Some(55),                                                                                          // | || [B.1] REC_C4    ||
            col: Some(12),                                                                                           // | || [B.1] REC_C5    ||
            z_zone: Some(0),                                                                                         // | || [B.1] REC_C6    ||
        },                                                                                                           // | || [B.1] REC_CE    ||
        DarRepairTier::Tier2Semantic,                                                                                // | || [B.1] REC_TR    ||
        "Add co-located DOC header to room B.1",                                                                     // | || [B.1] REC_HNT   ||
        Some("omnicheck body -v <file>".to_string()),                                                                // | || [B.1] REC_CMD   ||
    );                                                                                                               // | || [B.1] REC_TE    ||
    StructuredLogRecord {                                                                                            // | || [B.1] REC_R1    ||
        level: DiagLevel::Error,                                                                                     // | || [B.1] REC_R2    ||
        target: "src/core.rs".to_string(),                                                                           // | || [B.1] REC_R3    ||
        line: Some(55),                                                                                              // | || [B.1] REC_R4    ||
        message: "missing DOC header".to_string(),                                                                   // | || [B.1] REC_R5    ||
        code: Some(code),                                                                                            // | || [B.1] REC_R6    ||
        dar_ticket: Some(ticket),                                                                                    // | || [B.1] REC_R7    ||
    }                                                                                                                // | || [B.1] REC_END   ||
}                                                                                                                    // | || [B.1] FN_RECE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Adversarial Fault Vector Builders | Z=0 FAULT_VECTORS ]-------------------------------------+ || [B.2] FAULTS    ||
// || | DOC: WHAT - Synthesizes corrupted Tryte5 codes, blank-hint DAR tickets, and blank-target log records.           | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves `A.5` Proof Sheets withhold `earned_baton == 0` and short-circuit downward on every fault.   | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Deterministic builders with zero I/O or global state, consumed by Never-Fail & Proof oracles.       | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Negative Fault-Injection Builders ([MIN/REQ]) ]---------------------------------------------------- | || [B.2.1] FAULT_FN||
// || | - - [ Group B.2.1.a: Bad-Tryte5 Code, Blank-Hint Ticket & Corrupted Log Fixtures ] - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Builds an adversarial [`OmniDiagCode`] carrying out-of-band Tryte5 octet `242` (`E-CORE-0101`).
 */                                                                                                                  // | || [B.2] DOC_BT5   ||
#[must_use]                                                                                                          // | || [B.2] MU_BT5    ||
pub const fn build_corrupted_tryte5_code() -> OmniDiagCode {                                                         // | || [B.2] FN_BT5    ||
    OmniDiagCode {                                                                                                   // | || [B.2] BT5_1     ||
        level: DiagLevel::Error,                                                                                     // | || [B.2] BT5_2     ||
        domain: DiagDomain::Core,                                                                                    // | || [B.2] BT5_3     ||
        subcode: 101,                                                                                                // | || [B.2] BT5_4     ||
        tryte5_trunk: 242,                                                                                           // | || [B.2] BT5_5     ||
    }                                                                                                                // | || [B.2] BT5_E     ||
}                                                                                                                    // | || [B.2] FN_BT5E   ||
/**
 * Builds an adversarial [`DarRepairTicket`] wrapping a corrupted Tryte5 code (`E-CORE-0101`).
 *
 * Exercises downward fail-fast short-circuiting from Rung-1B (`dar_ticket`) into Rung-1A (`codes`).
 */                                                                                                                  // | || [B.2] DOC_BTK   ||
#[must_use]                                                                                                          // | || [B.2] MU_BTK    ||
pub fn build_corrupted_ticket_for_short_circuit() -> DarRepairTicket {                                               // | || [B.2] FN_BTK    ||
    DarRepairTicket::mechanical(                                                                                     // | || [B.2] BTK_1     ||
        build_corrupted_tryte5_code(),                                                                               // | || [B.2] BTK_2     ||
        DiagCoord::in_block_room(1, "M.7", Some(10), Some(-1)),                                                      // | || [B.2] BTK_3     ||
        "Should short-circuit on Rung-1A bad Tryte5 baton withholding",                                              // | || [B.2] BTK_4     ||
    )                                                                                                                // | || [B.2] BTK_E     ||
}                                                                                                                    // | || [B.2] FN_BTKE   ||
/**
 * Builds an adversarial [`StructuredLogRecord`] with empty target (`E-CORE-0301`) and blank hint.
 */                                                                                                                  // | || [B.2] DOC_BLG   ||
#[must_use]                                                                                                          // | || [B.2] MU_BLG    ||
pub fn build_corrupted_log_record() -> StructuredLogRecord {                                                         // | || [B.2] FN_BLG    ||
    let tkt = DarRepairTicket::covenant_locked(DIAG_DAR_EMPTY_HINT, DiagCoord::at_line(9), "  ");                    // | || [B.2] BLG_1     ||
    StructuredLogRecord::new(DiagLevel::Error, "  ", None, "blank target").with_dar(tkt)                             // | || [B.2] BLG_2     ||
}                                                                                                                    // | || [B.2] FN_BLGE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Deterministic Proof-Sheet & Contract Oracle Predicates | Z=0 ORACLE ]-------------------------+ || [B.3] ORACLE    ||
// || | DOC: WHAT - Verifies `codes`, `dar_ticket`, `log_msg`, and `error/mod` Proof Sheets + baton interlocks cleanly. | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Concentrates verification predicates in Block 3 so Block 4 `#[test]`s and `A.5` share one oracle.   | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Returns `UnitErrorStatus` (`Proceed` on full parity, `Rollback` on `E-TEST-0401`/`E-TEST-0402`).    | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Rung-1 Code, Ticket, Log & Hub Proof-Sheet Oracles ([MIN/REQ]) ]----------------------------------- | || [B.3.1] ORACLE_F||
// || | - - [ Group B.3.1.a: Nominal Baton Release & Downward Fail-Fast Oracles ] - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Verifies Rung-1A `codes_static_proof` and `codes_proof_sheet` across nominal and fault vectors.
 *
 * # Diagnostic & DAR Codes
 * - Returns `UnitErrorStatus::Proceed` (`T-TEST-0400`) when nominal baton releases and bad Tryte5
 *   withholds `earned_baton == 0` with `escalation_code == 101`.
 * - Returns `UnitErrorStatus::Rollback` (`E-TEST-0402`) on any Proof Sheet contract drift.
 */                                                                                                                  // | || [B.3] DOC_OC    ||
#[must_use]                                                                                                          // | || [B.3] MU_OC     ||
pub fn verify_codes_proof_oracle() -> UnitErrorStatus {                                                              // | || [B.3] FN_OC     ||
    let ok_code = OmniDiagCode::error(DiagDomain::Metadata, 101);                                                    // | || [B.3] OC_OKC    ||
    let ok_ps = codes_proof_sheet(Some(&ok_code));                                                                   // | || [B.3] OC_OKPS   ||
    let bad_code = build_corrupted_tryte5_code();                                                                    // | || [B.3] OC_BADC   ||
    let bad_ps = codes_proof_sheet(Some(&bad_code));                                                                 // | || [B.3] OC_BADPS  ||
    if !codes_static_proof()                                                                                         // | || [B.3] OC_C1     ||
        || ok_ps.validity != 1                                                                                       // | || [B.3] OC_C2     ||
        || ok_ps.soundness != 1                                                                                      // | || [B.3] OC_C3     ||
        || ok_ps.criteria_mask != 0x000F                                                                             // | || [B.3] OC_C4     ||
        || ok_ps.escalation_code != 0                                                                                // | || [B.3] OC_C5     ||
        || (ok_ps.earned_baton >> 16) != CODES_BATON_BIT                                                             // | || [B.3] OC_C6     ||
        || bad_ps.validity != -1                                                                                     // | || [B.3] OC_C7     ||
        || bad_ps.earned_baton != 0                                                                                  // | || [B.3] OC_C8     ||
        || bad_ps.escalation_code != 101                                                                             // | || [B.3] OC_C9     ||
    {                                                                                                                // | || [B.3] OC_CB     ||
        return UnitErrorStatus::Rollback;                                                                            // | || [B.3] OC_ERR    ||
    }                                                                                                                // | || [B.3] OC_CE     ||
    UnitErrorStatus::Proceed                                                                                       // ==| || [B.3] OC_OK     ||
}                                                                                                                    // | || [B.3] FN_OCE    ||
/**
 * Verifies Rung-1B/1C/1D Proof Sheet baton interlocks and downward fail-fast short-circuiting.
 *
 * Proves nominal `dar_ticket_proof_sheet`, `log_msg_proof_sheet`, and `error_proof_sheet` release
 * non-zero batons (`0x02`, `0x04`, `0x0002`), while corrupted lower-rung inputs short-circuit
 * immediately (`earned_baton == 0`, exact upstream `escalation_code`).
 */                                                                                                                  // | || [B.3] DOC_OH    ||
#[must_use]                                                                                                          // | || [B.3] MU_OH     ||
pub fn verify_ticket_log_hub_proof_oracle() -> UnitErrorStatus {                                                     // | || [B.3] FN_OH     ||
    let rec = build_canonical_error_record();                                                                        // | || [B.3] OH_REC    ||
    let d_ok = dar_ticket_proof_sheet(rec.dar_ticket.as_ref());                                                      // | || [B.3] OH_DOK    ||
    let l_ok = log_msg_proof_sheet(Some(&rec));                                                                      // | || [B.3] OH_LOK    ||
    let h_ok = error_proof_sheet(ERROR_FULL_MASK);                                                                   // | || [B.3] OH_HOK    ||
    let d_sc = dar_ticket_proof_sheet(Some(&build_corrupted_ticket_for_short_circuit()));                            // | || [B.3] OH_DSC    ||
    let l_bad = log_msg_proof_sheet(Some(&build_corrupted_log_record()));                                            // | || [B.3] OH_LBAD   ||
    let h_zero = error_proof_sheet(0);                                                                               // | || [B.3] OH_HZ     ||
    if (d_ok.earned_baton >> 16) != DAR_TICKET_BATON_BIT                                                             // | || [B.3] OH_C1     ||
        || (l_ok.earned_baton >> 16) != LOG_MSG_BATON_BIT                                                            // | || [B.3] OH_C2     ||
        || (h_ok.earned_baton >> 16) != ERROR_CRATE_BATON_RUNG1                                                      // | || [B.3] OH_C3     ||
        || d_sc.earned_baton != 0                                                                                    // | || [B.3] OH_C4     ||
        || d_sc.escalation_code != 101                                                                               // | || [B.3] OH_C5     ||
        || l_bad.earned_baton != 0                                                                                   // | || [B.3] OH_C6     ||
        || l_bad.escalation_code != 301                                                                              // | || [B.3] OH_C7     ||
        || h_zero.earned_baton != 0                                                                                  // | || [B.3] OH_C8     ||
        || h_zero.escalation_code != 1                                                                               // | || [B.3] OH_C9     ||
    {                                                                                                                // | || [B.3] OH_CB     ||
        return UnitErrorStatus::Rollback;                                                                            // | || [B.3] OH_ERR    ||
    }                                                                                                                // | || [B.3] OH_CE     ||
    UnitErrorStatus::Proceed                                                                                       // ==| || [B.3] OH_OK     ||
}                                                                                                                    // | || [B.3] FN_OHE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Prepares repeatable clean and broken error samples before the four test checks run.    : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Keeps nominal fixtures, negative fault vectors, and Proof Sheet oracles cleanly  : || [B.4] INTERMED  ||
// ||   :   inside Block 3 so Block 4 owns every `#[test]` attribute without boilerplate duplication.                   : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep, zero-unsafe `rust_body.unit_test` verifying both upward O(1)  : || [B.4] ENGINE    ||
// ||   :   earned-baton release and downward fail-fast withholding with strict `no_leak=true` separation.              : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.unit_test | archetype=verification_probe | subsystems=3 | zero_deps=true       : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                         : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=3                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Tier-2 Error 4x4 Bench  | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Tier-2 Error Unit 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]-----------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.unit_test : External Tier-2 unit-suite bench, Signal Triad, 4 `#[test]`s & Proof Sheet.    | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 compile-time calipers pinning Rev 5, Tryte5 bounds, `ERROR_SEALED` & PODs. | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `unit_error_self_audit` exercising both Proof Sheet oracles cleanly.         | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `unit_error_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP` pointers.   | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4 live `#[test]` functions (Always Pass / Never Fail / Invariants / Emerge). | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `unit_error_proof_sheet` (16B POD, 1x eval, baton `0x0002`).      | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`archetype=rust_unit_suite`).          | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED (0400) | 0:AWAIT | -1:ROLLBACK (E-TEST-0401/0402) | NULL:HALT (E-TEST-0403).           | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (6 Compile-Time Suite Calipers) | Z=0 CALIBERS ]----------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 6 compile-time assertions for Rev 5, Tryte5 bounds, `ERROR_SEALED` & 12B/16B POD sizes.       | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Fails compilation immediately if Rung-1 `src/error/` seals or POD layouts ever drift.               | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Zero runtime cost; evaluated by `rustc` before any Tier-2 `#[test]` case runs.                      | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Seal, Corridor & POD Layout Calipers ([MIN/REQ]) ]------------------------------------------ | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Compile-Time Tier-2 Error Suite Invariants ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(UNIT_ERROR_REV == 5 && UNIT_ERROR_BATON_BIT == 0x0002);                                      // ==| || [A.1] REV_PIN   ||
const _: () = assert!(TRYTE5_TRUNK_MIN == 243 && TRYTE5_TRUNK_MAX == 255);                                         // ==| || [A.1] T5_PIN    ||
const _: () = assert!(ERROR_SEALED == 1 && ERROR_FULL_MASK == 0x07);                                               // ==| || [A.1] SEAL_PIN  ||
const _: () = assert!(core::mem::size_of::<UnitErrorFlightCard>() == 12);                                          // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<UnitErrorProofSheet>() == 16);                                          // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (UnitErrorStatus::Proceed as i8) == 1 && (UnitErrorStatus::Await as i8) == 0                                     // | || [A.1] T4_POS    ||
        && (UnitErrorStatus::Rollback as i8) == -1 && (UnitErrorStatus::Halt as i8) == -2                            // | || [A.1] T4_NEG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Suite Self-Audit) | Z=0 RUNTIME PROBE ]-------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `unit_error_self_audit` verifying Rung-1 `error_self_audit` and Block 3 Proof Sheet oracles.   | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guards against vacuous external tests that pass silently when Rung-1 baton interlocks break.        | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive check consumed 1x by `unit_error_proof_sheet` and Block 4 `#[test]` verification.   | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Suite Oracle & Rung-1 Self-Audit Probe ([MIN/REQ]) ]----------------------------------------------- | || [A.2.1] PROBE   ||
// || | - - [ Group A.2.1.a: External Rung-1 & Proof-Sheet Oracle Verification ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Executes non-destructive Tier-2 suite self-audit across Rung-1 `error_self_audit` & oracles.
 *
 * # Errors
 * Returns `Err("[E-TEST-0403] ...")` if `error_self_audit()` fails, or `Err("[E-TEST-0402] ...")`
 * if either Proof Sheet baton oracle detects a contract mismatch.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn unit_error_self_audit() -> Result<(), &'static str> {                                                         // | || [A.2] SELF      ||
    if error_self_audit().is_err() {                                                                                 // | || [A.2] SA_UP     ||
        return Err("[E-TEST-0403] unit::error self-audit failed: src/error self-audit failed");                      // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_UPE    ||
    if verify_codes_proof_oracle() != UnitErrorStatus::Proceed                                                       // | || [A.2] SA_C1     ||
        || verify_ticket_log_hub_proof_oracle() != UnitErrorStatus::Proceed                                          // | || [A.2] SA_C2     ||
    {                                                                                                                // | || [A.2] SA_CB     ||
        return Err("[E-TEST-0402] unit::error self-audit failed: Proof Sheet baton oracle drift");                   // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `unit_error_triad_gate` (`Catch`/`Throw`/`Tripwire`) and maps 4-Signal Quad + `DAR_MAP`.       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) when suite invariants drift before reporting Tier-2 unit readiness.           | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Runs `unit_error_self_audit()` and checks `error_proof_sheet(ERROR_FULL_MASK)` cleanly.             | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Suite Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------ | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the Tier-2 unit-suite Signal Triad gate returning [`UnitErrorStatus`].
 *
 * # Diagnostic & DAR Codes
 * - Self-audit failure -> `UnitErrorStatus::Halt` (`[E-TEST-0403 | Tryte5 243/0xF3 Halt]`)
 * - Missing hub baton -> `UnitErrorStatus::Rollback` (`[E-TEST-0402 | Tryte5 251/0xFB]`)
 * - All oracles and hub baton green -> `UnitErrorStatus::Proceed` (`[T-TEST-0400]`)
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] TG_MU     ||
pub fn unit_error_triad_gate() -> UnitErrorStatus {                                                                  // | || [A.3] TRIAD_FN  ||
    if unit_error_self_audit().is_err() {                                                                            // | || [A.3] GATE_WIRE ||
        return UnitErrorStatus::Halt;                                                                                // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    let hub_ps = error_proof_sheet(ERROR_FULL_MASK);                                                                 // | || [A.3] HUB_PS    ||
    if hub_ps.earned_baton == 0 {                                                                                    // | || [A.3] HUB_CHK   ||
        return UnitErrorStatus::Rollback;                                                                            // | || [A.3] HUB_RB    ||
    }                                                                                                                // | || [A.3] HUB_END   ||
    UnitErrorStatus::Proceed                                                                                       // ==| || [A.3] EVAL_RET  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Unit-Suite Signal Semantics                         | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_seal_pins@R20 | A.2=proof_oracles@R10 | A.3=triad_gate@R15 | A.4=four_sec_tests@R5           | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Live Four-Section External Unit Tests | Z=0 UNIT_TESTS ]--------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Executes all 4 canonical `#[test]` sections covering codes, DAR tickets, logs & Proof Sheets.       | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Lockstep 1:1 external coverage ensures public API & Proof Sheet baton contracts hold under Cargo.   | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Executed directly by `cargo test --test unit_tests error::` with zero test leakage outside Block 4. | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section External Unit Test Functions ([STD]) ]------------------------------------------------ | || [A.4.1] UNIT_FNS||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[test]                                                                                                              // | || [A.4] T1_ATTR   ||
fn test_unit_error_sec1_always_pass_code_ticket_and_log() {                                                          // | || [A.4] SEC1_PASS ||
    let rec = build_canonical_error_record();                                                                        // | || [A.4] T1_REC    ||
    let code = rec.code.expect("canonical fixture includes code");                                                   // | || [A.4] T1_CD     ||
    assert_eq!(code.format_tag(), "E-BODY-0302");                                                                    // | || [A.4] T1_TAG    ||
    assert_eq!(                                                                                                      // | || [A.4] T1_ASC0   ||
        rec.format_ascii(),                                                                                          // | || [A.4] T1_ASC1   ||
        "[ERR E-BODY-0302] src/core.rs:55 [B3:B.1]: missing DOC header"                                              // | || [A.4] T1_ASC2   ||
    );                                                                                                               // | || [A.4] T1_ASC3   ||
    assert!(rec.format_json().contains("\"tryte5\":244"));                                                           // | || [A.4] T1_JSN    ||
    let meta = OmniDiagCode::error(DiagDomain::Metadata, 101);                                                       // | || [A.4] T1_META   ||
    assert_eq!(meta.tryte5_trunk, Tryte5Trunk::TrapParityCrc.as_u8());                                               // | || [A.4] T1_T5     ||
    let c_card = codes_flight_card(Some(&meta));                                                                     // | || [A.4] T1_CC     ||
    let d_card = dar_ticket_flight_card(rec.dar_ticket.as_ref());                                                    // | || [A.4] T1_DC     ||
    let l_card = log_msg_flight_card(Some(&rec));                                                                    // | || [A.4] T1_LC     ||
    assert!(can_commit_codes_card(&c_card));                                                                         // | || [A.4] T1_CCOK   ||
    assert!(commit_diag_tag(&c_card, &meta).is_ok());                                                                // | || [A.4] T1_CDG    ||
    assert!(can_commit_dar_card(&d_card));                                                                           // | || [A.4] T1_DCOK   ||
    assert!(commit_dar_ticket(&d_card, rec.dar_ticket.as_ref().unwrap()).is_ok());                                   // | || [A.4] T1_DDG    ||
    assert!(can_commit_log_card(&l_card));                                                                           // | || [A.4] T1_LCOK   ||
    assert_eq!(commit_log_ascii(&l_card, &rec), Ok(rec.format_ascii()));                                             // | || [A.4] T1_LCA    ||
    assert_eq!(commit_log_json(&l_card, &rec), Ok(rec.format_json()));                                               // | || [A.4] T1_LCJ    ||
}                                                                                                                    // | || [A.4] T1_END    ||
#[test]                                                                                                              // | || [A.4] T2_ATTR   ||
fn test_unit_error_sec2_never_fail_rejects_bad_bounds_and_escapes() {                                                // | || [A.4] SEC2_FAIL ||
    assert!(!is_valid_tryte5_trunk(0));                                                                              // | || [A.4] T2_Z      ||
    assert!(!is_valid_tryte5_trunk(242));                                                                            // | || [A.4] T2_242    ||
    assert!(!is_valid_block_index(0));                                                                               // | || [A.4] T2_B0     ||
    assert!(!is_valid_block_index(6));                                                                               // | || [A.4] T2_B6     ||
    assert_eq!(escape_json_ascii("x\"y\\z\n"), "x\\\"y\\\\z\\n");                                                    // | || [A.4] T2_ESC    ||
    let bad_c = codes_proof_sheet(Some(&build_corrupted_tryte5_code()));                                             // | || [A.4] T2_BC     ||
    let bad_d = dar_ticket_proof_sheet(Some(&build_corrupted_ticket_for_short_circuit()));                           // | || [A.4] T2_BD     ||
    let bad_l = log_msg_proof_sheet(Some(&build_corrupted_log_record()));                                            // | || [A.4] T2_BL     ||
    assert_eq!(bad_c.earned_baton, 0);                                                                               // | || [A.4] T2_BC0    ||
    assert_eq!(bad_c.escalation_code, 101);                                                                          // | || [A.4] T2_BCE    ||
    assert_eq!(bad_d.earned_baton, 0);                                                                               // | || [A.4] T2_BD0    ||
    assert_eq!(bad_d.escalation_code, 101);                                                                          // | || [A.4] T2_BDE    ||
    assert_eq!(bad_l.earned_baton, 0);                                                                               // | || [A.4] T2_BL0    ||
    assert_eq!(bad_l.escalation_code, 301);                                                                          // | || [A.4] T2_BLE    ||
}                                                                                                                    // | || [A.4] T2_END    ||
#[test]                                                                                                              // | || [A.4] T3_ATTR   ||
fn test_unit_error_sec3_invariants_tryte5_and_id() {                                                                 // | || [A.4] SEC3_INV  ||
    assert_eq!(TRYTE5_TRUNK_MIN, 243);                                                                               // | || [A.4] T3_MIN    ||
    assert_eq!(TRYTE5_TRUNK_MAX, 255);                                                                               // | || [A.4] T3_MAX    ||
    assert_eq!(ERROR_MODULE_ID, "omnicode.track7.validator.omnicheck.error");                                        // | || [A.4] T3_EID    ||
    assert_eq!(DIAG_BUILD_MODA_PROCEED.format_tag(), "I-SEAL-0001");                                                 // | || [A.4] T3_B1     ||
    assert_eq!(DIAG_BUILD_MODA_PROCEED.tryte5_trunk, 246);                                                           // | || [A.4] T3_B1T    ||
    assert_eq!(DIAG_BUILD_MODB_AWAIT.format_tag(), "I-SEAL-0002");                                                   // | || [A.4] T3_B2     ||
    assert_eq!(DIAG_BUILD_MODB_AWAIT.tryte5_trunk, 245);                                                             // | || [A.4] T3_B2T    ||
    assert_eq!(DIAG_BUILD_BAD_SUFFIX.format_tag(), "E-SEAL-0003");                                                   // | || [A.4] T3_B3     ||
    assert_eq!(DIAG_BUILD_BAD_SUFFIX.tryte5_trunk, 251);                                                             // | || [A.4] T3_B3T    ||
    assert_eq!(DIAG_BUILD_DIR_COLLIDE.format_tag(), "E-SEAL-0004");                                                  // | || [A.4] T3_B4     ||
    assert_eq!(DIAG_BUILD_DIR_COLLIDE.tryte5_trunk, 248);                                                            // | || [A.4] T3_B4T    ||
    assert_eq!(DIAG_BUILD_PATH_TRAVERSAL.format_tag(), "E-CLI-0005");                                                // | || [A.4] T3_B5     ||
    assert_eq!(DIAG_BUILD_PATH_TRAVERSAL.tryte5_trunk, 255);                                                         // | || [A.4] T3_B5T    ||
    assert_eq!(DIAG_BUILD_PREFLIGHT_HALT.format_tag(), "E-CLI-0006");                                                // | || [A.4] T3_B6     ||
    assert_eq!(DIAG_BUILD_PREFLIGHT_HALT.tryte5_trunk, 243);                                                         // | || [A.4] T3_B6T    ||
    assert_eq!(omnicheck::error::ALL_RUNG8_TRACK_DIAG_CODES.len(), 28);                                              // | || [A.4] T3_R8N    ||
    assert_eq!(omnicheck::error::ALL_RUNG7A_FMT_DIAG_CODES.len(), 28);                                               // | || [A.4] T3_F7N    ||
    assert_eq!(omnicheck::error::DIAG_TRCK_TYPES_POLICY_DRIFT.format_tag(), "E-TRCK-0101");                          // | || [A.4] T3_TR1    ||
    assert_eq!(omnicheck::error::DIAG_FMT_ENGINE_TIER3_LOCKED.format_tag(), "E-FMT-0601");                           // | || [A.4] T3_FM6    ||
    assert_eq!(UNIT_ERROR_MODULE_ID, "omnicode.track7.validator.omnicheck.tests.unit.error");                        // | || [A.4] T3_UID    ||
}                                                                                                                    // | || [A.4] T3_END    ||
#[test]                                                                                                              // | || [A.4] T4_ATTR   ||
fn test_unit_error_sec4_emergence_proof_sheet_baton_and_readiness() {                                                // | || [A.4] SEC4_EMER ||
    let hub = error_flight_card();                                                                                   // | || [A.4] T4_HUB    ||
    let suite_ps = unit_error_proof_sheet();                                                                         // | || [A.4] T4_SPS    ||
    let suite_card = unit_error_flight_card();                                                                       // | || [A.4] T4_SFC    ||
    assert!(error_self_audit().is_ok());                                                                             // | || [A.4] T4_ESA    ||
    assert!(is_error_ready() && error_status() == "READY");                                                          // | || [A.4] T4_ERDY   ||
    assert_eq!(error_active_mask(), ERROR_FULL_MASK);                                                                // | || [A.4] T4_EMSK   ||
    assert_eq!(project_error_hub_rail(&hub), "CLEAR:PROCEED");                                                       // | || [A.4] T4_HR     ||
    assert!(can_commit_error_hub(&hub));                                                                             // | || [A.4] T4_HC     ||
    assert_eq!(commit_error_rung_baton(&hub), Ok(ERROR_CRATE_BATON_RUNG1));                                          // | || [A.4] T4_HB     ||
    assert_eq!(project_codes_diag_tag(&codes_flight_card(None)), "I-CORE-0100");                                     // | || [A.4] T4_PC     ||
    assert_eq!(project_dar_diag_tag(&dar_ticket_flight_card(None)), "I-CORE-0200");                                  // | || [A.4] T4_PD     ||
    assert_eq!(project_log_diag_tag(&log_msg_flight_card(None)), "I-CORE-0300");                                     // | || [A.4] T4_PL     ||
    assert_eq!(unit_error_triad_gate(), UnitErrorStatus::Proceed);                                                   // | || [A.4] T4_TG     ||
    assert_eq!(suite_ps.validity, 1);                                                                                // | || [A.4] T4_SV     ||
    assert_eq!(suite_ps.soundness, 1);                                                                               // | || [A.4] T4_SS     ||
    assert_eq!(suite_ps.criteria_mask, 0x000F);                                                                      // | || [A.4] T4_SM     ||
    assert_eq!(suite_ps.escalation_code, 0);                                                                         // | || [A.4] T4_SE     ||
    assert_eq!(suite_ps.earned_baton >> 16, UNIT_ERROR_BATON_BIT);                                                   // | || [A.4] T4_SB     ||
    assert_eq!(project_unit_error_double_rail(&suite_card), "CLEAR:PROCEED");                                        // | || [A.4] T4_DR     ||
    assert_eq!(project_unit_error_tryte5(&suite_card), Tryte5Trunk::Proceed.as_u8());                                // | || [A.4] T4_T5     ||
    assert!(can_commit_unit_error(&suite_card));                                                                     // | || [A.4] T4_CC     ||
    assert_eq!(commit_unit_error_verdict(&suite_card), Ok(UNIT_ERROR_BATON_BIT));                                    // | || [A.4] T4_CV     ||
    assert!(is_unit_error_ready() && unit_error_status() == "READY");                                                // | || [A.4] T4_UR     ||
}                                                                                                                    // | || [A.4] T4_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Tier-2 Unit Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `UnitErrorProofSheet` evaluating Sec 1..Sec 4 once (`1x`) + Rung-1 baton relay.     | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Proves the Tier-2 test bench itself earns a physical baton before Block 5 certifies readiness.      | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `C.1` (`unit_error_flight_card`) & `C.4` (`can_commit_unit_error`).          | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Unit-Suite Proof Sheet Synthesizer ([STD]) ]----------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `unit_error_proof_sheet` & Baton Interlock ] - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates Tier-2 suite criteria once (`1x`) and synthesizes a 16-byte [`UnitErrorProofSheet`].
 *
 * Checks static Rung-1 seals (Sec 1), `unit_error_self_audit` (Sec 2), `error_proof_sheet`
 * earned-baton interlock (Sec 3), and emergent readiness (Sec 4) in a single pass. Releases a
 * non-zero `earned_baton` strictly when `validity > 0` and `t4_verdict >= 0`.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn unit_error_proof_sheet() -> UnitErrorProofSheet {                                                             // | || [A.5] FN_PS     ||
    let sec1: i8 = if ERROR_SEALED == 1 && codes_static_proof() { 1 } else { -2 };                                   // | || [A.5] PS_S1     ||
    let sec2: i8 = if unit_error_self_audit().is_ok() { 1 } else { -2 };                                             // | || [A.5] PS_S2     ||
    let hub_ps = error_proof_sheet(ERROR_FULL_MASK);                                                                 // | || [A.5] PS_HUB    ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 && hub_ps.earned_baton != 0 {                                             // | || [A.5] PS_S3A    ||
        UnitErrorStatus::Proceed as i8                                                                               // | || [A.5] PS_S3B    ||
    } else if sec1 <= 0 || sec2 <= 0 {                                                                               // | || [A.5] PS_S3C    ||
        UnitErrorStatus::Halt as i8                                                                                  // | || [A.5] PS_S3D    ||
    } else {                                                                                                         // | || [A.5] PS_S3E    ||
        UnitErrorStatus::Rollback as i8                                                                              // | || [A.5] PS_S3F    ||
    };                                                                                                               // | || [A.5] PS_S3G    ||
    let sec4: i8 = if sec1 > 0 && sec2 > 0 && sec3 >= 0 { 1 } else { sec3 };                                         // | || [A.5] PS_S4     ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if sec1 >= 0 { mask |= 0x0001; }                                                                                 // | || [A.5] PS_M1     ||
    if sec2 >= 0 { mask |= 0x0002; }                                                                                 // | || [A.5] PS_M2     ||
    if sec3 >= 0 { mask |= 0x0004; }                                                                                 // | || [A.5] PS_M3     ||
    if sec4 >= 0 { mask |= 0x0008; }                                                                                 // | || [A.5] PS_M4     ||
    let mut t4 = sec1;                                                                                               // | || [A.5] PS_T0     ||
    if sec2 < t4 { t4 = sec2; }                                                                                      // | || [A.5] PS_T1     ||
    if sec3 < t4 { t4 = sec3; }                                                                                      // | || [A.5] PS_T2     ||
    if sec4 < t4 { t4 = sec4; }                                                                                      // | || [A.5] PS_T3     ||
    let validity: i8 = if mask == 0x000F && t4 >= 0 {                                                                // | || [A.5] PS_V1     ||
        1                                                                                                            // | || [A.5] PS_V2     ||
    } else if mask == 0x000F {                                                                                       // | || [A.5] PS_V3     ||
        -2                                                                                                           // | || [A.5] PS_V4     ||
    } else {                                                                                                         // | || [A.5] PS_V5     ||
        -1                                                                                                           // | || [A.5] PS_V6     ||
    };                                                                                                               // | || [A.5] PS_VE     ||
    let soundness: i8 = if validity == 1 && t4 == 1 {                                                                // | || [A.5] PS_N1     ||
        1                                                                                                            // | || [A.5] PS_N2     ||
    } else if validity == 1 && t4 == 0 {                                                                             // | || [A.5] PS_N3     ||
        0                                                                                                            // | || [A.5] PS_N4     ||
    } else {                                                                                                         // | || [A.5] PS_N5     ||
        -1                                                                                                           // | || [A.5] PS_N6     ||
    };                                                                                                               // | || [A.5] PS_NE     ||
    let escalation_code: u16 = if validity > 0 {                                                                     // | || [A.5] PS_E0     ||
        0                                                                                                            // | || [A.5] PS_E1     ||
    } else if sec1 <= 0 || sec2 <= 0 {                                                                               // | || [A.5] PS_E2     ||
        403                                                                                                          // | || [A.5] PS_E3     ||
    } else {                                                                                                         // | || [A.5] PS_E4     ||
        402                                                                                                          // | || [A.5] PS_E5     ||
    };                                                                                                               // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (UNIT_ERROR_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                 // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    UnitErrorProofSheet {                                                                                            // | || [A.5] PS_LIT    ||
        earned_baton,                                                                                                // | || [A.5] PS_LB     ||
        criteria_mask: mask,                                                                                         // | || [A.5] PS_LM     ||
        escalation_code,                                                                                             // | || [A.5] PS_LE     ||
        sec1_verify: sec1,                                                                                           // | || [A.5] PS_L1     ||
        sec2_validate: sec2,                                                                                         // | || [A.5] PS_L2     ||
        sec3_triad: sec3,                                                                                            // | || [A.5] PS_L3     ||
        sec4_emerge: sec4,                                                                                           // | || [A.5] PS_L4     ||
        validity,                                                                                                    // | || [A.5] PS_LV     ||
        soundness,                                                                                                   // | || [A.5] PS_LS     ||
        t4_verdict: t4,                                                                                              // | || [A.5] PS_LT     ||
        reserved: 0,                                                                                                 // | || [A.5] PS_LP     ||
    }                                                                                                                // | || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Runs all four check groups automatically so error-code bugs never slip out quietly.    : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Houses 6 static calipers, `unit_error_self_audit`, Signal Triad, DAR_MAP, 4      : || [A.6] INTERMED  ||
// ||   :   `#[test]` functions & executable `unit_error_proof_sheet` inside Block 4 with zero test leakage outside.    : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep external Rust 2024 Tier-2 mirror (`rust_unit_suite`) proving   : || [A.6] ENGINE    ||
// ||   :   1:1 Rung-1 `src/error/` parity, baton release, fail-fast withholding & closing telemetry under `cargo test`.: || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.unit_test | archetype=rust_unit_suite | domain=tests | subsystems=3          : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=6 | self_audit=true             : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ unit_tests=4 | four_sections=true | live_assertions=true | proof_sheet=true | dar_table=true : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ dar_cell=true | signal_triad=true | t4_tripwires=true | bounds_checked=true                  : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ non_destructive=true | no_leak=true | audience=tri | schema_tier=standard                    : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ subsections=5 | groups=5                                                                     : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.unit_test | role=unit_test_suite | AUDIT --> CLOSING) | Z=0 PORT ]---+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Suite Readiness : `unit_error_flight_card`, `is_unit_error_ready` (`main` OMITTED). | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors  : Live Double-Rail & Tryte5 projectors + 4 safe-stop positions.     | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Suite Seal      : `UNIT_ERROR_MODULE_ID`, `UNIT_ERROR_SEALED` & Block 4 A.5 ref.    | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate     : `can_commit_unit_error`, `commit_unit_error_verdict` & contract.  | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd  : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Suite Flight Card & Readiness Port (`main()` [OMITTED]) | Z=0 EXEC ]---------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Publishes `unit_error_flight_card`, `is_unit_error_ready` & `unit_error_status` from A.5 (`1x`).    | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Test binaries delegate `fn main()` to `cargo test` (`[OMITTED]`) while consuming A.5 Proof Sheets.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Single-pass `unit_error_proof_sheet()` call populates the 12B Flight Card without duplicate audits. | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Suite Flight Card & Harness Readiness Handshake ([MIN/REQ]) ]-------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Suite Rollup & Status Port ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * Populates a 12-byte stack [`UnitErrorFlightCard`] from Block 4 `A.5` [`unit_error_proof_sheet`].
 *
 * Evaluates Block 4 criteria once (`1x`) without re-running `unit_error_self_audit()`.
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn unit_error_flight_card() -> UnitErrorFlightCard {                                                             // | || [C.1] FN_FC     ||
    let ps = unit_error_proof_sheet();                                                                               // | || [C.1] FC_PS     ||
    UnitErrorFlightCard {                                                                                            // | || [C.1] FC_LIT    ||
        static_asserts: UNIT_ERROR_STATIC_ASSERTS,                                                                   // | || [C.1] FC_SA     ||
        unit_tests: UNIT_ERROR_TEST_COUNT,                                                                           // | || [C.1] FC_UT     ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        sections: UNIT_ERROR_SECTIONS,                                                                               // | || [C.1] FC_SEC    ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when this Tier-2 unit suite earns a non-zero baton via [`unit_error_proof_sheet`].
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_unit_error_ready() -> bool {                                                                               // | || [C.1] FN_RDY    ||
    unit_error_proof_sheet().earned_baton != 0                                                                       // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for lightweight Tier-2 harness diagnostics.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn unit_error_status() -> &'static str {                                                                         // | || [C.1] FN_STS    ||
    if is_unit_error_ready() { "READY" } else { "UNAVAILABLE" }                                                      // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || | NOTE (Test Harness): Custom `fn main()` is intentionally [OMITTED]; `cargo test` drives Block 4 `#[test]`s.     | || [C.1] OMIT_NOTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Live Double-Rail DAR Projectors | Z=0 PROJECT ]--------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `UnitErrorFlightCard` onto 4 safe-stop T4 exits, Double-Rail posture & Tryte5 octets.      | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - A red test triggers DAR `HALT:ROLLBACK` with exact Tryte5 coordinates instead of eroding checks.    | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors walk `Closing <-- Audit <-- Subject` onto `CLEAR/THROW/TRIP` & `243..=255`.        | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live Projectors ([MIN/REQ]) ]----------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Reverse-Walk Rails & Projection Functions ] - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( All 4 error unit sections green under `cargo test`; 12B Card & 16B Proof clear )    | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Optional/quarantined test vector paused calmly at Tryte5 245 pending review )       | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Failing assertion or Proof Sheet drift -> Closing <-- Audit DAR triage )            | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken static caliper or self-audit locks suite closed at Tryte5 243 )              | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`UnitErrorFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` posture label.
 *
 * # Diagnostic & DAR Mapping
 * - `macro_cpi <= 0` or `micro_si <= -2` -> `"TRIP:HALT"` (`E-TEST-0403`)
 * - `micro_si == -1` -> `"THROW:ROLLBACK"` (`E-TEST-0401` / `E-TEST-0402`)
 * - `micro_si == 0` -> `"CLEAR:AWAIT"` | `micro_si > 0` -> `"CLEAR:PROCEED"`
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_unit_error_double_rail(card: &UnitErrorFlightCard) -> &'static str {                            // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (UnitErrorStatus::Halt as i8) {                                       // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (UnitErrorStatus::Rollback as i8) {                                                   // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (UnitErrorStatus::Await as i8) {                                                      // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`UnitErrorFlightCard`] onto its Track 0 aligned Tryte5 sentinel octet (`243..=246`).
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_unit_error_tryte5(card: &UnitErrorFlightCard) -> u8 {                                           // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= (UnitErrorStatus::Halt as i8) {                                       // | || [C.2] PT5_H     ||
        Tryte5Trunk::Halt.as_u8()                                                                                    // | || [C.2] PT5_HR    ||
    } else if card.micro_si == (UnitErrorStatus::Rollback as i8) {                                                   // | || [C.2] PT5_R     ||
        Tryte5Trunk::Rollback.as_u8()                                                                                // | || [C.2] PT5_RR    ||
    } else if card.micro_si == (UnitErrorStatus::Await as i8) {                                                      // | || [C.2] PT5_A     ||
        Tryte5Trunk::Await.as_u8()                                                                                   // | || [C.2] PT5_AR    ||
    } else {                                                                                                         // | || [C.2] PT5_P     ||
        Tryte5Trunk::Proceed.as_u8()                                                                               // ==| || [C.2] PT5_PR    ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Suite Identity Seal & Earned Verification Baton | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `UNIT_ERROR_MODULE_ID` matching Block 1 `@id` and `UNIT_ERROR_SEALED` earned baton.       | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Pairs this Tier-2 external unit suite cleanly 1:1 with sealed Rung-1 `src/error/mod.rs`.            | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Suite Identity Constant & Verification Baton ([MIN/REQ]) ]----------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Suite ID & Baton Constant ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated unit-suite identity constant matching Block 1 `@id`.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const UNIT_ERROR_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.tests.unit.error";                       // | || [C.3] SEAL_ID   ||
/**
 * Earned compile-time verification baton certifying Block 1..5 suite closure cleanly (`1`).
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const UNIT_ERROR_SEALED: u32 = 1;                                                                              // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Suite Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces the Commit Law in live `const fn` (`can_commit_unit_error` & `commit_unit_error_verdict`). | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Ensures a Tier-2 unit suite releases its verification baton ONLY when all 4 sections hold cleanly.  | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_unit_error` checks POD pins in `const fn`; `commit_unit_error_verdict` emits `0x0002`.  | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Verification Baton Emitter ([STD]) ]---------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On Predicate & Atomic Tier-2 Baton Gate ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release Tier-2 baton `0x0002`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_unit_error(card: &UnitErrorFlightCard) -> bool {                                             // | || [C.4] FN_CAN    ||
    UNIT_ERROR_SEALED == 1                                                                                           // | || [C.4] CAN_SLD   ||
        && !UNIT_ERROR_MODULE_ID.is_empty()                                                                          // | || [C.4] CAN_ID    ||
        && card.static_asserts == UNIT_ERROR_STATIC_ASSERTS                                                          // | || [C.4] CAN_SA    ||
        && card.unit_tests == UNIT_ERROR_TEST_COUNT                                                                  // | || [C.4] CAN_UT    ||
        && card.sections == UNIT_ERROR_SECTIONS                                                                      // | || [C.4] CAN_SEC   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (UnitErrorStatus::Await as i8)                                                           // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_unit_error`] before releasing verification baton `0x0002`.
 *
 * # Errors
 * Returns `Err("E-TEST-0403")` on halt or `Err("E-TEST-0402")` on rollback when the Flight Card
 * fails commit verification.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_unit_error_verdict(card: &UnitErrorFlightCard) -> Result<u32, &'static str> {                    // | || [C.4] FN_CMT    ||
    if !can_commit_unit_error(card) {                                                                                // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (UnitErrorStatus::Halt as i8) {                                   // | || [C.4] CMT_H     ||
            return Err("E-TEST-0403");                                                                               // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        return Err("E-TEST-0402");                                                                                   // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(UNIT_ERROR_BATON_BIT)                                                                                       // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to DAR triage.         | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.unit_test | archetype=rust_test_suite | role=unit_test_suite               | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=test_harness | flight_card=true | readiness_probe=true | module_id=true            | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms all four error-test groups passed cleanly and stamps one readiness badge.     : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Delegates `main()` to `cargo test`, feeds `UnitErrorFlightCard` from Block 4     : || [C.5] INTERMED  ||
// ||   :   `A.5` Proof Sheet (`1x`), projects Double-Rail/Tryte5 & gates baton `0x0002` cleanly in `C.4`.              : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Lockstep Tier-2 external Rust 2024 unit mirror certifying Rung-1        : || [C.5] ENGINE    ||
// ||   :   `src/error/` Proof Sheet baton release, downward fail-fast withholding & ALGO-02 V2 3rd key closure.        : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : All 4 sections green; 12B Card, 16B Proof & baton `0x0002` certify Rung 1. : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Optional test slot holds calmly at Tryte5 245 without eroding assertions.  : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Red test isolates regression cleanly via `E-TEST-0401`/`0402` DAR triage.  : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken suite caliper or self-audit halts harness via `E-TEST-0403` (243).  : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Exodus 35:20 (open:WEB) [C10.121[00000]]                                                 : || [C.5] 3RD_KEY   ||
// ||   :   "All the congregation of the children of Israel departed from the presence of Moses."                       : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
