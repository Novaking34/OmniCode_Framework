// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 7 Tier-2 Scripture Unit Suite     | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/tests/unit/scripture/mod.rs                                                  | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.tests.unit.scripture                                         | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Verification Floor - Tier-2 Isolated 1:1 Unit Mirror for Public `src/scripture/`         | || [M.2] LAYER     ||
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
// || | @system        OmniCode Track 7 Public Scripture Substrate (`omnicheck::scripture`)                             | || [M.4] SYSTEM    ||
// || | @role          Lockstep 1:1 External Unit Verification of All 9 Public `src/scripture/` Modules & Live Ledger   | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Tier-2 Unit Mirror)                               | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(E) isolated crypto/canon/cube/store/ledger/study/seam & live ledger verification (`0x0020`)    | || [M.5] SCALE     ||
// || | @format        rust_vault_unit_test                                                                             | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 (Stage-1 gate) | IDEAL=4 (4-sec suite) | MAX=16B ProofSheet               | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests class:rust_metadata.unit_test schema_tier:standard                                  | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         tests_unit_of: src/scripture/mod.rs | gated_by: screen_stage1_scripture | mounted_by: unit/main  | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Zero external dev-deps, zero unsafe, zero `cipher.rs` secrets, zero #[test] outside Block 4.  | || [M.6] INVAR 2   ||
// || |                3. Gates Sec 1 on Stage-1 Clean Water Filter and verifies live ledger roundtrip & 9 ProofSheets. | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Psalms 119:127                                                                                 : || [Z:-1] KJV (0)  ||
// ||   :   "Therefore I love thy commandments above gold; yea, above fine gold."                                       : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Proverbs 5:21                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "For the ways of man are before the eyes of Yahweh. He examines all his paths."                             : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C65.230[++00+]] (Psalms 119:127) | [C68.14[--00+]] (Proverbs 5:21) dual-witness coordinates   : || [Z:-1] ANCHOR   ||
// ||   : @principle     Isolated unit trials verify every public scripture primitive and live ledger roundtrip         : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:7544eefc4e0a048b999d5d93:891691fccf4c8b42eb51a9e9393c384ca2cc74cc9779fa69      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Verifies every public Bible lookup, cube address, hash ledger parser, study query,   : || [M.8] HUMAN     ||
// ||   :     and Mode A/B cipher boundary works reliably in both local and cloud checkouts.                            : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Mirrors `src/scripture/` 1:1 under `tests/unit/main.rs`, gating Sec 1 on       : || [M.8] INTERMED  ||
// ||   :     `screen_stage1_scripture_baseline()` and verifying all 9 Proof Sheets & live ledger byte-for-byte parity. : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Lockstep Tier-2 `rust_*.unit_test` certifying Rung-5 (`0x0020`,       : || [M.8] ENGINE    ||
// ||   :     wing `0x002F`, cumulative `0x003F`), 44 `OmniDiagCode` polarities, and `ScriptureHubProofSheet`.          : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.unit_test | modules=10 | tags=24 | seal=V2 | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, unit-test ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.         : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Tier-2 Scripture Unit Harness     | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Suite Doc | O.2 Imports | O.3 Pins | O.4 Card & Proof | O.5 Model | O.6 Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Tier-2 Scripture Unit Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.unit_test : External Tier-2 unit-test mirror exercising public `omnicheck::scripture`.  | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Suite Rustdoc       : Multi-line `/*! ... */` header with suite diagnostic codes.          | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Crate Public Imports: Curated named imports from `crate::common`, `scripture::*` & rungs.  | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Vector & Rung Pins  : Rev 5, `0x0020` baton, `0x002F` wing, `0x003F` rollup & quotas.      | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Status, Card & Proof: `UnitScriptureStatus`, 12B FlightCard & 16B ProofSheet POD.          | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Suite Multi-Line Rustdoc Header | Z=0 THRESHOLD ]------------------------------------------------------+ || [O.1] SUITE_DOC ||
// || | DOC: WHAT - Documents the Tier-2 `tests/unit/scripture/mod.rs` mirror and its DAR diagnostic codes via `/*! */`.| || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps external test suites self-describing for humans, IDEs, and CPI-SI DAR triage agents.          | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses Option A multi-line `/*! ... */` docstring window (`<= 100` cols, zero rail pollution).        | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Suite Documentation ([MIN/REQ]) ]------------------------------------------------ | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Tri-Audience Suite Header & Fault Codes ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Tier-2 external unit-test mirror for public `omnicheck::scripture` (`src/scripture/`).
 *
 * # Diagnostic & DAR Suite Codes
 * - `[T-TEST-0800 | Tryte5 246/0xF6 Proceed    | +1:PROCEED]`: All 4 scripture unit sections ok.
 * - `[I-TEST-0800 | Tryte5 245/0xF5 Await      | 0:AWAIT   ]`: Mode B public-only defer at rest.
 * - `[E-TEST-0801 | Tryte5 244/0xF4 Rollback   | -1:ROLLBACK]`: Oracle predicate or roundtrip err.
 * - `[E-TEST-0802 | Tryte5 251/0xFB TrapParity | -1:ROLLBACK]`: Proof Sheet baton contract drift.
 * - `[E-TEST-0803 | Tryte5 243/0xF3 Halt       | NULL:HALT ]`: Suite self-audit or caliper halt.
 *
 * # Clean Water Filter Stage-2 Gate
 * Gates Sec 1 on `crate::common::screen_stage1_scripture_baseline()` before deep unit proofs.
 */                                                                                                                  // | || [O.1] DOC_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-Dep Public Crate Import Firewall | Z=0 FIREWALL ]-------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits `std::fs`, `crate::common`, `omnicheck::scripture::*` & lower-rung seals cleanly.            | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Verifies all 9 public `src/scripture/` modules externally with zero private `cipher.rs` dependency. | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports confined to `O.2.1` with zero leakage into Blocks 3, 4, or 5.                | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Workbench & `omnicheck::scripture` Public Bindings ([MIN/REQ]) ]----------------------------------- | || [O.2.1] TARGET  ||
