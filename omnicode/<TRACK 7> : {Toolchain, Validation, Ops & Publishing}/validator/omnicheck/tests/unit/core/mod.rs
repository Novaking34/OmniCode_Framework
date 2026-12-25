// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 7 Tier-2 Core Unit Suite          | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/tests/unit/core/mod.rs                                                       | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.tests.unit.core                                              | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Verification Floor - Tier-2 Isolated 1:1 Unit Mirror for `src/core.rs`                   | || [M.2] LAYER     ||
// || | @archetype     rust_unit_test | verification_probe | std_only | zero_deps | zero_unsafe | tier_1_working        | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_unit_test ] | Option A 143+1 LF = 144 B | Rust 2024                        | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-21                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-25                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Unit-Suite Seams ([MIN/REQ]) ]------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Track 7 Core Hygiene Kernel (`omnicheck::core`)                                         | || [M.4] SYSTEM    ||
// || | @role          Lockstep 1:1 External Unit Verification of `src/core.rs`, `HygieneRulers` & Proof Sheet          | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Tier-2 Unit Mirror)                               | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) isolated in-memory hygiene, mock-ruler, Tryte5 & earned-baton checks (`0x0008`)             | || [M.5] SCALE     ||
// || | @format        rust_vault_unit_test                                                                             | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 (Stage-1 gate) | IDEAL=4 (4-sec suite) | MAX=16B ProofSheet               | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests class:rust_metadata.unit_test schema_tier:standard                                  | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         tests_unit_of: src/core.rs | gated_by: common::screen_stage1_core | mounted_by: unit/main.rs     | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Zero external dev-dependencies, zero unsafe, and zero #[test] leakage outside Block 4.        | || [M.6] INVAR 2   ||
// || |                3. Gates Sec 1 on Stage-1 Clean Water Filter and verifies `HygieneRulers` without `RuleSet`.     | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Deuteronomy 26:16                                                                              : || [Z:-1] KJV (0)  ||
// ||   :   "This day the LORD thy God hath commanded thee to do these statutes and judgments: thou shalt therefore     : || [Z:-1] KJV_TXT  ||
// ||   :    keep and do them with all thine heart, and with all thy soul."                                             : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Acts 17:29                                                                                     : || [Z:-1] WEB (+1) ||
// ||   :   "Being then the offspring of God, we ought not to think that the Divine Nature is like gold, or silver,     : || [Z:-1] WEB_TXT  ||
// ||   :    or stone, engraved by art and design of man."                                                              : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C22.236[+++-+]] (Deuteronomy 26:16) | [C113.101[0-+-+]] (Acts 17:29) dual-witness coords      : || [Z:-1] ANCHOR   ||
// ||   : @principle     Isolated unit trials test every core hygiene ruler and Tryte5 diagnostic                       : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:73509f7b3fe03c3c8325d322:e7528499a63b8f4241955b2c5e822f5f9440373b4c8eec40      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Proves the core hygiene checker catches non-ASCII bytes, long lines, and bad block   : || [M.8] HUMAN     ||
// ||   :     banners at exact line coordinates using clear error codes before any higher auditor relies on it.         : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Mirrors `src/core.rs` 1:1 under `tests/unit/main.rs`, gating Sec 1 on Stage-1  : || [M.8] INTERMED  ||
// ||   :     `screen_stage1_core_baseline()` and testing custom `HygieneRulers` + `DIAG_CORE_*` without `RuleSet`.     : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Lockstep Tier-2 `rust_*.unit_test` certifying Rung-3 (`0x0008`,       : || [M.8] ENGINE    ||
// ||   :     cumulative `0x000F`) `HygieneRulers` cycle removal, `CoreProofSheet`, and `E-CORE-1001..1009` polarity.   : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.unit_test | modules=10 | tags=24 | seal=V2 | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, unit-test ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.         : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Tier-2 Core Unit-Suite Harness    | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Suite Doc | O.2 Imports | O.3 Pins | O.4 Card & Proof | O.5 Model | O.6 Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Tier-2 Core Unit Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.unit_test : External Tier-2 unit-test mirror exercising `omnicheck::core` public API.   | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Suite Rustdoc       : Multi-line `/*! ... */` header with suite diagnostic codes.          | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Crate Public Imports: Curated named imports from `crate::common`, `core`, `error`.         | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Vector & Rung Pins  : Rev 5, `0x0008` baton, `0x000F` rollup, section & test counts.       | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Status, Card & Proof: `UnitCoreStatus`, 12B `UnitCoreFlightCard` & 16B ProofSheet POD.     | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Suite Multi-Line Rustdoc Header | Z=0 THRESHOLD ]------------------------------------------------------+ || [O.1] SUITE_DOC ||
// || | DOC: WHAT - Documents the Tier-2 `tests/unit/core/mod.rs` mirror and its DAR diagnostic codes via `/*! */`.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps external test suites self-describing for humans, IDEs, and CPI-SI DAR triage agents.          | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses Option A multi-line `/*! ... */` docstring window (`<= 100` cols, zero rail pollution).        | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Suite Documentation ([MIN/REQ]) ]------------------------------------------------ | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Tri-Audience Suite Header & Fault Codes ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Tier-2 external unit-test mirror for `omnicheck::core` (`src/core.rs`).
 *
 * # Diagnostic & DAR Suite Codes
 * - `[T-TEST-0600 | Tryte5 246/0xF6 Proceed    | +1:PROCEED]`: All 4 core unit sections green.
 * - `[I-TEST-0600 | Tryte5 245/0xF5 Await      | 0:AWAIT   ]`: Optional test slot at calm rest.
 * - `[E-TEST-0601 | Tryte5 244/0xF4 Rollback   | -1:ROLLBACK]`: Oracle predicate or fixture drift.
 * - `[E-TEST-0602 | Tryte5 251/0xFB TrapParity | -1:ROLLBACK]`: Proof Sheet baton contract drift.
 * - `[E-TEST-0603 | Tryte5 243/0xF3 Halt       | NULL:HALT ]`: Suite self-audit or caliper halt.
 *
 * # Clean Water Filter Stage-2 Gate
 * Gates Sec 1 on `crate::common::screen_stage1_core_baseline()` before deep unit isolation.
 */                                                                                                                  // | || [O.1] DOC_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-Dep Public Crate Import Firewall | Z=0 FIREWALL ]-------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits strictly `std::path::Path`, `crate::common`, `omnicheck::core`, `common` & `error`.          | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Tier-2 core isolation free of `RuleSet` imports, proving Surface 0 cycle removal externally.  | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Named imports confined to `O.2.1` with zero leakage into Blocks 3, 4, or 5.                         | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Workbench & `omnicheck::core` Public Bindings ([MIN/REQ]) ]---------------------------------------- | || [O.2.1] TARGET  ||