// || | - - [ Group O.2.1.a: Stage-1 Filter Gate, 8 Public Submodules & Hub Bindings ] - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use std::fs;                                                                                                         // | || [O.2] USE_FS    ||
use crate::common::{                                                                                                 // | || [O.2] USE_W0    ||
    FILTER_TIER_UNIT, assert_proof_released, assert_proof_withheld, assert_tryte5_polarity,                          // | || [O.2] USE_W1    ||
    can_advance_filter_stage, screen_stage1_scripture_baseline, track7_dir,                                          // | || [O.2] USE_W2    ||
};                                                                                                                   // | || [O.2] USE_WE    ||
use omnicheck::common::COMMON_SEALED;                                                                                // | || [O.2] USE_CM    ||
use omnicheck::core::CORE_SEALED;                                                                                    // | || [O.2] USE_CR    ||
use omnicheck::error::{ERROR_SEALED, Tryte5Trunk};                                                                   // | || [O.2] USE_ER    ||
use omnicheck::rules::RULES_SEALED;                                                                                  // | || [O.2] USE_RL    ||
use omnicheck::scripture::{                                                                                          // | || [O.2] USE_S0    ||
    DIAG_SCRIPTURE_HUB_EMPTY, DIAG_SCRIPTURE_HUB_HALT, DIAG_SCRIPTURE_HUB_PARTIAL,                                   // | || [O.2] USE_S1    ||
    DIAG_SCRIPTURE_HUB_REGISTRY, SCRIPTURE_CRATE_BATON_RUNG5, SCRIPTURE_CUMULATIVE_BATON,                            // | || [O.2] USE_S2    ||
    SCRIPTURE_FULL_MASK, SCRIPTURE_HUB_MODULE_ID, SCRIPTURE_MODULE_ID,                                               // | || [O.2] USE_S3    ||
    SCRIPTURE_PUBLIC_SUBMODULES, SCRIPTURE_SEALED, SCRIPTURE_WING_BATON, canon, cipher_seam,                         // | || [O.2] USE_S4    ||
    crypto, cube, is_scripture_public_ready, ledger, ledger_toml, scripture_proof_sheet,                             // | || [O.2] USE_S5    ||
    scripture_public_self_audit, store, study,                                                                       // | || [O.2] USE_S6    ||
};                                                                                                                 // ==| || [O.2] USE_SE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Suite Revision, Baton & Quota Pins | Z=0 PINS ]----------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, Rung-5 baton `0x0020`, wing `0x002F`, rollup `0x003F`, 4 secs, 4 tests & 6 asserts.    | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps external Tier-2 mirror constants synchronized 1:1 with `src/scripture/mod.rs`.                | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Checked statically in Block 4 `A.1` before any runtime test executes.                               | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Baton & 4-Section Test Quotas ([MIN/REQ]) ]---------------------------------------------- | || [O.3.1] VECTORS ||
// || | - - [ Group O.3.1.a: Tier-2 Scripture Unit Mirror Constants ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/** Tier-2 `unit::scripture` suite ABI revision pin (`Rev 5`). */                                                    // | || [O.3] DOC_REV   ||
pub const UNIT_SCRIPTURE_REV: u32 = 5;                                                                             // ==| || [PIN] REV=5     ||
/** Rung-5 baton bit certified by this Tier-2 unit suite (`0x0020`). */                                              // | || [O.3] DOC_BTN   ||
pub const UNIT_SCRIPTURE_BATON_BIT: u32 = 0x0020;                                                                  // ==| || [PIN] BTN=0020  ||
/** Parallel wing baton (`0x000F | 0x0020 == 0x002F`). */                                                            // | || [O.3] DOC_WNG   ||
pub const UNIT_SCRIPTURE_WING_BATON: u32 = 0x002F;                                                                 // ==| || [PIN] WNG=002F  ||
/** Cumulative foundation baton through Rung 5 (`0x003F`). */                                                        // | || [O.3] DOC_CUM   ||
pub const UNIT_SCRIPTURE_CUMULATIVE_BATON: u32 = 0x003F;                                                           // ==| || [PIN] CUM=003F  ||
/** Count of canonical ontological sections (`4`). */                                                                // | || [O.3] DOC_SEC   ||
pub const UNIT_SCRIPTURE_SECTIONS: u8 = 4;                                                                         // ==| || [PIN] SECS=4    ||
/** Count of live `#[test]` functions hosted in Block 4 `A.4` (`4`). */                                              // | || [O.3] DOC_TST   ||
pub const UNIT_SCRIPTURE_TEST_COUNT: u32 = 4;                                                                      // ==| || [PIN] TESTS=4   ||
/** Count of compile-time static calipers pinned in Block 4 `A.1` (`6`). */                                          // | || [O.3] DOC_SA    ||
pub const UNIT_SCRIPTURE_STATIC_ASSERTS: u32 = 6;                                                                  // ==| || [PIN] ASSRT=6   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Quad-State Status, 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]-----------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `UnitScriptureStatus`, 12B `UnitScriptureFlightCard` & 16B `UnitScriptureProofSheet` PODs.  | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Provides uniform stack-only C-ABI telemetry for Tier-2 scripture isolation readiness.               | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(i8)]` enum + `#[repr(C)]` zero-padding PODs pinned statically in Block 4 `A.1`.             | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Unit Scripture Status Enum & Proof PODs ([STD]) ]-------------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: UnitScriptureStatus, 12B Flight Card & 16B Proof Sheet ] - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/** Quad-state T4 outcome for the Tier-2 `unit::scripture` verification suite (`+1/0/-1/-2`). */                     // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum UnitScriptureStatus {                                                                                       // | || [O.4] ST_DEF    ||
    /** All 4 scripture unit sections and Stage-1 gate cleared (`+1:PROCEED`). */                                    // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Suite resting calmly at standby (`0:AWAIT`). */                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** Scripture oracle predicate or Proof Sheet contract drifted (`-1:ROLLBACK`). */                               // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Caliper or self-audit tripwire fired (`NULL:HALT`). */                                                       // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/** Fixed 12-byte `#[repr(C)]` zero-padding Tier-2 Scripture Unit Flight Card POD. */                                // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct UnitScriptureFlightCard {                                                                                 // | || [O.4] FC_DEF    ||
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
/** Fixed 16-byte `#[repr(C)]` zero-padding Tier-2 Scripture Unit Proof Sheet POD. */                                // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct UnitScriptureProofSheet {                                                                                 // | || [O.4] PS_DEF    ||
    /** Earned Tier-2 baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`). */                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold). */                               // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else suite DAR subcode (`802` or `803`). */                                                 // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 static calipers & Stage-1 gate verdict (`+1` or `-2`). */                                          // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 self-audit verdict (`+1` or `-2`). */                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 live scripture hub Proof Sheet verdict (`+1`, `0`, `-1`, or `-2`). */                              // | || [O.4] PS_F6     ||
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
// ||   : For Everyday Builders: Confirms all 9 public scripture tools work faithfully in local and cloud checkouts.    : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Locks Stage-1 filter gate, 8 public submodules & hub exports inside Block 2      : || [O.5] INTERMED  ||
// ||   :   without referencing private `cipher.rs`, proving Mode A/B sovereignty externally.                           : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Tier-2 `rust_opening.unit_test` pinning Rung-5 (`0x0020`,      : || [O.5] ENGINE    ||
// ||   :   wing `0x002F`, cumulative `0x003F`) PODs ahead of Block 3 synthetic fixtures & Block 4 4-section proofs.    : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.unit_test | zero_deps=true | zero_unsafe=true | repr_c=true                : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Scripture Unit Fixtures & Oracles         | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Live Ledger | [B.2] Fault Probes | [B.3] Oracles | [B.4] WHY & Contract       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] rust_body.unit_test : Tier-2 isolated fixtures, live ledger probe & Stage-1 filter gate oracle.       | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Live Ledger      : `load_live_scripture_ledger_bytes` & `sample_unit_valid_v2_token`.        | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Fault Probes     : `sample_unit_bad_toml_bytes` & adversarial canon/cube/crypto checks.      | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Stage-2 Oracles  : `verify_stage1_scripture_filter_gate` & `eval_unit_scripture_oracle`.     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY : Strict zero-`#[test]` Body boundary + `@body_contract`.                   | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Live Ledger Loader & Valid V2 Syntax Fixtures | Z=0 FIXTURES ]--------------------------------+ || [B.1] FIXTURES  ||
// || | DOC: WHAT - Loads live `validator/ledger/scripture_hash_ledger.toml` bytes & builds valid V2 syntax strings.    | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Proves byte-identical TOML parsing/rendering over the real Track 7 ledger in Mode A and Mode B.     | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Uses `track7_dir()` cleanly inside `B.1.1` with zero private `cipher.rs` dependency.                | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Live Ledger Reader & Valid V2 Token Builder ([MIN/REQ]) ]------------------------------------------ | || [B.1.1] NOM_FNS ||
// || | - - [ Group B.1.1.a: Disk Ledger Loader & 88-Char V2 Token Constructor ] - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Reads the live Track 7 `validator/ledger/scripture_hash_ledger.toml` bytes from disk.
 */                                                                                                                  // | || [B.1] DOC_LDG   ||
#[must_use]                                                                                                          // | || [B.1] MU_LDG    ||
pub fn load_live_scripture_ledger_bytes() -> Option<Vec<u8>> {                                                       // | || [B.1] FN_LDG    ||
    let p = track7_dir().join("validator").join("ledger").join("scripture_hash_ledger.toml");                        // | || [B.1] LD_P      ||
    fs::read(p).ok()                                                                                                 // | || [B.1] LD_RET    ||
}                                                                                                                    // | || [B.1] FN_LDGE   ||
/**
 * Constructs a syntactically valid 88-character V2 open-mode seal token for isolated unit tests.
 */                                                                                                                  // | || [B.1] DOC_V2    ||
#[must_use]                                                                                                          // | || [B.1] MU_V2     ||
pub fn sample_unit_valid_v2_token() -> String {                                                                      // | || [B.1] FN_V2     ||
    format!("{}O:{}:{}", crypto::PUBLIC_SEAL_V2_PREFIX, "a".repeat(24), "b".repeat(48))                              // | || [B.1] V2_RET    ||
}                                                                                                                    // | || [B.1] FN_V2E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Adversarial Scripture Byte & Input Fault Vectors | Z=0 FAULTS ]-----------------------------+ || [B.2] FAULTS    ||
// || | DOC: WHAT - Supplies invalid UTF-8 bytes & bad syntax inputs exercising every public leaf's fail-closed paths.  | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees every public `src/scripture/` module rejects bad input with zero panics or leaks.        | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Static byte slices cleanly inside `B.2.1` consumed by Block 4 `Sec 2` unit tests.                   | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Invalid UTF-8 & Malformed Ledger Fault Vectors ([MIN/REQ]) ]--------------------------------------- | || [B.2.1] FAULT_FN||
// || | - - [ Group B.2.1.a: Bad UTF-8 Bytes & Malformed Token Vector ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/** Invalid UTF-8 payload triggering `DIAG_SEAL_LTOML_UTF8` (`501`). */                                              // | || [B.2] DOC_U8    ||
pub const UNIT_BAD_UTF8_LEDGER: &[u8] = &[0xFF, 0xFE, 0xFD];                                                         // | || [B.2] U8_DEF    ||
/** Empty whitespace ledger payload triggering `DIAG_SEAL_LTOML_EMPTY` (`503`). */                                   // | || [B.2] DOC_EM    ||
pub const UNIT_EMPTY_LEDGER: &[u8] = b"   \n\n  ";                                                                   // | || [B.2] EM_DEF    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Stage-1 Filter Gate & Scripture Tier-2 Oracle | Z=0 ORACLE ]----------------------------------+ || [B.3] ORACLE    ||
// || | DOC: WHAT - Checks Stage-1 Clean Water Filter gate & evaluates `scripture_proof_sheet` readiness into T4.       | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces `functional --> unit` progression cleanly before deeper scripture unit claims pass.        | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `screen_stage1_scripture_baseline()` and `scripture_proof_sheet(SCRIPTURE_FULL_MASK)` once.   | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Stage-1 Filter Check & Tier-2 Oracle Evaluator ([MIN/REQ]) ]--------------------------------------- | || [B.3.1] ORACLE_F||
// || | - - [ Group B.3.1.a: Clean Water Filter Advancement & Suite Status Selector ] - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Returns `true` when Stage-1 functional baseline for `scripture` clears advancement to Tier-2.
 */                                                                                                                  // | || [B.3] DOC_SG    ||