// || | - - [ Group O.2.1.a: Stage-1 Filter Gate, HygieneRulers & Core Diagnostic Imports ] - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PATH  ||
use crate::common::{                                                                                                 // | || [O.2] USE_W0    ||
    FILTER_TIER_UNIT, assert_proof_released, assert_proof_withheld, assert_tryte5_polarity,                          // | || [O.2] USE_W1    ||
    can_advance_filter_stage, screen_stage1_core_baseline,                                                           // | || [O.2] USE_W2    ||
};                                                                                                                   // | || [O.2] USE_WE    ||
use omnicheck::common::COMMON_SEALED;                                                                                // | || [O.2] USE_CM    ||
use omnicheck::core::{                                                                                               // | || [O.2] USE_K0    ||
    AuditScope, CORE_BATON_RUNG3, CORE_CUMULATIVE_BATON, CORE_MODULE_ID, CORE_SEALED, CheckReport,                   // | || [O.2] USE_K1    ||
    DIAG_CORE_BANNER_OVERFLOW, DIAG_CORE_CRLF_LINE_ENDING, DIAG_CORE_FIVE_BLOCK_ORDER,                               // | || [O.2] USE_K2    ||
    DIAG_CORE_INVALID_UTF8, DIAG_CORE_LINE_OVER_MAX, DIAG_CORE_NON_ASCII,                                            // | || [O.2] USE_K3    ||
    DIAG_CORE_SELF_AUDIT_HALT, DIAG_CORE_ZONE3_REFACTOR, DIAG_CORE_ZONE4_GUTTER_CUT,                                 // | || [O.2] USE_K4    ||
    DefaultHygieneRulers, HygieneRulers, REQUIRED_BLOCKS, ScopeMode, T4Verdict,                                      // | || [O.2] USE_K5    ||
    audit_common_hygiene_scoped, audit_common_hygiene_with_rules, banner_line_over_limit,                            // | || [O.2] USE_K6    ||
    core_flight_card, core_proof_sheet, core_self_audit, find_non_ascii, is_block_banner_line,                       // | || [O.2] USE_K7    ||
    is_core_ready, is_scaffold_heading, is_valid_schema_tier, split_class_and_subclass,                              // | || [O.2] USE_K8    ||
    strip_unquoted_hash, url_decode_ascii,                                                                           // | || [O.2] USE_K9    ||
};                                                                                                                   // | || [O.2] USE_KE    ||
use omnicheck::error::{DarRepairTier, ERROR_SEALED, Tryte5Trunk};                                                  // ==| || [O.2] USE_ER    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Suite Revision, Baton & Quota Pins | Z=0 PINS ]----------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, Tier-2 core baton `0x0008`, rollup `0x000F`, 4 sections, 4 tests & 6 static asserts.   | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps external Tier-2 mirror constants synchronized 1:1 with `src/core.rs` (`0x0008` / `0x000F`).   | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Checked statically in Block 4 `A.1` before any runtime test executes.                               | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Baton & 4-Section Test Quotas ([MIN/REQ]) ]---------------------------------------------- | || [O.3.1] VECTORS ||
// || | - - [ Group O.3.1.a: Tier-2 Core Unit Mirror Constants ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/** Tier-2 `unit::core` suite ABI revision pin (`Rev 5`). */                                                         // | || [O.3] DOC_REV   ||
pub const UNIT_CORE_REV: u32 = 5;                                                                                  // ==| || [PIN] REV=5     ||
/** Rung-3 baton bit certified by this Tier-2 unit suite (`0x0008`). */                                              // | || [O.3] DOC_BTN   ||
pub const UNIT_CORE_BATON_BIT: u32 = 0x0008;                                                                       // ==| || [PIN] BTN=0008  ||
/** Cumulative foundation baton through Rung 3 (`0x000F`). */                                                        // | || [O.3] DOC_CUM   ||
pub const UNIT_CORE_CUMULATIVE_BATON: u32 = 0x000F;                                                                // ==| || [PIN] CUM=000F  ||
/** Count of canonical ontological sections (`4`). */                                                                // | || [O.3] DOC_SEC   ||
pub const UNIT_CORE_SECTIONS: u8 = 4;                                                                              // ==| || [PIN] SECS=4    ||
/** Count of live `#[test]` functions hosted in Block 4 `A.4` (`4`). */                                              // | || [O.3] DOC_TST   ||
pub const UNIT_CORE_TEST_COUNT: u32 = 4;                                                                           // ==| || [PIN] TESTS=4   ||
/** Count of compile-time static calipers pinned in Block 4 `A.1` (`6`). */                                          // | || [O.3] DOC_SA    ||
pub const UNIT_CORE_STATIC_ASSERTS: u32 = 6;                                                                       // ==| || [PIN] ASSRT=6   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Quad-State Status, 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]-----------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `UnitCoreStatus`, 12B `UnitCoreFlightCard` & 16B `UnitCoreProofSheet` PODs.                 | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Provides uniform stack-only C-ABI telemetry for Tier-2 core isolation readiness.                    | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(i8)]` enum + `#[repr(C)]` zero-padding PODs pinned statically in Block 4 `A.1`.             | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Unit Core Status Enum & Proof PODs ([STD]) ]------------------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: UnitCoreStatus, 12B Flight Card & 16B Proof Sheet ] - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/** Quad-state T4 outcome for the Tier-2 `unit::core` verification suite (`+1/0/-1/-2`). */                          // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum UnitCoreStatus {                                                                                            // | || [O.4] ST_DEF    ||
    /** All 4 core unit sections and Stage-1 gate cleared (`+1:PROCEED`). */                                         // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Suite resting calmly at standby (`0:AWAIT`). */                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** Core oracle predicate or Proof Sheet contract drifted (`-1:ROLLBACK`). */                                    // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Caliper or self-audit tripwire fired (`NULL:HALT`). */                                                       // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/** Fixed 12-byte `#[repr(C)]` zero-padding Tier-2 Core Unit Flight Card POD. */                                     // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct UnitCoreFlightCard {                                                                                      // | || [O.4] FC_DEF    ||
    /** Count of static assertions pinned in Block 4 (`6`). */                                                       // | || [O.4] FC_F1     ||
    pub static_asserts: u32,                                                                                         // | || [POD] ASSERTS   ||
    /** Count of live `#[test]` functions hosted in Block 4 (`4`). */                                                // | || [O.4] FC_F2     ||
    pub unit_tests: u32,                                                                                             // | || [POD] TESTS     ||
    /** Macro CPI- rail ground clarity (`+1` clear, `-2` trip). */                                                   // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /** Micro -SI rail suite verdict (`+1`, `0`, `-1`, `-2`). */                                                     // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /** Count of canonical ontological sections (`4`). */                                                            // | || [O.4] FC_F5     ||
    pub sections: u8,                                                                                                // | || [POD] SECS      ||
    /** Explicit zero alignment pad byte locking exact 12-byte ABI size. */                                          // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/** Fixed 16-byte `#[repr(C)]` zero-padding Tier-2 Core Unit Proof Sheet POD. */                                     // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct UnitCoreProofSheet {                                                                                      // | || [O.4] PS_DEF    ||
    /** Earned Tier-2 baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`). */                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold). */                               // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else suite DAR subcode (`602` or `603`). */                                                 // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 static calipers & Stage-1 gate verdict (`+1` or `-2`). */                                          // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 self-audit verdict (`+1` or `-2`). */                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 live core Proof Sheet verdict (`+1`, `0`, `-1`, or `-2`). */                                       // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /** Section 4 emergent readiness verdict (`+1`, `0`, `-1`, or `-2`). */                                          // | || [O.4] PS_F7     ||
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
// ||   : For Everyday Builders: Confirms `omnicheck::core` catches non-ASCII bytes, long lines, and bad blocks cleanly.: || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Locks `HygieneRulers`, `ScopeMode`, `AuditScope`, `DIAG_CORE_*` & Stage-1 filter : || [O.5] INTERMED  ||
// ||   :   imports inside Block 2 without pulling `RuleSet`, keeping `unit::core` strictly acyclic from `rules`.       : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Tier-2 `rust_opening.unit_test` pinning Rung-3 (`0x0008`,      : || [O.5] ENGINE    ||
// ||   :   cumulative `0x000F`) PODs ahead of Block 3 mock-ruler oracles & Block 4 4-section `#[test]` verification.   : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.unit_test | zero_deps=true | zero_unsafe=true | repr_c=true                : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Mock Rulers, Faults & Core Oracles        | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Mock Rulers | [B.2] Fault Vectors | [B.3] Oracles | [B.4] WHY & Contract      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] rust_body.unit_test : Isolated Tier-2 mock rulers, adversarial byte vectors & core oracle helpers.    | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Mock Rulers      : Zero-heap `NarrowMockRulers` (`40/32` cols) & clean payload fixtures.     | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Fault Vectors    : Narrow overflow (`41` cols), non-ASCII UTF-8 & CRLF adversarial bytes.    | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Stage-2 Oracles  : `verify_stage1_core_filter_gate` & `eval_unit_core_oracle`.               | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY : Strict zero-`#[test]` Body boundary + `@body_contract`.                   | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Custom Zero-Heap HygieneRulers & Nominal Payloads | Z=0 FIXTURES ]----------------------------+ || [B.1] FIXTURES  ||
// || | DOC: WHAT - Defines `NarrowMockRulers` (`40`/`32` cols) plus clean 5-Block and Block-2 slice payloads.          | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Exercises `audit_common_hygiene_with_rules` & `scoped` without ever touching `rules::RuleSet`.      | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Unit struct implementing `HygieneRulers` overrides + pure `const fn` byte helpers cleanly in B.1.1. | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Zero-Heap NarrowMockRulers & Clean Buffers ([MIN/REQ]) ]------------------------------------------- | || [B.1.1] NOM_FNS ||
// || | - - [ Group B.1.1.a: HygieneRulers Mock & Clean 5-Block / Block-2 Fixtures ] - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Zero-heap test implementation of [`HygieneRulers`] pinning narrow `40`-col / `32`-col bounds.
 */                                                                                                                  // | || [B.1] DOC_NMR   ||