#[must_use]                                                                                                          // | || [B.3] MU_SG     ||
pub fn verify_stage1_scripture_filter_gate() -> bool {                                                               // | || [B.3] FN_SG     ||
    let s1 = screen_stage1_scripture_baseline();                                                                     // | || [B.3] SG_S1     ||
    can_advance_filter_stage(&s1, FILTER_TIER_UNIT)                                                                // ==| || [B.3] SG_RET    ||
}                                                                                                                    // | || [B.3] FN_SGE    ||
/**
 * Evaluates Stage-1 filter clearance plus `scripture_proof_sheet` into [`UnitScriptureStatus`].
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub fn eval_unit_scripture_oracle() -> UnitScriptureStatus {                                                         // | || [B.3] FN_EV     ||
    if SCRIPTURE_SEALED != 1                                                                                         // | || [B.3] EV_H0     ||
        || RULES_SEALED != 1                                                                                         // | || [B.3] EV_H1     ||
        || CORE_SEALED != 1                                                                                          // | || [B.3] EV_H2     ||
        || COMMON_SEALED != 1                                                                                        // | || [B.3] EV_H3     ||
        || ERROR_SEALED != 1                                                                                         // | || [B.3] EV_H4     ||
    {                                                                                                                // | || [B.3] EV_HB     ||
        return UnitScriptureStatus::Halt;                                                                            // | || [B.3] EV_HR     ||
    }                                                                                                                // | || [B.3] EV_HE     ||
    let ps = scripture_proof_sheet(SCRIPTURE_FULL_MASK);                                                             // | || [B.3] EV_PS     ||
    if verify_stage1_scripture_filter_gate() && ps.earned_baton != 0 && ps.validity == 1 {                           // | || [B.3] EV_P      ||
        UnitScriptureStatus::Proceed                                                                               // ==| || [B.3] EV_PR     ||
    } else {                                                                                                         // | || [B.3] EV_R      ||
        UnitScriptureStatus::Rollback                                                                                // | || [B.3] EV_RR     ||
    }                                                                                                                // | || [B.3] EV_E      ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Prepares live ledger & synthetic test vectors cleanly before Tier-2 trials run.        : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Keeps live ledger loading, fault payloads & Stage-1 filter gate checks strictly  : || [B.4] INTERMED  ||
// ||   :   in Block 3 so Block 4 owns every `#[test]` cleanly (`no_leak=true`) across Mode A and Mode B.               : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Tier-2 `rust_body.unit_test` proving Rung-5 public isolation   : || [B.4] ENGINE    ||
// ||   :   with zero `cipher.rs` secrets ahead of Block 4 4-section verification & `0x0020` baton commit.              : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.unit_test | archetype=verification_probe | subsystems=3 | zero_deps=true       : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri                                                : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTRACT++||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Tier-2 Scripture Bench  | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Tier-2 Scripture Unit 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]-------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.unit_test : External Tier-2 unit bench, Signal Triad, 4 `#[test]`s & 16B Proof Sheet.      | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 compile-time calipers pinning Rev 5, `0x0020`, `0x003F`, seals & PODs.     | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `unit_scripture_self_audit` verifying hub ID & `scripture_public_self_audit`.| || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `unit_scripture_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP`.        | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Tests  : 4 live `#[test]` functions mirroring all 9 public `src/scripture/` modules.  | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `unit_scripture_proof_sheet` (16B POD, 1x eval, baton `0x0020`).  | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`archetype=rust_unit_suite`).          | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT | -1:ROLLBACK (`E-TEST-0801/0802`) | NULL:HALT (`E-TEST-0803`).              | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (6 Compile-Time Calipers) | Z=0 CALIBERS ]----------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 6 compile-time assertions for Rev 5, `0x0020`/`0x002F`/`0x003F`, Rung 1..5 seals & POD sizes. | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Fails compilation immediately if `omnicheck::scripture` baton or Tier-2 mirror POD layout drifts.   | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluated by `rustc` at zero runtime cost before any Tier-2 unit `#[test]` executes.                | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Seal, Baton & POD Layout Calipers ([MIN/REQ]) ]--------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Compile-Time Tier-2 Scripture Unit Invariants ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(                                                                                               // | || [A.1] REV_0     ||
    UNIT_SCRIPTURE_REV == 5 && UNIT_SCRIPTURE_SECTIONS == 4 && UNIT_SCRIPTURE_TEST_COUNT == 4                        // | || [A.1] REV_1     ||
        && UNIT_SCRIPTURE_STATIC_ASSERTS == 6                                                                        // | || [A.1] REV_2     ||
);                                                                                                                 // ==| || [A.1] REV_PIN   ||
const _: () = assert!(                                                                                               // | || [A.1] BTN_0     ||
    UNIT_SCRIPTURE_BATON_BIT == SCRIPTURE_CRATE_BATON_RUNG5                                                          // | || [A.1] BTN_1     ||
        && UNIT_SCRIPTURE_WING_BATON == SCRIPTURE_WING_BATON                                                         // | || [A.1] BTN_2     ||
        && UNIT_SCRIPTURE_CUMULATIVE_BATON == SCRIPTURE_CUMULATIVE_BATON                                             // | || [A.1] BTN_3     ||
);                                                                                                                 // ==| || [A.1] BTN_PIN   ||
const _: () = assert!(                                                                                               // | || [A.1] SL_0      ||
    ERROR_SEALED == 1 && COMMON_SEALED == 1 && CORE_SEALED == 1 && RULES_SEALED == 1                                 // | || [A.1] SL_1      ||
        && SCRIPTURE_SEALED == 1                                                                                     // | || [A.1] SL_2      ||
);                                                                                                                 // ==| || [A.1] SEAL_PIN  ||
const _: () = assert!(std::mem::size_of::<UnitScriptureFlightCard>() == 12);                                       // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(std::mem::size_of::<UnitScriptureProofSheet>() == 16);                                       // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (UnitScriptureStatus::Proceed as i8) == 1 && (UnitScriptureStatus::Await as i8) == 0                             // | || [A.1] T4_POS    ||
        && (UnitScriptureStatus::Rollback as i8) == -1 && (UnitScriptureStatus::Halt as i8) == -2                    // | || [A.1] T4_NEG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Suite Self-Audit) | Z=0 RUNTIME PROBE ]-------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `unit_scripture_self_audit` verifying hub IDs & `scripture_public_self_audit()`.               | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees Tier-2 scripture mirror fails closed if hub identity or upstream self-audit regresses.   | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure non-destructive check consumed 1x by `unit_scripture_proof_sheet` and Block 4 `#[test]`s.      | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Tier-2 Scripture Suite Self-Audit Probe ([MIN/REQ]) ]---------------------------------------------- | || [A.2.1] PROBE   ||
// || | - - [ Group A.2.1.a: Module Identity & Public Scripture Self-Audit Verification ] - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Runs non-destructive self-audit verifying scripture IDs & `scripture_public_self_audit()`.
 *
 * # Errors
 * Returns `Err(...)` if identity constants drift or `scripture_public_self_audit()` rejects.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn unit_scripture_self_audit() -> Result<(), &'static str> {                                                     // | || [A.2] SELF      ||
    if SCRIPTURE_MODULE_ID.is_empty()                                                                                // | || [A.2] SA_ID0    ||
        || SCRIPTURE_HUB_MODULE_ID.is_empty()                                                                        // | || [A.2] SA_ID1    ||
        || UNIT_SCRIPTURE_MODULE_ID.is_empty()                                                                       // | || [A.2] SA_ID2    ||
    {                                                                                                                // | || [A.2] SA_IDB    ||
        return Err("[E-TEST-0803] scripture unit ID empty");                                                         // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_IDE    ||
    scripture_public_self_audit()                                                                                  // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `unit_scripture_triad_gate` (`Catch`/`Throw`/`Tripwire`) + 4-Signal Quad & `DAR_MAP`.          | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) when self-audit trips before releasing Tier-2 scripture baton `0x0020`.       | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `unit_scripture_self_audit()` then delegates to `eval_unit_scripture_oracle()` cleanly.       | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Suite Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------ | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the Tier-2 `unit::scripture` Signal Triad gate returning [`UnitScriptureStatus`].
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] TG_MU     ||
pub fn unit_scripture_triad_gate() -> UnitScriptureStatus {                                                          // | || [A.3] TRIAD_FN  ||
    if unit_scripture_self_audit().is_err() {                                                                        // | || [A.3] GATE_WIRE ||
        return UnitScriptureStatus::Halt;                                                                            // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    eval_unit_scripture_oracle()                                                                                   // ==| || [A.3] EVAL_RET  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Tier-2 Scripture Unit Signal Semantics              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_0x0020@R20 | A.2=scripture_audit@R10 | A.3=triad_gate@R15 | A.4=four_sec_tests@R5            | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Live Four-Section Scripture Unit Tests | Z=0 UNIT_TESTS ]-------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Executes 4 canonical Tier-2 `#[test]` cases gated on Stage-1 Clean Water Filter baseline.           | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Certifies all 9 public `src/scripture/` modules, live ledger roundtrip & 9 Proof Sheets 1:1.        | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Executed via `cargo test --test unit_tests scripture::` with zero `#[test]` leakage outside B4.     | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Tier-2 Scripture Unit Test Cases ([STD]) ]-------------------------------------------- | || [A.4.1] UNIT_FNS||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[test]                                                                                                              // | || [A.4] T1_ATTR   ||
fn test_unit_scripture_sec1_always_pass_stage1_gate_and_live_ledger() {                                              // | || [A.4] SEC1_PASS ||
    assert!(verify_stage1_scripture_filter_gate());                                                                  // | || [A.4] T1_S1     ||
    let ok_tok = sample_unit_valid_v2_token();                                                                       // | || [A.4] T1_TOK    ||
    assert!(crypto::is_valid_seal_v2_syntax(&ok_tok));                                                               // | || [A.4] T1_V2     ||
    assert_eq!(canon::CANON_TOTAL_BOOKS, 66);                                                                        // | || [A.4] T1_CN     ||
    assert_eq!(cube::coord_from_ordinal(1).label, "C0.0[-----]");                                                    // | || [A.4] T1_CB     ||
    assert!(store::prelock_sentinel_for_trite(255).is_some());                                                       // | || [A.4] T1_ST     ||
    let raw = load_live_scripture_ledger_bytes().expect("live scripture_hash_ledger.toml");                          // | || [A.4] T1_LD0    ||
    let ldg = ledger::ScriptureLedger::from_toml_bytes(&raw).expect("parse live ledger");                            // | || [A.4] T1_LD1    ||
    assert!(!ldg.entries.is_empty());                                                                                // | || [A.4] T1_LD2    ||
    assert_eq!(ldg.verify_chain_integrity(), Ok(ldg.entries.len()));                                                 // | || [A.4] T1_LD3    ||
    let out = ldg.to_toml_string();                                                                                  // | || [A.4] T1_LD4    ||
    let reparsed = ledger::ScriptureLedger::from_toml_bytes(out.as_bytes()).expect("reparse");                       // | || [A.4] T1_LD5    ||
    assert_eq!(reparsed.entries.len(), ldg.entries.len());                                                           // | || [A.4] T1_LD6    ||
    assert_eq!(reparsed.to_toml_string(), out);                                                                      // | || [A.4] T1_LD7    ||
}                                                                                                                    // | || [A.4] T1_END    ||
#[test]                                                                                                              // | || [A.4] T2_ATTR   ||
fn test_unit_scripture_sec2_never_fail_faults_and_mode_b_seam() {                                                    // | || [A.4] SEC2_FAIL ||
    assert!(crypto::decode_hex("zz").is_err());                                                                      // | || [A.4] T2_CR     ||
    let bad_chap = canon::validate_canonical_citation("Genesis", 99, 1);                                             // | || [A.4] T2_CN0    ||
    assert_eq!(bad_chap, Err(canon::DIAG_SEAL_CANON_BAD_CHAPTER));                                                   // | || [A.4] T2_CN     ||
    assert_eq!(cube::parse_cube_coord_label("BAD"), Err(cube::DIAG_SEAL_CUBE_BAD_LABEL));                            // | || [A.4] T2_CB     ||
    assert!(store::validate_distinct_witness_refs("Genesis 1:1", "Genesis 1:1").is_err());                           // | || [A.4] T2_ST     ||
    let bad_u8 = ledger_toml::parse_ledger_toml_entries(UNIT_BAD_UTF8_LEDGER);                                       // | || [A.4] T2_LT1A   ||
    assert_eq!(bad_u8, Err(ledger_toml::DIAG_SEAL_LTOML_UTF8));                                                      // | || [A.4] T2_LT1    ||
    let empty_st = ledger_toml::eval_ledger_toml_status(Some(UNIT_EMPTY_LEDGER));                                    // | || [A.4] T2_LT2A   ||
    assert_eq!(empty_st, ledger_toml::LedgerTomlStatus::Await);                                                      // | || [A.4] T2_LT2    ||
    assert_eq!(study::eval_study_query_status(Some("   ")), study::StudyStatus::Rollback);                           // | || [A.4] T2_SD     ||
    let mode_b = cipher_seam::CipherAvailability::ModeBPublicOnly;                                                   // | || [A.4] T2_MB     ||
    let seam_st = cipher_seam::eval_cipher_seam_status(Some(mode_b));                                                // | || [A.4] T2_SM0    ||
    assert_eq!(seam_st, cipher_seam::CipherSeamStatus::Await);                                                       // | || [A.4] T2_SM     ||
    let ps_bad_c = crypto::crypto_proof_sheet(Some("MALFORMED"));                                                    // | || [A.4] T2_PC     ||
    let ps_bad_s = study::study_proof_sheet(Some("   "));                                                            // | || [A.4] T2_PS     ||
    assert_proof_withheld(ps_bad_c.earned_baton, ps_bad_c.validity, "crypto malformed token");                       // | || [A.4] T2_WC     ||
    assert_proof_withheld(ps_bad_s.earned_baton, ps_bad_s.validity, "study empty query");                            // | || [A.4] T2_WS     ||
}                                                                                                                    // | || [A.4] T2_END    ||
#[test]                                                                                                              // | || [A.4] T3_ATTR   ||
fn test_unit_scripture_sec3_invariants_hub_codes_and_tryte5() {                                                      // | || [A.4] SEC3_INV  ||
    assert_eq!(SCRIPTURE_PUBLIC_SUBMODULES.len(), 8);                                                                // | || [A.4] T3_CNT    ||
    assert_tryte5_polarity(DIAG_SCRIPTURE_HUB_HALT, Tryte5Trunk::Halt, -2, "0801");                                  // | || [A.4] T3_H1     ||
    assert_tryte5_polarity(DIAG_SCRIPTURE_HUB_EMPTY, Tryte5Trunk::Rollback, -1, "0802");                             // | || [A.4] T3_H2     ||
    assert_tryte5_polarity(DIAG_SCRIPTURE_HUB_PARTIAL, Tryte5Trunk::Await, 0, "0803");                               // | || [A.4] T3_H3     ||
    assert_tryte5_polarity(DIAG_SCRIPTURE_HUB_REGISTRY, Tryte5Trunk::TrapParityCrc, -1, "0804");                     // | || [A.4] T3_H4     ||
    assert_tryte5_polarity(crypto::DIAG_SEAL_CRYPTO_HALT, Tryte5Trunk::Halt, -2, "0105");                            // | || [A.4] T3_C1     ||
    assert_tryte5_polarity(canon::DIAG_SEAL_CANON_HALT, Tryte5Trunk::Halt, -2, "0204");                              // | || [A.4] T3_C2     ||
    assert_tryte5_polarity(cube::DIAG_SEAL_CUBE_HALT, Tryte5Trunk::Halt, -2, "0304");                                // | || [A.4] T3_C3     ||
    assert_tryte5_polarity(store::DIAG_SEAL_STORE_HALT, Tryte5Trunk::Halt, -2, "0406");                              // | || [A.4] T3_C4     ||
    assert_tryte5_polarity(ledger_toml::DIAG_SEAL_LTOML_HALT, Tryte5Trunk::Halt, -2, "0504");                        // | || [A.4] T3_C5     ||
    assert_tryte5_polarity(ledger::DIAG_SEAL_LEDGER_HALT, Tryte5Trunk::Halt, -2, "0516");                            // | || [A.4] T3_C6     ||
    assert_tryte5_polarity(study::DIAG_SEAL_STUDY_SELAH_DEFER, Tryte5Trunk::Await, 0, "0605");                       // | || [A.4] T3_C7     ||
    assert_tryte5_polarity(cipher_seam::DIAG_SEAL_SEAM_MODE_B, Tryte5Trunk::Await, 0, "0002");                       // | || [A.4] T3_C8     ||
    assert_eq!(SCRIPTURE_MODULE_ID, "omnicode.track7.validator.omnicheck.scripture");                                // | || [A.4] T3_SID    ||
    assert_eq!(SCRIPTURE_HUB_MODULE_ID, SCRIPTURE_MODULE_ID);                                                        // | || [A.4] T3_HID    ||
    let expected_uid = "omnicode.track7.validator.omnicheck.tests.unit.scripture";                                   // | || [A.4] T3_UID0   ||
    assert_eq!(UNIT_SCRIPTURE_MODULE_ID, expected_uid);                                                              // | || [A.4] T3_UID    ||
}                                                                                                                    // | || [A.4] T3_END    ||
#[test]                                                                                                              // | || [A.4] T4_ATTR   ||
fn test_unit_scripture_sec4_emergence_nine_proof_sheets_and_commit() {                                               // | || [A.4] SEC4_EMER ||
    let ps_cr = crypto::crypto_proof_sheet(None);                                                                    // | || [A.4] T4_CR     ||
    let ps_cn = canon::canon_proof_sheet(None);                                                                      // | || [A.4] T4_CN     ||
    let ps_cb = cube::cube_proof_sheet(None);                                                                        // | || [A.4] T4_CB     ||
    let ps_st = store::store_proof_sheet(None);                                                                      // | || [A.4] T4_ST     ||
    let ps_lt = ledger_toml::ledger_toml_proof_sheet(None);                                                          // | || [A.4] T4_LT     ||
    let ps_lg = ledger::ledger_proof_sheet(None);                                                                    // | || [A.4] T4_LG     ||
    let ps_sd = study::study_proof_sheet(None);                                                                      // | || [A.4] T4_SD     ||
    let ps_sm = cipher_seam::cipher_seam_proof_sheet(None);                                                          // | || [A.4] T4_SM     ||
    let ps_hb = scripture_proof_sheet(SCRIPTURE_FULL_MASK);                                                          // | || [A.4] T4_HB     ||
    assert_proof_released(ps_cr.earned_baton, ps_cr.validity, ps_cr.t4_verdict, "crypto proof");                     // | || [A.4] T4_R1     ||
    assert_proof_released(ps_cn.earned_baton, ps_cn.validity, ps_cn.t4_verdict, "canon proof");                      // | || [A.4] T4_R2     ||
    assert_proof_released(ps_cb.earned_baton, ps_cb.validity, ps_cb.t4_verdict, "cube proof");                       // | || [A.4] T4_R3     ||
    assert_proof_released(ps_st.earned_baton, ps_st.validity, ps_st.t4_verdict, "store proof");                      // | || [A.4] T4_R4     ||
    assert_proof_released(ps_lt.earned_baton, ps_lt.validity, ps_lt.t4_verdict, "ltoml proof");                      // | || [A.4] T4_R5     ||
    assert_proof_released(ps_lg.earned_baton, ps_lg.validity, ps_lg.t4_verdict, "ledger proof");                     // | || [A.4] T4_R6     ||
    assert_proof_released(ps_sd.earned_baton, ps_sd.validity, ps_sd.t4_verdict, "study proof");                      // | || [A.4] T4_R7     ||
    assert_proof_released(ps_sm.earned_baton, ps_sm.validity, ps_sm.t4_verdict, "seam proof");                       // | || [A.4] T4_R8     ||
    assert_proof_released(ps_hb.earned_baton, ps_hb.validity, ps_hb.t4_verdict, "hub proof");                        // | || [A.4] T4_R9     ||
    assert!(unit_scripture_self_audit().is_ok() && is_scripture_public_ready());                                     // | || [A.4] T4_RDY    ||
    let ps = unit_scripture_proof_sheet();                                                                           // | || [A.4] T4_PS     ||
    let card = unit_scripture_flight_card();                                                                         // | || [A.4] T4_FC     ||
    assert_proof_released(ps.earned_baton, ps.validity, ps.t4_verdict, "unit_scripture proof");                      // | || [A.4] T4_PR     ||
    assert_eq!(ps.criteria_mask, 0x000F);                                                                            // | || [A.4] T4_MSK    ||
    assert_eq!(unit_scripture_triad_gate(), UnitScriptureStatus::Proceed);                                           // | || [A.4] T4_TG     ||
    assert_eq!(project_unit_scripture_double_rail(&card), "CLEAR:PROCEED");                                          // | || [A.4] T4_DR     ||
    assert_eq!(project_unit_scripture_tryte5(&card), Tryte5Trunk::Proceed.as_u8());                                  // | || [A.4] T4_T5     ||
    assert_eq!(commit_unit_scripture_verdict(&card), Ok(UNIT_SCRIPTURE_BATON_BIT));                                  // | || [A.4] T4_CMT    ||
    assert!(is_unit_scripture_ready() && unit_scripture_status() == "READY");                                        // | || [A.4] T4_OK     ||
}                                                                                                                    // | || [A.4] T4_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Tier-2 Scripture Unit Proof Sheet Synthesizer (1x) | Z=0 PROOF SYNTHESIS ]----------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `UnitScriptureProofSheet` evaluating Sec 1..Sec 4 once (`1x`) + `0x0020` relay.     | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Hands Block 5 one verified Tier-2 POD without re-running scripture probes per caller query.         | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `C.1` (`unit_scripture_flight_card`) & `C.4` (`commit_unit_scripture`).      | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Scripture Unit Proof Sheet Synthesizer ([STD]) ]------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `unit_scripture_proof_sheet` & Baton Interlock ] - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates Tier-2 `unit::scripture` criteria once (`1x`) into [`UnitScriptureProofSheet`].
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn unit_scripture_proof_sheet() -> UnitScriptureProofSheet {                                                     // | || [A.5] FN_PS     ||
    let sec1: i8 = if UNIT_SCRIPTURE_REV == 5                                                                        // | || [A.5] PS_S1A    ||
        && ERROR_SEALED == 1                                                                                         // | || [A.5] PS_S1B    ||
        && COMMON_SEALED == 1                                                                                        // | || [A.5] PS_S1C    ||
        && CORE_SEALED == 1                                                                                          // | || [A.5] PS_S1D    ||
        && RULES_SEALED == 1                                                                                         // | || [A.5] PS_S1E    ||
        && SCRIPTURE_SEALED == 1                                                                                     // | || [A.5] PS_S1F    ||
        && verify_stage1_scripture_filter_gate()                                                                     // | || [A.5] PS_S1G    ||
    {                                                                                                                // | || [A.5] PS_S1H    ||
        1                                                                                                            // | || [A.5] PS_S1I    ||
    } else {                                                                                                         // | || [A.5] PS_S1J    ||
        -2                                                                                                           // | || [A.5] PS_S1K    ||
    };                                                                                                               // | || [A.5] PS_S1     ||
    let sec2: i8 = if unit_scripture_self_audit().is_ok() { 1 } else { -2 };                                         // | || [A.5] PS_S2     ||
    let hub_ps = scripture_proof_sheet(SCRIPTURE_FULL_MASK);                                                         // | || [A.5] PS_HUB    ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 && hub_ps.earned_baton != 0 {                                             // | || [A.5] PS_S3A    ||
        UnitScriptureStatus::Proceed as i8                                                                           // | || [A.5] PS_S3B    ||
    } else if sec1 <= 0 || sec2 <= 0 {                                                                               // | || [A.5] PS_S3C    ||
        UnitScriptureStatus::Halt as i8                                                                              // | || [A.5] PS_S3D    ||
    } else {                                                                                                         // | || [A.5] PS_S3E    ||
        UnitScriptureStatus::Rollback as i8                                                                          // | || [A.5] PS_S3F    ||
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
        803                                                                                                          // | || [A.5] PS_E3     ||
    } else {                                                                                                         // | || [A.5] PS_E4     ||
        802                                                                                                          // | || [A.5] PS_E5     ||
    };                                                                                                               // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (UNIT_SCRIPTURE_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                             // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    UnitScriptureProofSheet {                                                                                        // | || [A.5] PS_LIT    ||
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
// ||   : For Everyday Builders: Confirms all 9 public scripture tools & the live hash ledger hold accurately.          : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pins 6 static calipers, `unit_scripture_self_audit`, Signal Triad, 4 `#[test]`   : || [A.6] INTERMED  ||
// ||   :   sections & executable `unit_scripture_proof_sheet` inside Block 4 with zero `cipher.rs` dependency.         : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Lockstep Tier-2 `rust_audit.unit_test` (`0x0020`, `0x002F`, `0x003F`)   : || [A.6] ENGINE    ||
// ||   :   certifying all 9 public `src/scripture/` Proof Sheets across Mode A and Mode B clean-room checkouts.        : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Suite Readiness : `unit_scripture_flight_card`, `is_unit_scripture_ready` & status. | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors  : Live Double-Rail & Tryte5 projectors + 4 safe-stop exits.         | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Suite Seal      : `UNIT_SCRIPTURE_MODULE_ID`, `UNIT_SCRIPTURE_SEALED` & A.5 ref.    | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate     : `can_commit_unit_scripture`, `commit_unit_scripture_verdict`.     | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd  : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Suite Flight Card & Readiness Port (`main()` [OMITTED]) | Z=0 EXEC ]---------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Populates 12B `UnitScriptureFlightCard` & publishes `is_unit_scripture_ready` & status port.        | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Tier-2 suite readiness telemetry O(1) while Cargo drives Block 4 `#[test]` execution.         | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Block 4 `unit_scripture_proof_sheet()` once (`1x`) without repeating hub audits.          | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Suite Flight Card & Readiness Handshake ([MIN/REQ]) ]---------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Rollup & Status Port ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * Populates a 12-byte stack [`UnitScriptureFlightCard`] from [`unit_scripture_proof_sheet`] (`1x`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn unit_scripture_flight_card() -> UnitScriptureFlightCard {                                                     // | || [C.1] FN_FC     ||
    let ps = unit_scripture_proof_sheet();                                                                           // | || [C.1] FC_PS     ||
    UnitScriptureFlightCard {                                                                                        // | || [C.1] FC_LIT    ||
        static_asserts: UNIT_SCRIPTURE_STATIC_ASSERTS,                                                               // | || [C.1] FC_SA     ||
        unit_tests: UNIT_SCRIPTURE_TEST_COUNT,                                                                       // | || [C.1] FC_UT     ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        sections: UNIT_SCRIPTURE_SECTIONS,                                                                           // | || [C.1] FC_SEC    ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when this Tier-2 unit mirror earns its `0x0020` baton via Block 4 `A.5`.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_unit_scripture_ready() -> bool {                                                                           // | || [C.1] FN_RDY    ||
    unit_scripture_proof_sheet().earned_baton != 0                                                                   // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for Tier-2 `unit::scripture` mirror diagnostics.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn unit_scripture_status() -> &'static str {                                                                     // | || [C.1] FN_STS    ||
    if is_unit_scripture_ready() { "READY" } else { "UNAVAILABLE" }                                                  // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || | NOTE (Test Harness): Custom `fn main()` is intentionally [OMITTED]; `cargo test` drives Block 4 `#[test]`s.     | || [C.1] OMIT_NOTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Live Double-Rail DAR Projectors | Z=0 PROJECT ]--------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `UnitScriptureFlightCard` onto 4 safe-stop T4 exits, Double-Rail labels & Tryte5 octets.   | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Tier-2 public scripture mirror faults legible across Mode A and Mode B clean-room runs.       | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors reverse-walk `Closing <-- Audit <-- Hub` onto `CLEAR/THROW/TRIP` & `243..246`.     | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live Projectors ([MIN/REQ]) ]----------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Reverse-Walk Rails & Projection Functions ] - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( All 9 public modules & live ledger clear Tier-2 unit mirror (`0x0020` / `0x003F`) ) | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Mode B public-only defer resting cleanly at Tryte5 245 without losing baton )       | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Public oracle or roundtrip drift -> Closing <-- Audit via `E-TEST-0801/0802` )      | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken caliper or self-audit halts mirror closed via `E-TEST-0803` )                | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`UnitScriptureFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` label.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_unit_scripture_double_rail(card: &UnitScriptureFlightCard) -> &'static str {                    // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (UnitScriptureStatus::Halt as i8) {                                   // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (UnitScriptureStatus::Rollback as i8) {                                               // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (UnitScriptureStatus::Await as i8) {                                                  // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`UnitScriptureFlightCard`] onto its Tryte5 sentinel octet (`243..=246`).
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_unit_scripture_tryte5(card: &UnitScriptureFlightCard) -> u8 {                                   // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= (UnitScriptureStatus::Halt as i8) {                                   // | || [C.2] PT5_H     ||
        Tryte5Trunk::Halt.as_u8()                                                                                    // | || [C.2] PT5_HR    ||
    } else if card.micro_si == (UnitScriptureStatus::Rollback as i8) {                                               // | || [C.2] PT5_R     ||
        Tryte5Trunk::Rollback.as_u8()                                                                                // | || [C.2] PT5_RR    ||
    } else if card.micro_si == (UnitScriptureStatus::Await as i8) {                                                  // | || [C.2] PT5_A     ||
        Tryte5Trunk::Await.as_u8()                                                                                   // | || [C.2] PT5_AR    ||
    } else {                                                                                                         // | || [C.2] PT5_P     ||
        Tryte5Trunk::Proceed.as_u8()                                                                               // ==| || [C.2] PT5_PR    ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Unit Mirror Identity Seal & Earned Baton | Z=0 RECORD ]-----------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `UNIT_SCRIPTURE_MODULE_ID` matching Block 1 `@id` & `UNIT_SCRIPTURE_SEALED` baton (`1`).  | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Allows `tests/unit/main.rs` to verify Rung-5 mirror closure statically at compile time.             | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Suite Identity Constant & Baton Pin ([MIN/REQ]) ]-------------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Suite ID & Seal Baton ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/** Canonical dot-separated identity matching Block 1 `@id` for `tests::unit::scripture`. */                         // | || [C.3] DOC_ID    ||