#[derive(Clone, Copy, Debug, Default)]                                                                               // | || [B.1] NMR_DRV   ||
pub struct NarrowMockRulers;                                                                                         // | || [B.1] NMR_DEF   ||
impl HygieneRulers for NarrowMockRulers {                                                                            // | || [B.1] NMR_IMP   ||
    fn banner_cols(&self) -> usize { 32 }                                                                            // | || [B.1] NMR_BN    ||
    fn max_line_cols(&self) -> usize { 40 }                                                                          // | || [B.1] NMR_ML    ||
}                                                                                                                  // ==| || [B.1] NMR_END   ||
/**
 * Returns a clean minimal 5-Block ASCII buffer for Tier-2 core isolation checks.
 */                                                                                                                  // | || [B.1] DOC_CLN   ||
#[must_use]                                                                                                          // | || [B.1] MU_CLN    ||
pub const fn sample_unit_core_clean_five_block() -> &'static [u8] {                                                  // | || [B.1] FN_CLN    ||
    b"BLOCK 1:\nBLOCK 2:\nlet ok: u32 = 1;\nBLOCK 3:\nBLOCK 4:\nBLOCK 5:\n"                                          // | || [B.1] CLN_RET   ||
}                                                                                                                    // | || [B.1] FN_CLNE   ||
/**
 * Returns a clean single-block Block-2 slice for `AuditScope::BlockUnit` scoped checks.
 */                                                                                                                  // | || [B.1] DOC_B2    ||
#[must_use]                                                                                                          // | || [B.1] MU_B2     ||
pub const fn sample_unit_core_block2_slice() -> &'static [u8] {                                                      // | || [B.1] FN_B2     ||
    b"// BLOCK 2: OPENING\nlet narrow: u32 = 42;\n"                                                                  // | || [B.1] B2_RET    ||
}                                                                                                                    // | || [B.1] FN_B2E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Adversarial Narrow-Overflow, Non-ASCII & CRLF Vectors | Z=0 FAULT_VECTORS ]-----------------+ || [B.2] FAULTS    ||
// || | DOC: WHAT - Synthesizes 41-col line (`E-CORE-1008`), UTF-8 em-dash (`E-CORE-1001`) & CRLF (`E-CORE-1002`).      | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms `src/core.rs` catches exact byte boundaries and emits matching `DarRepairTicket`s.         | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Deterministic pure builders exercised by Block 4 `Sec 2` never-fail isolation tests.                | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Adversarial Byte-Boundary Fault Constructors ([MIN/REQ]) ]----------------------------------------- | || [B.2.1] FAULT_FN||
// || | - - [ Group B.2.1.a: 41-Col Narrow Overflow, Non-ASCII & CRLF Buffers ] - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * Builds a 5-Block buffer containing one `41`-column line exceeding [`NarrowMockRulers`].
 */                                                                                                                  // | || [B.2] DOC_OV    ||
#[must_use]                                                                                                          // | || [B.2] MU_OV     ||
pub fn sample_narrow_overflow_payload() -> String {                                                                  // | || [B.2] FN_OV     ||
    format!("BLOCK 1:\nBLOCK 2:\n{}\nBLOCK 3:\nBLOCK 4:\nBLOCK 5:\n", "a".repeat(41))                                // | || [B.2] OV_RET    ||
}                                                                                                                    // | || [B.2] FN_OVE    ||
/**
 * Returns raw UTF-8 bytes with an em-dash (`0xE2`) on line 2 (`E-CORE-1001`).
 */                                                                                                                  // | || [B.2] DOC_NA    ||
#[must_use]                                                                                                          // | || [B.2] MU_NA     ||
pub const fn sample_unit_non_ascii_payload() -> &'static [u8] {                                                      // | || [B.2] FN_NA     ||
    b"line1\nhello \xE2\x80\x94 world\n"                                                                             // | || [B.2] NA_RET    ||
}                                                                                                                    // | || [B.2] FN_NAE    ||
/**
 * Returns a 5-Block buffer containing Windows CRLF (`\r\n`, `E-CORE-1002`).
 */                                                                                                                  // | || [B.2] DOC_CR    ||
#[must_use]                                                                                                          // | || [B.2] MU_CR     ||
pub const fn sample_unit_crlf_payload() -> &'static [u8] {                                                           // | || [B.2] FN_CR     ||
    b"BLOCK 1:\r\nBLOCK 2:\nBLOCK 3:\nBLOCK 4:\nBLOCK 5:\n"                                                          // | || [B.2] CR_RET    ||
}                                                                                                                    // | || [B.2] FN_CRE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Stage-1 Filter Gate & Core Tier-2 Oracle | Z=0 ORACLE ]---------------------------------------+ || [B.3] ORACLE    ||
// || | DOC: WHAT - Checks Stage-1 Clean Water Filter gate & evaluates `core_proof_sheet` readiness into T4 status.     | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces `functional --> unit` progression cleanly before deeper core isolation claims pass.        | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `screen_stage1_core_baseline()` and `core_proof_sheet(true)` without duplicating unit tests.  | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Stage-1 Filter Check & Tier-2 Oracle Evaluator ([MIN/REQ]) ]--------------------------------------- | || [B.3.1] ORACLE_F||
// || | - - [ Group B.3.1.a: Clean Water Filter Advancement & Suite Status Selector ] - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Returns `true` when Stage-1 functional baseline for `core` clears advancement to Tier-2 unit.
 */                                                                                                                  // | || [B.3] DOC_SG    ||