pub const UNIT_SCRIPTURE_MODULE_ID: &str =                                                                           // | || [C.3] ID_0      ||
    "omnicode.track7.validator.omnicheck.tests.unit.scripture";                                                      // | || [C.3] SEAL_ID   ||
/** Compile-time verification baton certifying Tier-2 `unit::scripture` mirror closure (`1`). */                     // | || [C.3] DOC_SLD   ||
pub const UNIT_SCRIPTURE_SEALED: u32 = 1;                                                                          // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Suite Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in `const fn` (`can_commit_unit_scripture` & `commit_unit_scripture_verdict`).  | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases Rung-5 baton `0x0020` ONLY when all 4 unit sections clear with zero padding drift.         | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_unit_scripture` checks 12B POD pins; `commit_unit_scripture_verdict` emits `0x0020`.    | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Tier-2 Baton Emitter ([STD]) ]---------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On Predicate & Atomic Tier-2 Suite Gate ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release Rung-5 baton `0x0020`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_unit_scripture(card: &UnitScriptureFlightCard) -> bool {                                     // | || [C.4] FN_CAN    ||
    UNIT_SCRIPTURE_SEALED == 1                                                                                       // | || [C.4] CAN_SLD   ||
        && !UNIT_SCRIPTURE_MODULE_ID.is_empty()                                                                      // | || [C.4] CAN_ID    ||
        && card.static_asserts == UNIT_SCRIPTURE_STATIC_ASSERTS                                                      // | || [C.4] CAN_SA    ||
        && card.unit_tests == UNIT_SCRIPTURE_TEST_COUNT                                                              // | || [C.4] CAN_UT    ||
        && card.sections == UNIT_SCRIPTURE_SECTIONS                                                                  // | || [C.4] CAN_SEC   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (UnitScriptureStatus::Await as i8)                                                       // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_unit_scripture`] before releasing Rung-5 baton `0x0020`.
 *
 * # Errors
 * Returns `Err("E-TEST-0803")` on halt or `Err("E-TEST-0802")` on rollback.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_unit_scripture_verdict(                                                                          // | || [C.4] FN_CMT0   ||
    card: &UnitScriptureFlightCard,                                                                                  // | || [C.4] FN_CMT1   ||
) -> Result<u32, &'static str> {                                                                                     // | || [C.4] FN_CMT    ||
    if !can_commit_unit_scripture(card) {                                                                            // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (UnitScriptureStatus::Halt as i8) {                               // | || [C.4] CMT_H     ||
            return Err("E-TEST-0803");                                                                               // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        return Err("E-TEST-0802");                                                                                   // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(UNIT_SCRIPTURE_BATON_BIT)                                                                                   // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to DAR triage.         | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.unit_test | archetype=rust_test_suite | role=unit_test_suite               | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=test_harness | flight_card=true | readiness_probe=true | module_id=true            | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms all 9 public scripture tools & the live ledger stay faithful everywhere.      : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Feeds 12B `UnitScriptureFlightCard` from Block 4 `A.5` (`1x`), projects          : || [C.5] INTERMED  ||
// ||   :   Double-Rail/Tryte5 & gates Rung-5 baton `0x0020` cleanly across Mode A and Mode B clean-room checkouts.     : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Lockstep Tier-2 `rust_closing.unit_test` (`0x0020`, `0x002F`, `0x003F`) : || [C.5] ENGINE    ||
// ||   :   closing public `src/scripture/` verification with ALGO-02 V2 3rd key witness ahead of Rung-6 auditors.      : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : All 9 public ProofSheets & live ledger clear; baton `0x0020` released.     : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Mode B public-only defer holds cleanly at Tryte5 245 without losing baton. : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Oracle or roundtrip drift isolates cleanly via `E-TEST-0801/0802`.         : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken caliper or self-audit halts mirror closed via `E-TEST-0803`.        : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key 1 John 3:4 (open:WEB) [C125.220[++-00]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "Everyone who sins also commits lawlessness. Sin is lawlessness."                                           : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