#[must_use]                                                                                                          // | || [B.3] MU_SG     ||
pub fn verify_stage1_core_filter_gate() -> bool {                                                                    // | || [B.3] FN_SG     ||
    let s1 = screen_stage1_core_baseline();                                                                          // | || [B.3] SG_S1     ||
    can_advance_filter_stage(&s1, FILTER_TIER_UNIT)                                                                // ==| || [B.3] SG_RET    ||
}                                                                                                                    // | || [B.3] FN_SGE    ||
/**
 * Evaluates Stage-1 filter clearance plus `core_proof_sheet(true)` into [`UnitCoreStatus`].
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub fn eval_unit_core_oracle() -> UnitCoreStatus {                                                                   // | || [B.3] FN_EV     ||
    if CORE_SEALED != 1 || ERROR_SEALED != 1 || COMMON_SEALED != 1 {                                                 // | || [B.3] EV_H      ||
        return UnitCoreStatus::Halt;                                                                                 // | || [B.3] EV_HR     ||
    }                                                                                                                // | || [B.3] EV_HE     ||
    let ps = core_proof_sheet(true);                                                                                 // | || [B.3] EV_PS     ||
    if verify_stage1_core_filter_gate() && ps.earned_baton != 0 && ps.validity == 1 {                                // | || [B.3] EV_P      ||
        UnitCoreStatus::Proceed                                                                                    // ==| || [B.3] EV_PR     ||
    } else {                                                                                                         // | || [B.3] EV_R      ||
        UnitCoreStatus::Rollback                                                                                     // | || [B.3] EV_RR     ||
    }                                                                                                                // | || [B.3] EV_E      ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Sets up custom tight line-length rulers and sample files for repeatable unit checks.   : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Keeps `NarrowMockRulers`, fault payloads & Stage-1 filter checks strictly in     : || [B.4] INTERMED  ||
// ||   :   Block 3 so Block 4 owns every `#[test]` cleanly (`no_leak=true`).                                           : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Tier-2 `rust_body.unit_test` proving Surface 0 `HygieneRulers` : || [B.4] ENGINE    ||
// ||   :   decoupling with zero `RuleSet` imports ahead of Block 4 4-section verification & `0x0008` baton commit.     : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.unit_test | archetype=verification_probe | subsystems=3 | zero_deps=true       : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri                                                : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTRACT++||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Tier-2 Core Unit Bench  | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Tier-2 Core Unit 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.unit_test : External Tier-2 unit bench, Signal Triad, 4 `#[test]`s & 16B Proof Sheet.      | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 compile-time calipers pinning Rev 5, `0x0008`, `0x000F`, seals & PODs.     | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `unit_core_self_audit` verifying `CORE_MODULE_ID` & `core_self_audit()`.     | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `unit_core_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP` pointers.    | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Tests  : 4 live `#[test]` functions mirroring `src/core.rs` with Stage-1 filter gate. | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `unit_core_proof_sheet` (16B POD, 1x eval, baton `0x0008`).       | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`archetype=rust_unit_suite`).          | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT | -1:ROLLBACK (`E-TEST-0601/0602`) | NULL:HALT (`E-TEST-0603`).              | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (6 Compile-Time Calipers) | Z=0 CALIBERS ]----------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 6 compile-time assertions for Rev 5, `0x0008`/`0x000F`, Rung 1..3 seals & 12B/16B POD sizes.  | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Fails compilation immediately if `omnicheck::core` baton or Tier-2 mirror POD layout ever drifts.   | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluated by `rustc` at zero runtime cost before any Tier-2 unit `#[test]` executes.                | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Seal, Baton & POD Layout Calipers ([MIN/REQ]) ]--------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Compile-Time Tier-2 Core Unit Invariants ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(                                                                                               // | || [A.1] REV_0     ||
    UNIT_CORE_REV == 5 && UNIT_CORE_SECTIONS == 4 && UNIT_CORE_TEST_COUNT == 4                                       // | || [A.1] REV_1     ||
        && UNIT_CORE_STATIC_ASSERTS == 6                                                                             // | || [A.1] REV_2     ||
);                                                                                                                 // ==| || [A.1] REV_PIN   ||
const _: () = assert!(                                                                                               // | || [A.1] BTN_0     ||
    UNIT_CORE_BATON_BIT == CORE_BATON_RUNG3 && UNIT_CORE_CUMULATIVE_BATON == CORE_CUMULATIVE_BATON                   // | || [A.1] BTN_1     ||
);                                                                                                                 // ==| || [A.1] BTN_PIN   ||
const _: () = assert!(ERROR_SEALED == 1 && COMMON_SEALED == 1 && CORE_SEALED == 1);                                // ==| || [A.1] SEAL_PIN  ||
const _: () = assert!(std::mem::size_of::<UnitCoreFlightCard>() == 12);                                            // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(std::mem::size_of::<UnitCoreProofSheet>() == 16);                                            // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (UnitCoreStatus::Proceed as i8) == 1 && (UnitCoreStatus::Await as i8) == 0                                       // | || [A.1] T4_POS    ||
        && (UnitCoreStatus::Rollback as i8) == -1 && (UnitCoreStatus::Halt as i8) == -2                              // | || [A.1] T4_NEG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Suite Self-Audit) | Z=0 RUNTIME PROBE ]-------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `unit_core_self_audit` verifying `CORE_MODULE_ID`, `UNIT_CORE_MODULE_ID` & `core_self_audit`.  | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees Tier-2 core mirror fails closed if module identity or upstream self-audit regresses.     | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure non-destructive check consumed 1x by `unit_core_proof_sheet` and Block 4 `#[test]`s.           | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Tier-2 Core Suite Self-Audit Probe ([MIN/REQ]) ]--------------------------------------------------- | || [A.2.1] PROBE   ||
// || | - - [ Group A.2.1.a: Module Identity & Core Self-Audit Verification ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Runs non-destructive self-audit verifying `CORE_MODULE_ID`, `UNIT_CORE_MODULE_ID` & `core`.
 *
 * # Errors
 * Returns `Err(...)` if identity constants drift or `core_self_audit()` rejects.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn unit_core_self_audit() -> Result<(), &'static str> {                                                          // | || [A.2] SELF      ||
    let bad_cid = CORE_MODULE_ID != "omnicode.track7.validator.omnicheck.core";                                      // | || [A.2] SA_ID0    ||
    if bad_cid || UNIT_CORE_MODULE_ID.is_empty() {                                                                   // | || [A.2] SA_ID     ||
        return Err("[E-TEST-0603] core unit ID drifted");                                                            // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_IDE    ||
    core_self_audit()                                                                                              // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `unit_core_triad_gate` (`Catch`/`Throw`/`Tripwire`) and maps 4-Signal Quad + `DAR_MAP`.        | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) when self-audit trips before releasing Tier-2 core baton `0x0008`.            | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `unit_core_self_audit()` then delegates to `eval_unit_core_oracle()` cleanly.                 | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Suite Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------ | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the Tier-2 `unit::core` Signal Triad gate returning [`UnitCoreStatus`].
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] TG_MU     ||
pub fn unit_core_triad_gate() -> UnitCoreStatus {                                                                    // | || [A.3] TRIAD_FN  ||
    if unit_core_self_audit().is_err() {                                                                             // | || [A.3] GATE_WIRE ||
        return UnitCoreStatus::Halt;                                                                                 // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    eval_unit_core_oracle()                                                                                        // ==| || [A.3] EVAL_RET  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Tier-2 Core Unit Signal Semantics                   | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_0x0008@R20 | A.2=core_audit@R10 | A.3=triad_gate@R15 | A.4=four_sec_tests@R5                 | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Live Four-Section Core Unit Tests | Z=0 UNIT_TESTS ]------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Executes 4 canonical Tier-2 `#[test]` cases gated on Stage-1 Clean Water Filter baseline.           | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Certifies `src/core.rs` banners, `ScopeMode`, `HygieneRulers`, `DIAG_CORE_*` & Proof Sheet 1:1.     | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Executed via `cargo test --test unit_tests core::` with zero `#[test]` leakage outside Block 4.     | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Tier-2 Core Unit Test Cases ([STD]) ]------------------------------------------------- | || [A.4.1] UNIT_FNS||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[test]                                                                                                              // | || [A.4] T1_ATTR   ||
fn test_unit_core_sec1_always_pass_stage1_gate_banners_and_scope() {                                                 // | || [A.4] SEC1_PASS ||
    let s1 = screen_stage1_core_baseline();                                                                          // | || [A.4] T1_S1     ||
    assert!(can_advance_filter_stage(&s1, FILTER_TIER_UNIT));                                                        // | || [A.4] T1_ADV    ||
    assert_eq!(REQUIRED_BLOCKS.len(), 5);                                                                            // | || [A.4] T1_RB     ||
    assert!(is_block_banner_line("//// BLOCK 3: BODY", "BLOCK 3:"));                                                 // | || [A.4] T1_B3     ||
    assert!(is_block_banner_line("# BLOCK 5: CLOSING", "BLOCK 5:"));                                                 // | || [A.4] T1_B5     ||
    assert!(is_scaffold_heading("Block 2: Overview"));                                                               // | || [A.4] T1_SH1    ||
    assert!(is_scaffold_heading("PLAY"));                                                                            // | || [A.4] T1_SH2    ||
    assert!(!is_scaffold_heading("Overview of Track 0"));                                                            // | || [A.4] T1_SH3    ||
    assert_eq!(ScopeMode::parse("auto").ok(), Some(ScopeMode::Auto));                                                // | || [A.4] T1_SM1    ||
    assert_eq!(ScopeMode::parse("whole").ok(), Some(ScopeMode::Whole));                                              // | || [A.4] T1_SM2    ||
    assert_eq!(ScopeMode::parse("block").ok(), Some(ScopeMode::Block));                                              // | || [A.4] T1_SM3    ||
    assert!(ScopeMode::parse("invalid_scope").is_err());                                                             // | || [A.4] T1_SM4    ||
    assert_eq!(ScopeMode::Block.as_str(), "block");                                                                  // | || [A.4] T1_SM5    ||
    let sc = AuditScope::BlockUnit { present_mask: 0x05, is_template_schema: false };                                // | || [A.4] T1_SC     ||
    assert!(sc.is_block_unit() && !sc.is_template_schema() && sc.present_mask() == 0x05);                            // | || [A.4] T1_SCP    ||
    assert!(sc.has_block(1) && !sc.has_block(2) && sc.has_block(3));                                                 // | || [A.4] T1_SCH    ||
    let mut r = CheckReport::default();                                                                              // | || [A.4] T1_REP    ||
    let clean = sample_unit_core_clean_five_block();                                                                 // | || [A.4] T1_CLN    ||
    let ok_h = audit_common_hygiene_with_rules(                                                                      // | || [A.4] T1_H0     ||
        Path::new("ok.rs"), clean, true, &DefaultHygieneRulers, &mut r,                                              // | || [A.4] T1_H1     ||
    );                                                                                                               // | || [A.4] T1_H2     ||
    assert!(ok_h.is_some());                                                                                         // | || [A.4] T1_HYG    ||
    assert_eq!(r.verdict(), T4Verdict::Proceed);                                                                     // | || [A.4] T1_VER    ||
}                                                                                                                    // | || [A.4] T1_END    ||
#[test]                                                                                                              // | || [A.4] T2_ATTR   ||
fn test_unit_core_sec2_never_fail_mock_rulers_non_ascii_and_dar() {                                                  // | || [A.4] SEC2_FAIL ||
    assert_eq!(find_non_ascii(sample_unit_non_ascii_payload()), Some((2, 0xE2)));                                    // | || [A.4] T2_NA     ||
    let narrow_buf = sample_narrow_overflow_payload();                                                               // | || [A.4] T2_NB     ||
    let mut r = CheckReport::default();                                                                              // | || [A.4] T2_REP    ||
    let _ = audit_common_hygiene_with_rules(                                                                         // | || [A.4] T2_AW0    ||
        Path::new("narrow.txt"), narrow_buf.as_bytes(), true, &NarrowMockRulers, &mut r,                             // | || [A.4] T2_AW1    ||
    );                                                                                                               // | || [A.4] T2_AWE    ||
    assert_eq!(r.verdict(), T4Verdict::Rollback);                                                                    // | || [A.4] T2_VER    ||
    assert!(r.has_diag_code(DIAG_CORE_LINE_OVER_MAX));                                                               // | || [A.4] T2_DC     ||
    let tkt = r.first_dar_ticket(DIAG_CORE_LINE_OVER_MAX).expect("overflow DAR ticket");                             // | || [A.4] T2_TK     ||
    assert_eq!(tkt.code, DIAG_CORE_LINE_OVER_MAX);                                                                   // | || [A.4] T2_TKC    ||
    assert!(matches!(tkt.tier, DarRepairTier::Tier1Mechanical | DarRepairTier::Tier2Semantic));                      // | || [A.4] T2_TKT    ||
    let mut scoped_r = CheckReport::default();                                                                       // | || [A.4] T2_SR     ||
    let b2 = AuditScope::BlockUnit { present_mask: 0x02, is_template_schema: false };                                // | || [A.4] T2_B2     ||
    let _ = audit_common_hygiene_scoped(                                                                             // | || [A.4] T2_SC0    ||
        Path::new("b2.rs"), sample_unit_core_block2_slice(), true,                                                   // | || [A.4] T2_SC1    ||
        &NarrowMockRulers, b2, &mut scoped_r,                                                                        // | || [A.4] T2_SC2    ||
    );                                                                                                               // | || [A.4] T2_SCE    ||
    assert_eq!(scoped_r.verdict(), T4Verdict::Proceed);                                                              // | || [A.4] T2_SCV    ||
    let mut crlf_r = CheckReport::default();                                                                         // | || [A.4] T2_CR     ||
    let _ = audit_common_hygiene_with_rules(                                                                         // | || [A.4] T2_C0     ||
        Path::new("crlf.rs"), sample_unit_crlf_payload(), true, &DefaultHygieneRulers, &mut crlf_r,                  // | || [A.4] T2_C1     ||
    );                                                                                                               // | || [A.4] T2_CE     ||
    assert!(crlf_r.has_diag_code(DIAG_CORE_CRLF_LINE_ENDING));                                                       // | || [A.4] T2_CDC    ||
    let bad_ps = core_proof_sheet(false);                                                                            // | || [A.4] T2_PS     ||
    assert_proof_withheld(bad_ps.earned_baton, bad_ps.validity, "core_proof_sheet(false)");                          // | || [A.4] T2_WH     ||
}                                                                                                                    // | || [A.4] T2_END    ||
#[test]                                                                                                              // | || [A.4] T3_ATTR   ||
fn test_unit_core_sec3_invariants_limits_decode_and_tryte5() {                                                       // | || [A.4] SEC3_INV  ||
    assert_eq!(banner_line_over_limit(&"=".repeat(80)), None);                                                       // | || [A.4] T3_B80    ||
    assert_eq!(banner_line_over_limit(&"=".repeat(81)), Some(81));                                                   // | || [A.4] T3_B81    ||
    assert_eq!(url_decode_ascii("safe_%80_%ZZ"), "safe_%80_%ZZ");                                                    // | || [A.4] T3_U1     ||
    assert_eq!(url_decode_ascii("%7BToolchain%7D"), "{Toolchain}");                                                  // | || [A.4] T3_U2     ||
    assert_eq!(strip_unquoted_hash("id = 'a#b' # comment"), "id = 'a#b' ");                                          // | || [A.4] T3_H1     ||
    assert_eq!(strip_unquoted_hash("msg = \"x\\\"#y\" # trailing"), "msg = \"x\\\"#y\" ");                           // | || [A.4] T3_H2     ||
    assert!(is_valid_schema_tier("minimum") && is_valid_schema_tier("standard"));                                    // | || [A.4] T3_ST1    ||
    assert!(is_valid_schema_tier("extended") && is_valid_schema_tier("template_schema"));                            // | || [A.4] T3_ST2    ||
    assert!(!is_valid_schema_tier("legacy_v0"));                                                                     // | || [A.4] T3_ST3    ||
    let sp = split_class_and_subclass("cargo_opening.config");                                                       // | || [A.4] T3_CL0    ||
    assert_eq!(sp, Ok(("cargo_opening", Some("config"))));                                                           // | || [A.4] T3_CL1    ||
    assert_eq!(split_class_and_subclass("toml_body"), Ok(("toml_body", None)));                                      // | || [A.4] T3_CL2    ||
    assert!(split_class_and_subclass("cargo_body.").is_err());                                                       // | || [A.4] T3_CL3    ||
    assert!(split_class_and_subclass("a.b.c").is_err());                                                             // | || [A.4] T3_CL4    ||
    let mut r = CheckReport::default();                                                                              // | || [A.4] T3_RP     ||
    r.push_warn(Path::new("w.rs"), None, "note");                                                                    // | || [A.4] T3_WR     ||
    assert_eq!(r.warning_count(), 1);                                                                                // | || [A.4] T3_WC     ||
    assert_eq!(r.verdict(), T4Verdict::Proceed);                                                                     // | || [A.4] T3_VP     ||
    r.push_error(Path::new("e.rs"), Some(9), "err");                                                                 // | || [A.4] T3_ER     ||
    assert_eq!(r.verdict(), T4Verdict::Rollback);                                                                    // | || [A.4] T3_VR     ||
    assert_tryte5_polarity(DIAG_CORE_NON_ASCII, Tryte5Trunk::TrapParityCrc, -1, "E-CORE-1001");                      // | || [A.4] T3_D1     ||
    assert_tryte5_polarity(DIAG_CORE_CRLF_LINE_ENDING, Tryte5Trunk::TrapBus, -1, "E-CORE-1002");                     // | || [A.4] T3_D2     ||
    assert_tryte5_polarity(DIAG_CORE_INVALID_UTF8, Tryte5Trunk::TrapBus, -1, "E-CORE-1003");                         // | || [A.4] T3_D3     ||
    assert_tryte5_polarity(DIAG_CORE_FIVE_BLOCK_ORDER, Tryte5Trunk::TrapParityCrc, -1, "1004");                      // | || [A.4] T3_D4     ||
    assert_tryte5_polarity(DIAG_CORE_BANNER_OVERFLOW, Tryte5Trunk::TrapBounds, -1, "E-CORE-1005");                   // | || [A.4] T3_D5     ||
    assert_tryte5_polarity(DIAG_CORE_ZONE3_REFACTOR, Tryte5Trunk::Await, 0, "W-CORE-1006");                          // | || [A.4] T3_D6     ||
    assert_tryte5_polarity(DIAG_CORE_ZONE4_GUTTER_CUT, Tryte5Trunk::TrapBounds, -1, "E-CORE-1007");                  // | || [A.4] T3_D7     ||
    assert_tryte5_polarity(DIAG_CORE_LINE_OVER_MAX, Tryte5Trunk::TrapBounds, -1, "E-CORE-1008");                     // | || [A.4] T3_D8     ||
    assert_tryte5_polarity(DIAG_CORE_SELF_AUDIT_HALT, Tryte5Trunk::Halt, -2, "E-CORE-1009");                         // | || [A.4] T3_D9     ||
    assert_eq!(CORE_MODULE_ID, "omnicode.track7.validator.omnicheck.core");                                          // | || [A.4] T3_CID    ||
    assert_eq!(UNIT_CORE_MODULE_ID, "omnicode.track7.validator.omnicheck.tests.unit.core");                          // | || [A.4] T3_UID    ||
}                                                                                                                    // | || [A.4] T3_END    ||
#[test]                                                                                                              // | || [A.4] T4_ATTR   ||
fn test_unit_core_sec4_emergence_proof_sheet_and_commit() {                                                          // | || [A.4] SEC4_EMER ||
    let c_ps = core_proof_sheet(true);                                                                               // | || [A.4] T4_CPS    ||
    let c_fc = core_flight_card();                                                                                   // | || [A.4] T4_CFC    ||
    assert_proof_released(c_ps.earned_baton, c_ps.validity, c_ps.t4_verdict, "core_proof_sheet");                    // | || [A.4] T4_CPR    ||
    assert_eq!(c_fc.baton_mask, CORE_BATON_RUNG3);                                                                   // | || [A.4] T4_CB     ||
    assert_eq!(c_fc.cumulative_mask, CORE_CUMULATIVE_BATON);                                                         // | || [A.4] T4_CC     ||
    assert!(unit_core_self_audit().is_ok() && is_core_ready());                                                      // | || [A.4] T4_RDY    ||
    let ps = unit_core_proof_sheet();                                                                                // | || [A.4] T4_PS     ||
    let card = unit_core_flight_card();                                                                              // | || [A.4] T4_FC     ||
    assert_proof_released(ps.earned_baton, ps.validity, ps.t4_verdict, "unit_core_proof_sheet");                     // | || [A.4] T4_PR     ||
    assert_eq!(ps.criteria_mask, 0x000F);                                                                            // | || [A.4] T4_MSK    ||
    assert_eq!(unit_core_triad_gate(), UnitCoreStatus::Proceed);                                                     // | || [A.4] T4_TG     ||
    assert_eq!(project_unit_core_double_rail(&card), "CLEAR:PROCEED");                                               // | || [A.4] T4_DR     ||
    assert_eq!(project_unit_core_tryte5(&card), Tryte5Trunk::Proceed.as_u8());                                       // | || [A.4] T4_T5     ||
    assert_eq!(commit_unit_core_verdict(&card), Ok(UNIT_CORE_BATON_BIT));                                            // | || [A.4] T4_CMT    ||
    assert!(is_unit_core_ready() && unit_core_status() == "READY");                                                  // | || [A.4] T4_OK     ||
}                                                                                                                    // | || [A.4] T4_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Tier-2 Core Unit Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]----------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `UnitCoreProofSheet` evaluating Sec 1..Sec 4 once (`1x`) + `0x0008` relay.          | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Hands Block 5 one verified Tier-2 POD without re-running hygiene probes per caller query.           | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `C.1` (`unit_core_flight_card`) & `C.4` (`commit_unit_core_verdict`).        | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Core Unit Proof Sheet Synthesizer ([STD]) ]------------------------------------------ | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `unit_core_proof_sheet` & Baton Interlock ] - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates Tier-2 `unit::core` criteria once (`1x`) into a 16-byte [`UnitCoreProofSheet`].
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn unit_core_proof_sheet() -> UnitCoreProofSheet {                                                               // | || [A.5] FN_PS     ||
    let sec1: i8 = if UNIT_CORE_REV == 5                                                                             // | || [A.5] PS_S1A    ||
        && ERROR_SEALED == 1                                                                                         // | || [A.5] PS_S1B    ||
        && COMMON_SEALED == 1                                                                                        // | || [A.5] PS_S1C    ||
        && CORE_SEALED == 1                                                                                          // | || [A.5] PS_S1D    ||
        && verify_stage1_core_filter_gate()                                                                          // | || [A.5] PS_S1E    ||
    {                                                                                                                // | || [A.5] PS_S1F    ||
        1                                                                                                            // | || [A.5] PS_S1G    ||
    } else {                                                                                                         // | || [A.5] PS_S1H    ||
        -2                                                                                                           // | || [A.5] PS_S1I    ||
    };                                                                                                               // | || [A.5] PS_S1     ||
    let sec2: i8 = if unit_core_self_audit().is_ok() { 1 } else { -2 };                                              // | || [A.5] PS_S2     ||
    let core_ps = core_proof_sheet(true);                                                                            // | || [A.5] PS_CORE   ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 && core_ps.earned_baton != 0 {                                            // | || [A.5] PS_S3A    ||
        UnitCoreStatus::Proceed as i8                                                                                // | || [A.5] PS_S3B    ||
    } else if sec1 <= 0 || sec2 <= 0 {                                                                               // | || [A.5] PS_S3C    ||
        UnitCoreStatus::Halt as i8                                                                                   // | || [A.5] PS_S3D    ||
    } else {                                                                                                         // | || [A.5] PS_S3E    ||
        UnitCoreStatus::Rollback as i8                                                                               // | || [A.5] PS_S3F    ||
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
        603                                                                                                          // | || [A.5] PS_E3     ||
    } else {                                                                                                         // | || [A.5] PS_E4     ||
        602                                                                                                          // | || [A.5] PS_E5     ||
    };                                                                                                               // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (UNIT_CORE_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                  // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    UnitCoreProofSheet {                                                                                             // | || [A.5] PS_LIT    ||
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
// ||   : For Everyday Builders: Runs all four check groups automatically so core hygiene bugs never slip through.      : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Houses 6 static calipers, `unit_core_self_audit`, Signal Triad, DAR_MAP, 4       : || [A.6] INTERMED  ||
// ||   :   `#[test]` functions & executable `unit_core_proof_sheet` inside Block 4 with zero test leakage outside.     : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep external Rust 2024 Tier-2 mirror (`rust_unit_suite`) proving   : || [A.6] ENGINE    ||
// ||   :   1:1 Rung-3 `src/core.rs` parity, Stage-1 filter gate, `HygieneRulers` decoupling & `0x0008` baton release.  : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Suite Readiness : `unit_core_flight_card`, `is_unit_core_ready` (`main` OMITTED).   | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors  : Live Double-Rail & Tryte5 projectors + 4 safe-stop positions.     | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Suite Seal      : `UNIT_CORE_MODULE_ID`, `UNIT_CORE_SEALED` & Block 4 A.5 ref.      | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate     : `can_commit_unit_core`, `commit_unit_core_verdict` & contract.    | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd  : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Suite Flight Card & Readiness Port (`main()` [OMITTED]) | Z=0 EXEC ]---------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Publishes `unit_core_flight_card`, `is_unit_core_ready` & `unit_core_status` from A.5 (`1x`).       | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Test binaries delegate `fn main()` to `cargo test` (`[OMITTED]`) while consuming A.5 Proof Sheets.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Single-pass `unit_core_proof_sheet()` call populates the 12B Flight Card without duplicate runs.    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Suite Flight Card & Harness Readiness Handshake ([MIN/REQ]) ]-------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Suite Rollup & Status Port ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * Populates a 12-byte [`UnitCoreFlightCard`] from Block 4 `A.5` [`unit_core_proof_sheet`].
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn unit_core_flight_card() -> UnitCoreFlightCard {                                                               // | || [C.1] FN_FC     ||
    let ps = unit_core_proof_sheet();                                                                                // | || [C.1] FC_PS     ||
    UnitCoreFlightCard {                                                                                             // | || [C.1] FC_LIT    ||
        static_asserts: UNIT_CORE_STATIC_ASSERTS,                                                                    // | || [C.1] FC_SA     ||
        unit_tests: UNIT_CORE_TEST_COUNT,                                                                            // | || [C.1] FC_UT     ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        sections: UNIT_CORE_SECTIONS,                                                                                // | || [C.1] FC_SEC    ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when this Tier-2 suite earns a baton via [`unit_core_proof_sheet`].
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_unit_core_ready() -> bool {                                                                                // | || [C.1] FN_RDY    ||
    unit_core_proof_sheet().earned_baton != 0                                                                        // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for lightweight Tier-2 harness diagnostics.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn unit_core_status() -> &'static str {                                                                          // | || [C.1] FN_STS    ||
    if is_unit_core_ready() { "READY" } else { "UNAVAILABLE" }                                                       // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || | NOTE (Test Harness): Custom `fn main()` is intentionally [OMITTED]; `cargo test` drives Block 4 `#[test]`s.     | || [C.1] OMIT_NOTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Live Double-Rail DAR Projectors | Z=0 PROJECT ]--------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `UnitCoreFlightCard` onto 4 safe-stop T4 exits, Double-Rail posture & Tryte5 octets.       | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - A red test triggers DAR `HALT:ROLLBACK` with exact Tryte5 coordinates instead of eroding checks.    | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors walk `Closing <-- Audit <-- Subject` onto `CLEAR/THROW/TRIP` & `243..=255`.        | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live Projectors ([MIN/REQ]) ]----------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Reverse-Walk Rails & Projection Functions ] - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( All 4 core unit sections green under `cargo test`; 12B Card & 16B Proof clear )     | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Optional/quarantined test vector paused calmly at Tryte5 245 pending review )       | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Failing assertion or Proof Sheet drift -> Closing <-- Audit DAR triage )            | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken static caliper or self-audit locks suite closed at Tryte5 243 )              | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`UnitCoreFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` posture label.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_unit_core_double_rail(card: &UnitCoreFlightCard) -> &'static str {                              // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (UnitCoreStatus::Halt as i8) {                                        // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (UnitCoreStatus::Rollback as i8) {                                                    // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (UnitCoreStatus::Await as i8) {                                                       // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`UnitCoreFlightCard`] onto its Track 0 aligned Tryte5 sentinel octet (`243..=246`).
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_unit_core_tryte5(card: &UnitCoreFlightCard) -> u8 {                                             // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= (UnitCoreStatus::Halt as i8) {                                        // | || [C.2] PT5_H     ||
        Tryte5Trunk::Halt.as_u8()                                                                                    // | || [C.2] PT5_HR    ||
    } else if card.micro_si == (UnitCoreStatus::Rollback as i8) {                                                    // | || [C.2] PT5_R     ||
        Tryte5Trunk::Rollback.as_u8()                                                                                // | || [C.2] PT5_RR    ||
    } else if card.micro_si == (UnitCoreStatus::Await as i8) {                                                       // | || [C.2] PT5_A     ||
        Tryte5Trunk::Await.as_u8()                                                                                   // | || [C.2] PT5_AR    ||
    } else {                                                                                                         // | || [C.2] PT5_P     ||
        Tryte5Trunk::Proceed.as_u8()                                                                               // ==| || [C.2] PT5_PR    ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Suite Identity Seal & Earned Verification Baton | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `UNIT_CORE_MODULE_ID` matching Block 1 `@id` and `UNIT_CORE_SEALED` earned baton.         | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Pairs this Tier-2 external unit suite cleanly 1:1 with sealed Rung-3 `src/core.rs`.                 | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Suite Identity Constant & Earned Baton ([MIN/REQ]) ]----------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Suite ID & Verification Baton ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated module identity constant for `tests/unit/core/mod.rs`.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const UNIT_CORE_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.tests.unit.core";                         // | || [C.3] SEAL_ID   ||
/**
 * Earned compile-time verification baton certifying lockstep Tier-2 closure (`1`).
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const UNIT_CORE_SEALED: u32 = 1;                                                                               // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Suite Verdict Commit Gate & @closing_contract | Z=0 COMMIT ]---------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces the Commit Law in live `const fn` releasing Tier-2 baton `0x0008` + `@closing_contract`.   | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses to sign off external unit closure unless all 4 sections and 6 calipers stand verified.      | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_unit_core` checks 12B POD pins; `commit_unit_core_verdict` returns `Ok(0x0008)`.        | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Suite Commit Law Predicate & Baton Release Gate ([STD]) ]------------------------------------------ | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On Suite Commit Predicate & `0x0008` Verdict Emitter ] - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release Tier-2 baton `0x0008`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_unit_core(card: &UnitCoreFlightCard) -> bool {                                               // | || [C.4] FN_CAN    ||
    ERROR_SEALED == 1                                                                                                // | || [C.4] CAN_R1    ||
        && COMMON_SEALED == 1                                                                                        // | || [C.4] CAN_R2    ||
        && CORE_SEALED == 1                                                                                          // | || [C.4] CAN_R3    ||
        && UNIT_CORE_SEALED == 1                                                                                     // | || [C.4] CAN_SLD   ||
        && !UNIT_CORE_MODULE_ID.is_empty()                                                                           // | || [C.4] CAN_ID    ||
        && card.static_asserts == UNIT_CORE_STATIC_ASSERTS                                                           // | || [C.4] CAN_SA    ||
        && card.unit_tests == UNIT_CORE_TEST_COUNT                                                                   // | || [C.4] CAN_UT    ||
        && card.sections == UNIT_CORE_SECTIONS                                                                       // | || [C.4] CAN_SEC   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si == (UnitCoreStatus::Proceed as i8)                                                          // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_unit_core`] and releases Tier-2 baton (`0x0008`).
 *
 * # Errors
 * Returns `Err("E-TEST-0603")` on halt or `Err("E-TEST-0602")` on rollback/incomplete suite state.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_unit_core_verdict(card: &UnitCoreFlightCard) -> Result<u32, &'static str> {                      // | || [C.4] FN_CMT    ||
    if !can_commit_unit_core(card) {                                                                                 // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (UnitCoreStatus::Halt as i8) {                                    // | || [C.4] CMT_H     ||
            return Err("E-TEST-0603");                                                                               // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_H2    ||
        return Err("E-TEST-0602");                                                                                   // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(UNIT_CORE_BATON_BIT)                                                                                        // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Releases Tier-2 baton `0x0008` ONLY when all 4 sections & 6 calipers pass (`+1:PROCEED`).           | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.unit_test | archetype=rust_closing_port | role=unit_test_suite             | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=test_harness | flight_card=true | readiness_probe=true | module_id=true            | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms every hygiene rule in `omnicheck::core` works cleanly from outside.           : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Mirrors `src/core.rs` 1:1 with Block 3 mock rulers, Block 4 Stage-1 gated        : || [C.5] INTERMED  ||
// ||   :   4-section `#[test]`s + 1x Proof Sheet, and Block 5 Flight Card / commit gate (`rust_closing.unit_test`).    : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Tier-2 external suite proving `HygieneRulers` decoupling,      : || [C.5] ENGINE    ||
// ||   :   `0x0008` Rung-3 baton, `0x000F` foundation rollup, and `E-CORE-1001..1009` Tryte5 polarity cleanly.         : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Stage-1 gate + all 4 core unit sections pass; `0x0008` commits cleanly.    : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Optional test slot pauses calmly at Tryte5 245 without error.              : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Oracle or Proof Sheet mismatch (`0601`/`0602`) triggers DAR triage.        : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken caliper or self-audit (`E-TEST-0603`) locks suite closed.           : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Psalms 26:7 (open:WEB) [C58.189[+0---]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "that I may make the voice of thanksgiving to be heard, and tell of all your wondrous works."               : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
