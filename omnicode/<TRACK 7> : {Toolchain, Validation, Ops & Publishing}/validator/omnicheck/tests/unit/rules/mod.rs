// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 7 Tier-2 Rules Unit Suite         | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/tests/unit/rules/mod.rs                                                      | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.tests.unit.rules                                             | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Verification Floor - Tier-2 Isolated 1:1 Unit Mirror for `src/rules/`                    | || [M.2] LAYER     ||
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
// || | @system        OmniCode Track 7 Rules Engine (`omnicheck::rules`)                                               | || [M.4] SYSTEM    ||
// || | @role          Lockstep 1:1 External Unit Verification of `src/rules/` Leaves, Parity Hook & Hub Proof          | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Tier-2 Unit Mirror)                               | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(R) isolated TOML/.tablet/frame/parity/callback & earned-baton verification (`0x0010`)          | || [M.5] SCALE     ||
// || | @format        rust_vault_unit_test                                                                             | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 (Stage-1 gate) | IDEAL=4 (4-sec suite) | MAX=16B ProofSheet               | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests class:rust_metadata.unit_test schema_tier:standard                                  | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         tests_unit_of: src/rules/mod.rs | gated_by: common::screen_stage1_rules | mounted_by: unit/main  | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Zero external dev-dependencies, zero unsafe, and zero #[test] leakage outside Block 4.        | || [M.6] INVAR 2   ||
// || |                3. Gates Sec 1 on Stage-1 Clean Water Filter and tests `RuleFilePreAuditor` + 6 capsule proofs.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 1 Chronicles 22:13                                                                             : || [Z:-1] KJV (0)  ||
// ||   :   "Then shalt thou prosper, if thou takest heed to fulfil the statutes and judgments which the LORD charged   : || [Z:-1] KJV_TXT  ||
// ||   :    Moses with concerning Israel: be strong, and of good courage; dread not, nor be dismayed."                 : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Revelation 1:5                                                                                 : || [Z:-1] WEB (+1) ||
// ||   :   "and from Jesus Christ, the faithful witness, the firstborn of the dead, and the ruler of the kings of      : || [Z:-1] WEB_TXT  ||
// ||   :    the earth. To him who loves us, and washed us from our sins by his blood;"                                 : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C45.42[-00+-]] (1 Chronicles 22:13) | [C126.96[0-0+-]] (Revelation 1:5) dual-witness coords   : || [Z:-1] ANCHOR   ||
// ||   : @principle     Isolated unit trials verify every TOML, tablet, policy and parity rule cog                     : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:685cafa95eaa951d96a3a252:ab5aaa8562b6a17f1472642665a86c40f80444baa6206ca6      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Proves every rule file parser, Track policy override, and `.toml`/`.tablet` parity   : || [M.8] HUMAN     ||
// ||   :     check catches drift honestly before any formatter or language auditor trusts the loaded ruleset.          : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Mirrors `src/rules/` 1:1 under `tests/unit/main.rs`, gating Sec 1 on Stage-1   : || [M.8] INTERMED  ||
// ||   :     `screen_stage1_rules_baseline()` and exercising synthetic parsers, `RuleFilePreAuditor` & 6 Proof Sheets. : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Lockstep Tier-2 `rust_*.unit_test` certifying Rung-4 (`0x0010`,       : || [M.8] ENGINE    ||
// ||   :     cumulative `0x001F`) Surface-1 decoupling, `E-RULE-0001..0604` polarity, and `RulesHubProofSheet`.        : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.unit_test | modules=10 | tags=24 | seal=V2 | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, unit-test ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.         : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Tier-2 Rules Unit-Suite Harness   | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Suite Doc | O.2 Imports | O.3 Pins | O.4 Card & Proof | O.5 Model | O.6 Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Tier-2 Rules Unit Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.unit_test : External Tier-2 unit-test mirror exercising `omnicheck::rules` public API.  | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Suite Rustdoc       : Multi-line `/*! ... */` header with suite diagnostic codes.          | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Crate Public Imports: Curated named imports from `crate::common`, `rules::*` & `core`.     | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Vector & Rung Pins  : Rev 5, `0x0010` baton, `0x001F` rollup, section & test counts.       | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Status, Card & Proof: `UnitRulesStatus`, 12B `UnitRulesFlightCard` & 16B ProofSheet POD.   | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Suite Multi-Line Rustdoc Header | Z=0 THRESHOLD ]------------------------------------------------------+ || [O.1] SUITE_DOC ||
// || | DOC: WHAT - Documents the Tier-2 `tests/unit/rules/mod.rs` mirror and its DAR diagnostic codes via `/*! */`.    | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps external test suites self-describing for humans, IDEs, and CPI-SI DAR triage agents.          | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses Option A multi-line `/*! ... */` docstring window (`<= 100` cols, zero rail pollution).        | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Suite Documentation ([MIN/REQ]) ]------------------------------------------------ | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Tri-Audience Suite Header & Fault Codes ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Tier-2 external unit-test mirror for `omnicheck::rules` (`src/rules/`).
 *
 * # Diagnostic & DAR Suite Codes
 * - `[T-TEST-0700 | Tryte5 246/0xF6 Proceed    | +1:PROCEED]`: All 4 rules unit sections green.
 * - `[I-TEST-0700 | Tryte5 245/0xF5 Await      | 0:AWAIT   ]`: Optional test slot at calm rest.
 * - `[E-TEST-0701 | Tryte5 244/0xF4 Rollback   | -1:ROLLBACK]`: Oracle predicate or fixture drift.
 * - `[E-TEST-0702 | Tryte5 251/0xFB TrapParity | -1:ROLLBACK]`: Proof Sheet baton contract drift.
 * - `[E-TEST-0703 | Tryte5 243/0xF3 Halt       | NULL:HALT ]`: Suite self-audit or caliper halt.
 *
 * # Clean Water Filter Stage-2 Gate
 * Gates Sec 1 on `crate::common::screen_stage1_rules_baseline()` before deep parser/parity tests.
 */                                                                                                                  // | || [O.1] DOC_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-Dep Public Crate Import Firewall | Z=0 FIREWALL ]-------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits `std::path::Path`, `crate::common`, `omnicheck::rules::*`, `core`, `common` & `error`.       | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Tier-2 rules isolation free of `auditors` imports, proving Surface 1 decoupling externally.   | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports confined to `O.2.1` with zero leakage into Blocks 3, 4, or 5.                | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Workbench & `omnicheck::rules` Public Bindings ([MIN/REQ]) ]--------------------------------------- | || [O.2.1] TARGET  ||
// || | - - [ Group O.2.1.a: Stage-1 Filter Gate, 6 Rules Capsules & Diagnostic Imports ] - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PATH  ||
use crate::common::{                                                                                                 // | || [O.2] USE_W0    ||
    FILTER_TIER_UNIT, TempDirGuard, assert_proof_released, assert_proof_withheld,                                    // | || [O.2] USE_W1    ||
    assert_report_clean_proceed, assert_report_has_code, assert_tryte5_polarity,                                     // | || [O.2] USE_W2    ||
    can_advance_filter_stage, screen_stage1_rules_baseline, write_minimal_rule_pair,                                 // | || [O.2] USE_W3    ||
};                                                                                                                   // | || [O.2] USE_WE    ||
use omnicheck::common::COMMON_SEALED;                                                                                // | || [O.2] USE_CM    ||
use omnicheck::core::{CORE_SEALED, CheckReport, HygieneRulers, Severity};                                            // | || [O.2] USE_CR    ||
use omnicheck::error::{ERROR_SEALED, Tryte5Trunk};                                                                   // | || [O.2] USE_ER    ||
use omnicheck::rules::builtin::{                                                                                     // | || [O.2] USE_B0    ||
    DIAG_RULE_BUILTIN_EMPTY_LIST, DIAG_RULE_BUILTIN_RULER_DRIFT, DIAG_RULE_BUILTIN_SELF_AUDIT,                       // | || [O.2] USE_B1    ||
    DIAG_RULE_BUILTIN_TAXONOMY_DRIFT,                                                                                // | || [O.2] USE_B2    ||
};                                                                                                                   // | || [O.2] USE_BE    ||
use omnicheck::rules::parity::{                                                                                      // | || [O.2] USE_P0    ||
    DIAG_RULE_PARITY_IO_MISSING, DIAG_RULE_PARITY_MISMATCH, DIAG_RULE_PARITY_PARSE_FAIL,                             // | || [O.2] USE_P1    ||
    DIAG_RULE_PARITY_SELF_AUDIT,                                                                                     // | || [O.2] USE_P2    ||
};                                                                                                                   // | || [O.2] USE_PE    ||
use omnicheck::rules::schema::{                                                                                      // | || [O.2] USE_S0    ||
    DIAG_RULE_SCHEMA_BAD_RULER, DIAG_RULE_SCHEMA_EMPTY_VERDICT, DIAG_RULE_SCHEMA_SELF_AUDIT,                         // | || [O.2] USE_S1    ||
    DIAG_RULE_SCHEMA_TAG_DRIFT,                                                                                      // | || [O.2] USE_S2    ||
};                                                                                                                   // | || [O.2] USE_SE    ||
use omnicheck::rules::tablet_loader::{                                                                               // | || [O.2] USE_TB0   ||
    DIAG_RULE_TABLET_BAD_PILLAR, DIAG_RULE_TABLET_BAD_SCALAR, DIAG_RULE_TABLET_INVALID_UTF8,                         // | || [O.2] USE_TB1   ||
    DIAG_RULE_TABLET_SELF_AUDIT,                                                                                     // | || [O.2] USE_TB2   ||
};                                                                                                                   // | || [O.2] USE_TBE   ||
use omnicheck::rules::toml_loader::{                                                                                 // | || [O.2] USE_TL0   ||
    DIAG_RULE_TOML_BAD_SCALAR, DIAG_RULE_TOML_INVALID_UTF8, DIAG_RULE_TOML_MALFORMED_ARRAY,                          // | || [O.2] USE_TL1   ||
    DIAG_RULE_TOML_UNKNOWN_KEY,                                                                                      // | || [O.2] USE_TL2   ||
};                                                                                                                   // | || [O.2] USE_TLE   ||
use omnicheck::rules::track_policy::{                                                                                // | || [O.2] USE_TP0   ||
    DIAG_RULE_TRACK_INVALID_NUM, DIAG_RULE_TRACK_INVALID_UTF8, DIAG_RULE_TRACK_MALFORMED_LAYER,                      // | || [O.2] USE_TP1   ||
    DIAG_RULE_TRACK_POLICY_HALT, is_valid_track_number,                                                              // | || [O.2] USE_TP2   ||
};                                                                                                                   // | || [O.2] USE_TPE   ||
use omnicheck::rules::{                                                                                              // | || [O.2] USE_R0    ||
    DIAG_RULES_HUB_EMPTY, DIAG_RULES_HUB_HALT, DIAG_RULES_HUB_PARTIAL, DIAG_RULES_HUB_REGISTRY,                      // | || [O.2] USE_R1    ||
    RULES_CRATE_BATON_RUNG4, RULES_CUMULATIVE_BATON, RULES_FULL_MASK, RULES_MODULE_ID,                               // | || [O.2] USE_R2    ||
    RULES_SEALED, RuleSet, RuleSource, builtin_proof_sheet, eval_tablet_loader_status,                               // | || [O.2] USE_R3    ||
    eval_track_policy_status, is_rules_ready, load_ruleset_from_dir, load_ruleset_from_dir_with,                     // | || [O.2] USE_R4    ||
    parity_proof_sheet, parse_language_policies_toml, parse_structural_rulers_tablet,                                // | || [O.2] USE_R5    ||
    parse_structural_rulers_toml, parse_track_policy_frame, parse_track_policy_toml,                                 // | || [O.2] USE_R6    ||
    rules_proof_sheet, rules_self_audit, schema_proof_sheet, tablet_loader_proof_sheet,                              // | || [O.2] USE_R7    ||
    toml_loader_proof_sheet, track_policy_proof_sheet,                                                               // | || [O.2] USE_R8    ||
};                                                                                                                 // ==| || [O.2] USE_RE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Suite Revision, Baton & Quota Pins | Z=0 PINS ]----------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, Tier-2 rules baton `0x0010`, rollup `0x001F`, 4 sections, 4 tests & 6 static asserts.  | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps external Tier-2 mirror constants synchronized 1:1 with `src/rules/mod.rs` (`0x0010`/`0x001F`).| || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Checked statically in Block 4 `A.1` before any runtime test executes.                               | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Baton & 4-Section Test Quotas ([MIN/REQ]) ]---------------------------------------------- | || [O.3.1] VECTORS ||
// || | - - [ Group O.3.1.a: Tier-2 Rules Unit Mirror Constants ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/** Tier-2 `unit::rules` suite ABI revision pin (`Rev 5`). */                                                        // | || [O.3] DOC_REV   ||
pub const UNIT_RULES_REV: u32 = 5;                                                                                 // ==| || [PIN] REV=5     ||
/** Rung-4 baton bit certified by this Tier-2 unit suite (`0x0010`). */                                              // | || [O.3] DOC_BTN   ||
pub const UNIT_RULES_BATON_BIT: u32 = 0x0010;                                                                      // ==| || [PIN] BTN=0010  ||
/** Cumulative foundation baton through Rung 4 (`0x001F`). */                                                        // | || [O.3] DOC_CUM   ||
pub const UNIT_RULES_CUMULATIVE_BATON: u32 = 0x001F;                                                               // ==| || [PIN] CUM=001F  ||
/** Count of canonical ontological sections (`4`). */                                                                // | || [O.3] DOC_SEC   ||
pub const UNIT_RULES_SECTIONS: u8 = 4;                                                                             // ==| || [PIN] SECS=4    ||
/** Count of live `#[test]` functions hosted in Block 4 `A.4` (`4`). */                                              // | || [O.3] DOC_TST   ||
pub const UNIT_RULES_TEST_COUNT: u32 = 4;                                                                          // ==| || [PIN] TESTS=4   ||
/** Count of compile-time static calipers pinned in Block 4 `A.1` (`6`). */                                          // | || [O.3] DOC_SA    ||
pub const UNIT_RULES_STATIC_ASSERTS: u32 = 6;                                                                      // ==| || [PIN] ASSRT=6   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Quad-State Status, 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]-----------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `UnitRulesStatus`, 12B `UnitRulesFlightCard` & 16B `UnitRulesProofSheet` PODs.              | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Provides uniform stack-only C-ABI telemetry for Tier-2 rules isolation readiness.                   | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(i8)]` enum + `#[repr(C)]` zero-padding PODs pinned statically in Block 4 `A.1`.             | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Unit Rules Status Enum & Proof PODs ([STD]) ]------------------------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: UnitRulesStatus, 12B Flight Card & 16B Proof Sheet ] - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/** Quad-state T4 outcome for the Tier-2 `unit::rules` verification suite (`+1/0/-1/-2`). */                         // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum UnitRulesStatus {                                                                                           // | || [O.4] ST_DEF    ||
    /** All 4 rules unit sections and Stage-1 gate cleared (`+1:PROCEED`). */                                        // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Suite resting calmly at standby (`0:AWAIT`). */                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** Rules oracle predicate or Proof Sheet contract drifted (`-1:ROLLBACK`). */                                   // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Caliper or self-audit tripwire fired (`NULL:HALT`). */                                                       // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/** Fixed 12-byte `#[repr(C)]` zero-padding Tier-2 Rules Unit Flight Card POD. */                                    // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct UnitRulesFlightCard {                                                                                     // | || [O.4] FC_DEF    ||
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
/** Fixed 16-byte `#[repr(C)]` zero-padding Tier-2 Rules Unit Proof Sheet POD. */                                    // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct UnitRulesProofSheet {                                                                                     // | || [O.4] PS_DEF    ||
    /** Earned Tier-2 baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`). */                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold). */                               // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else suite DAR subcode (`702` or `703`). */                                                 // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 static calipers & Stage-1 gate verdict (`+1` or `-2`). */                                          // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 self-audit verdict (`+1` or `-2`). */                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 live rules hub Proof Sheet verdict (`+1`, `0`, `-1`, or `-2`). */                                  // | || [O.4] PS_F6     ||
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
// ||   : For Everyday Builders: Confirms TOML/.tablet rule loaders, Track policies & parity checks behave truthfully.  : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Locks Stage-1 filter gate, 6 rules capsule exports & `DIAG_RULE_*` codes inside  : || [O.5] INTERMED  ||
// ||   :   Block 2 without importing `auditors`, proving Surface 1 callback decoupling externally.                     : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Tier-2 `rust_opening.unit_test` pinning Rung-4 (`0x0010`,      : || [O.5] ENGINE    ||
// ||   :   cumulative `0x001F`) PODs ahead of Block 3 synthetic fixtures & Block 4 4-section `#[test]` verification.   : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.unit_test | zero_deps=true | zero_unsafe=true | repr_c=true                : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Synthetic Rules, Hooks & Oracles          | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Nominal Rules | [B.2] Faults & Hook | [B.3] Oracles | [B.4] WHY & Contract    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] rust_body.unit_test : Synthetic TOML/.tablet/.frame fixtures, custom pre-audit hook & rules oracles.  | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Nominal Rules    : Synthetic rulers TOML/`.tablet`, policy TOML & shaped `.frame` payloads.  | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Faults & Hook    : Bad bool/num/pillar/Python payloads & custom `RuleFilePreAuditor` hook.   | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Stage-2 Oracles  : `verify_stage1_rules_filter_gate` & `eval_unit_rules_oracle`.             | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY : Strict zero-`#[test]` Body boundary + `@body_contract`.                   | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Synthetic Nominal TOML, `.tablet` & `.frame` Fixtures | Z=0 FIXTURES ]------------------------+ || [B.1] FIXTURES  ||
// || | DOC: WHAT - Supplies controlled in-memory TOML, `>= 75`-col `.tablet` & shaped `.frame` policy payloads.        | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Exercises every rule parser independently of workspace disk state (`78`/`96`/`88` custom values).   | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Pure `&'static [u8]` constants cleanly contained in `B.1.1`.                                        | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Controlled In-Memory Rule Payloads ([MIN/REQ]) ]--------------------------------------------------- | || [B.1.1] NOM_FNS ||
// || | - - [ Group B.1.1.a: Rulers TOML, Rulers Tablet, Policy TOML & Shaped Frame ] - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/** Synthetic `structural_rulers.toml` overriding `banner_cols = 78` and `max_line_cols = 96`. */                    // | || [B.1] DOC_RT    ||
pub const SYNTHETIC_RULERS_TOML: &[u8] = concat!(                                                                    // | || [B.1] RT_0      ||
    "[rulers]\nbanner_cols = 78\nmax_line_cols = 96\ntablet_vault_cols = 100\n",                                     // | || [B.1] RT_1      ||
    "tablet_pillar_col = 77\ntablet_room_left_col = 3\ntablet_room_right_col = 75\n",                                // | || [B.1] RT_2      ||
    "ascii_only = true\nrequire_5block = true\n",                                                                    // | || [B.1] RT_3      ||
    "[envelopes]\nrequired_blocks = [\n  \"BLOCK 1:\",\n  \"BLOCK 2:\",\n",                                          // | || [B.1] RT_4      ||
    "  \"BLOCK 3:\",\n  \"BLOCK 4:\",\n  \"BLOCK 5:\",\n]\n",                                                        // | || [B.1] RT_5      ||
)                                                                                                                    // | || [B.1] RT_6      ||
.as_bytes();                                                                                                         // | || [B.1] RT_E      ||
/** Synthetic `>= 75`-col `structural_rulers.tablet` setting `banner_cols = 78`, `max = 96`. */                      // | || [B.1] DOC_RB    ||
pub const SYNTHETIC_RULERS_TABLET: &[u8] = concat!(                                                                  // | || [B.1] RB_0      ||
    "BLOCK 1:\nBLOCK 2:\n",                                                                                          // | || [B.1] RB_1      ||
    "| | banner_cols           : 78                                             |\n",                                // | || [B.1] RB_2      ||
    "| | max_line_cols         : 96                                             |\n",                                // | || [B.1] RB_3      ||
    "BLOCK 3:\nBLOCK 4:\nBLOCK 5:\n",                                                                                // | || [B.1] RB_4      ||
)                                                                                                                    // | || [B.1] RB_5      ||
.as_bytes();                                                                                                         // | || [B.1] RB_E      ||
/** Synthetic `track.toml` overriding `max_line_cols = 88` and explicit `header_dirs`. */                            // | || [B.1] DOC_TT    ||
pub const SYNTHETIC_TRACK_TOML: &[u8] = concat!(                                                                     // | || [B.1] TT_0      ||
    "[track]\nid = \"t7\"\npython_allowed = false\n",                                                                // | || [B.1] TT_1      ||
    "[toolchains]\nc_standards = [\"c23\"]\nheader_dirs = [\"include\"]\n",                                          // | || [B.1] TT_2      ||
    "[audit.invariants]\nmax_line_cols = 88\n",                                                                      // | || [B.1] TT_3      ||
)                                                                                                                    // | || [B.1] TT_4      ||
.as_bytes();                                                                                                         // | || [B.1] TT_E      ||
/** Synthetic `track.frame` declaring `t7`, `python_allowed := false` and one layer. */                              // | || [B.1] DOC_TF    ||
pub const SYNTHETIC_TRACK_FRAME: &[u8] = concat!(                                                                    // | || [B.1] TF_0      ||
    "+==[ track ]==+\n| id := \"t7\"\n| python_allowed := false\n",                                                  // | || [B.1] TF_1      ||
    "+==[ layers ]==+\n| [0] data <-- [] ( path: \"data\" )\n",                                                      // | || [B.1] TF_2      ||
)                                                                                                                    // | || [B.1] TF_3      ||
.as_bytes();                                                                                                         // | || [B.1] TF_E      ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Adversarial Rule Vectors & Custom `RuleFilePreAuditor` Hook | Z=0 FAULTS ]------------------+ || [B.2] FAULTS    ||
// || | DOC: WHAT - Supplies bad bool/num/pillar/Python inputs plus a custom `RuleFilePreAuditor` injection callback.   | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves Surface 1 decoupling by injecting a custom pre-audit hook without importing `auditors`.      | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Static fault payloads + `unit_rejecting_preaudit` function matching `RuleFilePreAuditor` ABI.       | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Fault Vectors & Injected Pre-Audit Callback ([MIN/REQ]) ]------------------------------------------ | || [B.2.1] FAULT_FN||
// || | - - [ Group B.2.1.a: Bad Scalars, 143-Col Bad Pillar, Python Halt & Custom Callback ] - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/** Invalid boolean payload for `parse_structural_rulers_toml` (`E-RULE-0303`). */                                   // | || [B.2] DOC_BB    ||
pub const SYNTHETIC_BAD_BOOL_TOML: &[u8] = b"[rulers]\nascii_only = \"maybe\"\n";                                    // | || [B.2] BB_DEF    ||
/** Invalid integer payload for `parse_structural_rulers_toml` (`E-RULE-0303`). */                                   // | || [B.2] DOC_BN    ||
pub const SYNTHETIC_BAD_NUM_TOML: &[u8] = b"[rulers]\nbanner_cols = \"not_a_number\"\n";                             // | || [B.2] BN_DEF    ||
/** Forbidden Python policy payload tripping `eval_track_policy_status` (`E-RULE-0504`). */                          // | || [B.2] DOC_PY    ||
pub const SYNTHETIC_PYTHON_TRACK_TOML: &[u8] = b"[track]\nid = \"t_py\"\npython_allowed = true\n";                   // | || [B.2] PY_DEF    ||
/**
 * Builds a `143`-column `.tablet` row missing its col-123 double-pipe pillar (`E-RULE-0402`).
 */                                                                                                                  // | || [B.2] DOC_BP    ||
#[must_use]                                                                                                          // | || [B.2] MU_BP     ||
pub fn sample_unit_bad_pillar_tablet() -> Vec<u8> {                                                                  // | || [B.2] FN_BP     ||
    format!("|| | {:<138}\n", "banner_cols : 80").into_bytes()                                                       // | || [B.2] BP_RET    ||
}                                                                                                                    // | || [B.2] FN_BPE    ||
/**
 * Custom [`omnicheck::rules::RuleFilePreAuditor`] hook proving callback injection cleanly.
 */                                                                                                                  // | || [B.2] DOC_HK    ||
pub fn unit_rejecting_preaudit(                                                                                      // | || [B.2] FN_HK0    ||
    path: &Path,                                                                                                     // | || [B.2] FN_HK1    ||
    _bytes: &[u8],                                                                                                   // | || [B.2] FN_HK2    ||
    _is_tablet: bool,                                                                                                // | || [B.2] FN_HK3    ||
    _bootstrap: &RuleSet,                                                                                            // | || [B.2] FN_HK4    ||
    report: &mut CheckReport,                                                                                        // | || [B.2] FN_HK5    ||
) {                                                                                                                  // | || [B.2] FN_HK6    ||
    report.items_checked += 1;                                                                                       // | || [B.2] HK_INC    ||
    if path.file_name().and_then(|n| n.to_str()) == Some("structural_rulers.toml") {                                 // | || [B.2] HK_IF     ||
        report.push_error(path, Some(1), "injected unit pre-audit hook rejected rule file");                         // | || [B.2] HK_ERR    ||
    }                                                                                                                // | || [B.2] HK_IFE    ||
}                                                                                                                    // | || [B.2] FN_HKE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Stage-1 Filter Gate & Rules Tier-2 Oracle | Z=0 ORACLE ]--------------------------------------+ || [B.3] ORACLE    ||
// || | DOC: WHAT - Checks Stage-1 Clean Water Filter gate & evaluates `rules_proof_sheet` readiness into T4 status.    | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces `functional --> unit` progression cleanly before deeper rules isolation claims pass.       | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `screen_stage1_rules_baseline()` and `rules_proof_sheet(RULES_FULL_MASK)` once.               | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Stage-1 Filter Check & Tier-2 Oracle Evaluator ([MIN/REQ]) ]--------------------------------------- | || [B.3.1] ORACLE_F||
// || | - - [ Group B.3.1.a: Clean Water Filter Advancement & Suite Status Selector ] - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Returns `true` when Stage-1 functional baseline for `rules` clears advancement to Tier-2 unit.
 */                                                                                                                  // | || [B.3] DOC_SG    ||
#[must_use]                                                                                                          // | || [B.3] MU_SG     ||
pub fn verify_stage1_rules_filter_gate() -> bool {                                                                   // | || [B.3] FN_SG     ||
    let s1 = screen_stage1_rules_baseline();                                                                         // | || [B.3] SG_S1     ||
    can_advance_filter_stage(&s1, FILTER_TIER_UNIT)                                                                // ==| || [B.3] SG_RET    ||
}                                                                                                                    // | || [B.3] FN_SGE    ||
/**
 * Evaluates Stage-1 filter clearance plus `rules_proof_sheet` into [`UnitRulesStatus`].
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub fn eval_unit_rules_oracle() -> UnitRulesStatus {                                                                 // | || [B.3] FN_EV     ||
    if RULES_SEALED != 1 || CORE_SEALED != 1 || COMMON_SEALED != 1 || ERROR_SEALED != 1 {                            // | || [B.3] EV_H      ||
        return UnitRulesStatus::Halt;                                                                                // | || [B.3] EV_HR     ||
    }                                                                                                                // | || [B.3] EV_HE     ||
    let ps = rules_proof_sheet(RULES_FULL_MASK);                                                                     // | || [B.3] EV_PS     ||
    if verify_stage1_rules_filter_gate() && ps.earned_baton != 0 && ps.validity == 1 {                               // | || [B.3] EV_P      ||
        UnitRulesStatus::Proceed                                                                                   // ==| || [B.3] EV_PR     ||
    } else {                                                                                                         // | || [B.3] EV_R      ||
        UnitRulesStatus::Rollback                                                                                    // | || [B.3] EV_RR     ||
    }                                                                                                                // | || [B.3] EV_E      ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Sets up synthetic rule files and test hooks so rule parsers work reliably off-disk.    : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Keeps synthetic TOML/`.tablet`/`.frame` inputs, custom `RuleFilePreAuditor` &    : || [B.4] INTERMED  ||
// ||   :   Stage-1 filter checks strictly in Block 3 so Block 4 owns every `#[test]` cleanly (`no_leak=true`).         : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Tier-2 `rust_body.unit_test` proving Surface 1 callback        : || [B.4] ENGINE    ||
// ||   :   decoupling with zero `auditors` imports ahead of Block 4 4-section verification & `0x0010` baton commit.    : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.unit_test | archetype=verification_probe | subsystems=3 | zero_deps=true       : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri                                                : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTRACT++||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Tier-2 Rules Unit Bench | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Tier-2 Rules Unit 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]-----------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.unit_test : External Tier-2 unit bench, Signal Triad, 4 `#[test]`s & 16B Proof Sheet.      | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 compile-time calipers pinning Rev 5, `0x0010`, `0x001F`, seals & PODs.     | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `unit_rules_self_audit` verifying `RULES_MODULE_ID` & `rules_self_audit()`.  | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `unit_rules_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP` pointers.   | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Tests  : 4 live `#[test]` functions mirroring `src/rules/` with Stage-1 filter gate.  | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `unit_rules_proof_sheet` (16B POD, 1x eval, baton `0x0010`).      | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`archetype=rust_unit_suite`).          | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT | -1:ROLLBACK (`E-TEST-0701/0702`) | NULL:HALT (`E-TEST-0703`).              | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (6 Compile-Time Calipers) | Z=0 CALIBERS ]----------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 6 compile-time assertions for Rev 5, `0x0010`/`0x001F`, Rung 1..4 seals & 12B/16B POD sizes.  | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Fails compilation immediately if `omnicheck::rules` baton or Tier-2 mirror POD layout ever drifts.  | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluated by `rustc` at zero runtime cost before any Tier-2 unit `#[test]` executes.                | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Seal, Baton & POD Layout Calipers ([MIN/REQ]) ]--------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Compile-Time Tier-2 Rules Unit Invariants ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(                                                                                               // | || [A.1] REV_0     ||
    UNIT_RULES_REV == 5 && UNIT_RULES_SECTIONS == 4 && UNIT_RULES_TEST_COUNT == 4                                    // | || [A.1] REV_1     ||
        && UNIT_RULES_STATIC_ASSERTS == 6                                                                            // | || [A.1] REV_2     ||
);                                                                                                                 // ==| || [A.1] REV_PIN   ||
const _: () = assert!(                                                                                               // | || [A.1] BTN_0     ||
    UNIT_RULES_BATON_BIT == RULES_CRATE_BATON_RUNG4                                                                  // | || [A.1] BTN_1     ||
        && UNIT_RULES_CUMULATIVE_BATON == RULES_CUMULATIVE_BATON                                                     // | || [A.1] BTN_2     ||
);                                                                                                                 // ==| || [A.1] BTN_PIN   ||
const _: () = assert!(                                                                                               // | || [A.1] SL_0      ||
    ERROR_SEALED == 1 && COMMON_SEALED == 1 && CORE_SEALED == 1 && RULES_SEALED == 1                                 // | || [A.1] SL_1      ||
);                                                                                                                 // ==| || [A.1] SEAL_PIN  ||
const _: () = assert!(std::mem::size_of::<UnitRulesFlightCard>() == 12);                                           // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(std::mem::size_of::<UnitRulesProofSheet>() == 16);                                           // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (UnitRulesStatus::Proceed as i8) == 1 && (UnitRulesStatus::Await as i8) == 0                                     // | || [A.1] T4_POS    ||
        && (UnitRulesStatus::Rollback as i8) == -1 && (UnitRulesStatus::Halt as i8) == -2                            // | || [A.1] T4_NEG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Suite Self-Audit) | Z=0 RUNTIME PROBE ]-------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `unit_rules_self_audit` verifying `RULES_MODULE_ID`, `UNIT_RULES_MODULE_ID` & `rules_audit`.   | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees Tier-2 rules mirror fails closed if module identity or upstream self-audit regresses.    | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure non-destructive check consumed 1x by `unit_rules_proof_sheet` and Block 4 `#[test]`s.          | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Tier-2 Rules Suite Self-Audit Probe ([MIN/REQ]) ]-------------------------------------------------- | || [A.2.1] PROBE   ||
// || | - - [ Group A.2.1.a: Module Identity & Rules Self-Audit Verification ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Runs non-destructive self-audit verifying `RULES_MODULE_ID`, `UNIT_RULES_MODULE_ID` & `rules`.
 *
 * # Errors
 * Returns `Err(...)` if identity constants drift or `rules_self_audit()` rejects.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn unit_rules_self_audit() -> Result<(), &'static str> {                                                         // | || [A.2] SELF      ||
    if RULES_MODULE_ID.is_empty() || UNIT_RULES_MODULE_ID.is_empty() {                                               // | || [A.2] SA_ID     ||
        return Err("[E-TEST-0703] rules unit ID empty");                                                             // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_IDE    ||
    rules_self_audit()                                                                                             // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `unit_rules_triad_gate` (`Catch`/`Throw`/`Tripwire`) and maps 4-Signal Quad + `DAR_MAP`.       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) when self-audit trips before releasing Tier-2 rules baton `0x0010`.           | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `unit_rules_self_audit()` then delegates to `eval_unit_rules_oracle()` cleanly.               | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Suite Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------ | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the Tier-2 `unit::rules` Signal Triad gate returning [`UnitRulesStatus`].
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] TG_MU     ||
pub fn unit_rules_triad_gate() -> UnitRulesStatus {                                                                  // | || [A.3] TRIAD_FN  ||
    if unit_rules_self_audit().is_err() {                                                                            // | || [A.3] GATE_WIRE ||
        return UnitRulesStatus::Halt;                                                                                // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    eval_unit_rules_oracle()                                                                                       // ==| || [A.3] EVAL_RET  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Tier-2 Rules Unit Signal Semantics                  | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_0x0010@R20 | A.2=rules_audit@R10 | A.3=triad_gate@R15 | A.4=four_sec_tests@R5                | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Live Four-Section Rules Unit Tests | Z=0 UNIT_TESTS ]-----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Executes 4 canonical Tier-2 `#[test]` cases gated on Stage-1 Clean Water Filter baseline.           | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Certifies TOML/`.tablet`/`.frame` loaders, callback hooks, `E-RULE-*` & all 6 Proof Sheets 1:1.     | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Executed via `cargo test --test unit_tests rules::` with zero `#[test]` leakage outside Block 4.    | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Tier-2 Rules Unit Test Cases ([STD]) ]------------------------------------------------ | || [A.4.1] UNIT_FNS||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[test]                                                                                                              // | || [A.4] T1_ATTR   ||
fn test_unit_rules_sec1_always_pass_stage1_gate_parsers_and_merge() {                                                // | || [A.4] SEC1_PASS ||
    let s1 = screen_stage1_rules_baseline();                                                                         // | || [A.4] T1_S1     ||
    assert!(can_advance_filter_stage(&s1, FILTER_TIER_UNIT));                                                        // | || [A.4] T1_ADV    ||
    let mut r_toml = RuleSet::builtin_rev5();                                                                        // | || [A.4] T1_RT     ||
    parse_structural_rulers_toml(SYNTHETIC_RULERS_TOML, &mut r_toml).expect("rulers toml");                          // | || [A.4] T1_PRT    ||
    assert_eq!(r_toml.banner_cols, 78);                                                                              // | || [A.4] T1_BN     ||
    assert_eq!(r_toml.max_line_cols, 96);                                                                            // | || [A.4] T1_ML     ||
    let mut r_tab = RuleSet::builtin_rev5();                                                                         // | || [A.4] T1_RB     ||
    parse_structural_rulers_tablet(SYNTHETIC_RULERS_TABLET, &mut r_tab).expect("rulers tablet");                     // | || [A.4] T1_PRB    ||
    assert_eq!(r_tab.banner_cols, 78);                                                                               // | || [A.4] T1_TBN    ||
    assert_eq!(r_tab.max_line_cols, 96);                                                                             // | || [A.4] T1_TML    ||
    let pol_toml = concat!(                                                                                          // | || [A.4] T1_LP0A   ||
        "[omni_policy]\nforbid_shebang = false\n",                                                                   // | || [A.4] T1_LP0B   ||
        "[rust_policy]\ndoc_prefixes = [\"#![\", \"//! \"]\n",                                                       // | || [A.4] T1_LP0C   ||
    )                                                                                                                // | || [A.4] T1_LP0D   ||
    .as_bytes();                                                                                                     // | || [A.4] T1_LP0    ||
    parse_language_policies_toml(pol_toml, &mut r_toml).expect("language policies");                                 // | || [A.4] T1_LP1    ||
    assert!(!r_toml.forbid_shebang && r_toml.rust_doc_prefixes == vec!["#![", "//! "]);                              // | || [A.4] T1_LP2    ||
    let tp = parse_track_policy_toml(SYNTHETIC_TRACK_TOML, &r_toml).expect("track toml");                            // | || [A.4] T1_TP     ||
    let eff = tp.effective_ruleset(&r_toml);                                                                         // | || [A.4] T1_EFF    ||
    assert_eq!(eff.max_line_cols, 88);                                                                               // | || [A.4] T1_EML    ||
    assert!(tp.has_explicit_header_dirs && tp.header_dirs == vec!["include"]);                                       // | || [A.4] T1_EHD    ||
    assert_eq!(eff.c_standards, vec!["c23"]);                                                                        // | || [A.4] T1_ECS    ||
    let fp = parse_track_policy_frame(SYNTHETIC_TRACK_FRAME, &r_toml).expect("track frame");                         // | || [A.4] T1_FP     ||
    assert_eq!(fp.track_id, "t7");                                                                                   // | || [A.4] T1_FID    ||
    assert_eq!(fp.layers.len(), 1);                                                                                  // | || [A.4] T1_FLY    ||
    assert!(is_valid_track_number(7) && !is_valid_track_number(8));                                                  // | || [A.4] T1_TRK    ||
}                                                                                                                    // | || [A.4] T1_END    ||
#[test]                                                                                                              // | || [A.4] T2_ATTR   ||
fn test_unit_rules_sec2_never_fail_faults_parity_and_callback_hook() {                                               // | || [A.4] SEC2_FAIL ||
    let mut rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T2_R0     ||
    assert!(parse_structural_rulers_toml(SYNTHETIC_BAD_BOOL_TOML, &mut rules).is_err());                             // | || [A.4] T2_BB     ||
    assert!(parse_structural_rulers_toml(SYNTHETIC_BAD_NUM_TOML, &mut rules).is_err());                              // | || [A.4] T2_BN     ||
    let bad_p = sample_unit_bad_pillar_tablet();                                                                     // | || [A.4] T2_BP     ||
    assert_eq!(eval_tablet_loader_status(&bad_p).2, Some(DIAG_RULE_TABLET_BAD_PILLAR));                              // | || [A.4] T2_BPC    ||
    let py_pol = parse_track_policy_toml(SYNTHETIC_PYTHON_TRACK_TOML, &rules).expect("py toml");                     // | || [A.4] T2_PY     ||
    assert_eq!(eval_track_policy_status(&py_pol).1, Some(DIAG_RULE_TRACK_POLICY_HALT));                              // | || [A.4] T2_PYC    ||
    let tmp_ok = TempDirGuard::new("unit_rules_parity_ok");                                                          // | || [A.4] T2_TO     ||
    write_minimal_rule_pair(&tmp_ok, false);                                                                         // | || [A.4] T2_WO     ||
    let mut ok_rep = CheckReport::default();                                                                         // | || [A.4] T2_OR     ||
    let (_, ok_src) = load_ruleset_from_dir(tmp_ok.path(), &mut ok_rep);                                             // | || [A.4] T2_LO     ||
    assert_report_clean_proceed(&ok_rep, "unit parity clean");                                                       // | || [A.4] T2_OC     ||
    assert!(matches!(ok_src, RuleSource::DiskParity(_)));                                                            // | || [A.4] T2_OS     ||
    let tmp_df = TempDirGuard::new("unit_rules_parity_drift");                                                       // | || [A.4] T2_TD     ||
    write_minimal_rule_pair(&tmp_df, true);                                                                          // | || [A.4] T2_WD     ||
    let mut df_rep = CheckReport::default();                                                                         // | || [A.4] T2_DR     ||
    let _ = load_ruleset_from_dir(tmp_df.path(), &mut df_rep);                                                       // | || [A.4] T2_LD     ||
    assert_report_has_code(&df_rep, DIAG_RULE_PARITY_MISMATCH, "E-RULE-0603 drift");                                 // | || [A.4] T2_DC     ||
    let mut hk_rep = CheckReport::default();                                                                         // | || [A.4] T2_HR     ||
    let _ = load_ruleset_from_dir_with(tmp_ok.path(), unit_rejecting_preaudit, &mut hk_rep);                         // | || [A.4] T2_LH     ||
    assert!(hk_rep.issues.iter().any(|i| i.severity == Severity::Error));                                            // | || [A.4] T2_HE     ||
    let ps_t = tablet_loader_proof_sheet(Some(&bad_p));                                                              // | || [A.4] T2_PT     ||
    let ps_p = track_policy_proof_sheet(Some(&py_pol));                                                              // | || [A.4] T2_PP     ||
    let ps_d = parity_proof_sheet(0, false, true);                                                                   // | || [A.4] T2_PD     ||
    assert_proof_withheld(ps_t.earned_baton, ps_t.validity, "tablet bad pillar");                                    // | || [A.4] T2_WT     ||
    assert_proof_withheld(ps_p.earned_baton, ps_p.validity, "python halt policy");                                   // | || [A.4] T2_WP     ||
    assert_proof_withheld(ps_d.earned_baton, ps_d.validity, "parity mismatch");                                      // | || [A.4] T2_WD2    ||
}                                                                                                                    // | || [A.4] T2_END    ||
#[test]                                                                                                              // | || [A.4] T3_ATTR   ||
fn test_unit_rules_sec3_invariants_hygiene_trait_and_tryte5() {                                                      // | || [A.4] SEC3_INV  ||
    let r = RuleSet::builtin_rev5();                                                                                 // | || [A.4] T3_R      ||
    let hr: &dyn HygieneRulers = &r;                                                                                 // | || [A.4] T3_HR     ||
    assert_eq!(hr.banner_cols(), 80);                                                                                // | || [A.4] T3_HB     ||
    assert_eq!(hr.max_line_cols(), 100);                                                                             // | || [A.4] T3_HM     ||
    assert_tryte5_polarity(DIAG_RULES_HUB_HALT, Tryte5Trunk::Halt, -2, "E-RULE-0001");                               // | || [A.4] T3_H1     ||
    assert_tryte5_polarity(DIAG_RULES_HUB_EMPTY, Tryte5Trunk::Rollback, -1, "E-RULE-0002");                          // | || [A.4] T3_H2     ||
    assert_tryte5_polarity(DIAG_RULES_HUB_PARTIAL, Tryte5Trunk::Await, 0, "W-RULE-0003");                            // | || [A.4] T3_H3     ||
    assert_tryte5_polarity(DIAG_RULES_HUB_REGISTRY, Tryte5Trunk::TrapParityCrc, -1, "0004");                         // | || [A.4] T3_H4     ||
    assert_tryte5_polarity(DIAG_RULE_SCHEMA_BAD_RULER, Tryte5Trunk::TrapBounds, -1, "0101");                         // | || [A.4] T3_S1     ||
    assert_tryte5_polarity(DIAG_RULE_SCHEMA_EMPTY_VERDICT, Tryte5Trunk::NullSentinel, -2, "0102");                   // | || [A.4] T3_S2     ||
    assert_tryte5_polarity(DIAG_RULE_SCHEMA_TAG_DRIFT, Tryte5Trunk::TrapParityCrc, -1, "0103");                      // | || [A.4] T3_S3     ||
    assert_tryte5_polarity(DIAG_RULE_SCHEMA_SELF_AUDIT, Tryte5Trunk::Halt, -2, "0104");                              // | || [A.4] T3_S4     ||
    assert_tryte5_polarity(DIAG_RULE_BUILTIN_RULER_DRIFT, Tryte5Trunk::TrapBounds, -1, "0201");                      // | || [A.4] T3_B1     ||
    let d_tax = DIAG_RULE_BUILTIN_TAXONOMY_DRIFT;                                                                    // | || [A.4] T3_B2A    ||
    assert_tryte5_polarity(d_tax, Tryte5Trunk::TrapParityCrc, -1, "0202");                                           // | || [A.4] T3_B2     ||
    assert_tryte5_polarity(DIAG_RULE_BUILTIN_EMPTY_LIST, Tryte5Trunk::NullSentinel, -2, "0203");                     // | || [A.4] T3_B3     ||
    assert_tryte5_polarity(DIAG_RULE_BUILTIN_SELF_AUDIT, Tryte5Trunk::Halt, -2, "0204");                             // | || [A.4] T3_B4     ||
    assert_tryte5_polarity(DIAG_RULE_TOML_INVALID_UTF8, Tryte5Trunk::TrapParityCrc, -1, "0301");                     // | || [A.4] T3_TL1    ||
    assert_tryte5_polarity(DIAG_RULE_TOML_MALFORMED_ARRAY, Tryte5Trunk::TrapBounds, -1, "0302");                     // | || [A.4] T3_TL2    ||
    assert_tryte5_polarity(DIAG_RULE_TOML_BAD_SCALAR, Tryte5Trunk::Rollback, -1, "0303");                            // | || [A.4] T3_TL3    ||
    assert_tryte5_polarity(DIAG_RULE_TOML_UNKNOWN_KEY, Tryte5Trunk::Halt, -2, "0304");                               // | || [A.4] T3_TL4    ||
    assert_tryte5_polarity(DIAG_RULE_TABLET_INVALID_UTF8, Tryte5Trunk::TrapParityCrc, -1, "0401");                   // | || [A.4] T3_TB1    ||
    assert_tryte5_polarity(DIAG_RULE_TABLET_BAD_PILLAR, Tryte5Trunk::TrapBounds, -1, "0402");                        // | || [A.4] T3_TB2    ||
    assert_tryte5_polarity(DIAG_RULE_TABLET_BAD_SCALAR, Tryte5Trunk::Rollback, -1, "0403");                          // | || [A.4] T3_TB3    ||
    assert_tryte5_polarity(DIAG_RULE_TABLET_SELF_AUDIT, Tryte5Trunk::Halt, -2, "0404");                              // | || [A.4] T3_TB4    ||
    assert_tryte5_polarity(DIAG_RULE_TRACK_INVALID_NUM, Tryte5Trunk::TrapBounds, -1, "0501");                        // | || [A.4] T3_TP1    ||
    assert_tryte5_polarity(DIAG_RULE_TRACK_INVALID_UTF8, Tryte5Trunk::TrapParityCrc, -1, "0502");                    // | || [A.4] T3_TP2    ||
    assert_tryte5_polarity(DIAG_RULE_TRACK_MALFORMED_LAYER, Tryte5Trunk::Rollback, -1, "0503");                      // | || [A.4] T3_TP3    ||
    assert_tryte5_polarity(DIAG_RULE_TRACK_POLICY_HALT, Tryte5Trunk::Halt, -2, "0504");                              // | || [A.4] T3_TP4    ||
    assert_tryte5_polarity(DIAG_RULE_PARITY_IO_MISSING, Tryte5Trunk::TrapBus, -1, "0601");                           // | || [A.4] T3_P1     ||
    assert_tryte5_polarity(DIAG_RULE_PARITY_PARSE_FAIL, Tryte5Trunk::Rollback, -1, "0602");                          // | || [A.4] T3_P2     ||
    assert_tryte5_polarity(DIAG_RULE_PARITY_MISMATCH, Tryte5Trunk::TrapParityCrc, -1, "0603");                       // | || [A.4] T3_P3     ||
    assert_tryte5_polarity(DIAG_RULE_PARITY_SELF_AUDIT, Tryte5Trunk::Halt, -2, "0604");                              // | || [A.4] T3_P4     ||
    assert_eq!(RULES_MODULE_ID, "omnicode.track7.validator.omnicheck.rules");                                        // | || [A.4] T3_RID    ||
    assert_eq!(UNIT_RULES_MODULE_ID, "omnicode.track7.validator.omnicheck.tests.unit.rules");                        // | || [A.4] T3_UID    ||
}                                                                                                                    // | || [A.4] T3_END    ||
#[test]                                                                                                              // | || [A.4] T4_ATTR   ||
fn test_unit_rules_sec4_emergence_six_capsules_and_commit() {                                                        // | || [A.4] SEC4_EMER ||
    let ps_s = schema_proof_sheet(None);                                                                             // | || [A.4] T4_S      ||
    let ps_b = builtin_proof_sheet(None);                                                                            // | || [A.4] T4_B      ||
    let ps_t = toml_loader_proof_sheet(None);                                                                        // | || [A.4] T4_T      ||
    let ps_tb = tablet_loader_proof_sheet(None);                                                                     // | || [A.4] T4_TB     ||
    let ps_tp = track_policy_proof_sheet(None);                                                                      // | || [A.4] T4_TP     ||
    let ps_p = parity_proof_sheet(7, false, false);                                                                  // | || [A.4] T4_P      ||
    let ps_h = rules_proof_sheet(RULES_FULL_MASK);                                                                   // | || [A.4] T4_H      ||
    assert_proof_released(ps_s.earned_baton, ps_s.validity, ps_s.t4_verdict, "schema proof");                        // | || [A.4] T4_RS     ||
    assert_proof_released(ps_b.earned_baton, ps_b.validity, ps_b.t4_verdict, "builtin proof");                       // | || [A.4] T4_RB     ||
    assert_proof_released(ps_t.earned_baton, ps_t.validity, ps_t.t4_verdict, "toml_loader proof");                   // | || [A.4] T4_RT     ||
    assert_proof_released(ps_tb.earned_baton, ps_tb.validity, ps_tb.t4_verdict, "tablet proof");                     // | || [A.4] T4_RTB    ||
    assert_proof_released(ps_tp.earned_baton, ps_tp.validity, ps_tp.t4_verdict, "policy proof");                     // | || [A.4] T4_RTP    ||
    assert_proof_released(ps_p.earned_baton, ps_p.validity, ps_p.t4_verdict, "parity proof");                        // | || [A.4] T4_RP     ||
    assert_proof_released(ps_h.earned_baton, ps_h.validity, ps_h.t4_verdict, "rules hub proof");                     // | || [A.4] T4_RH     ||
    assert_eq!(RULES_CRATE_BATON_RUNG4, 0x0010);                                                                     // | || [A.4] T4_R4     ||
    assert_eq!(RULES_CUMULATIVE_BATON, 0x001F);                                                                      // | || [A.4] T4_CM     ||
    assert!(unit_rules_self_audit().is_ok() && is_rules_ready());                                                    // | || [A.4] T4_RDY    ||
    let ps = unit_rules_proof_sheet();                                                                               // | || [A.4] T4_PS     ||
    let card = unit_rules_flight_card();                                                                             // | || [A.4] T4_FC     ||
    assert_proof_released(ps.earned_baton, ps.validity, ps.t4_verdict, "unit_rules_proof_sheet");                    // | || [A.4] T4_PR     ||
    assert_eq!(ps.criteria_mask, 0x000F);                                                                            // | || [A.4] T4_MSK    ||
    assert_eq!(unit_rules_triad_gate(), UnitRulesStatus::Proceed);                                                   // | || [A.4] T4_TG     ||
    assert_eq!(project_unit_rules_double_rail(&card), "CLEAR:PROCEED");                                              // | || [A.4] T4_DR     ||
    assert_eq!(project_unit_rules_tryte5(&card), Tryte5Trunk::Proceed.as_u8());                                      // | || [A.4] T4_T5     ||
    assert_eq!(commit_unit_rules_verdict(&card), Ok(UNIT_RULES_BATON_BIT));                                          // | || [A.4] T4_CMT    ||
    assert!(is_unit_rules_ready() && unit_rules_status() == "READY");                                                // | || [A.4] T4_OK     ||
}                                                                                                                    // | || [A.4] T4_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Tier-2 Rules Unit Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `UnitRulesProofSheet` evaluating Sec 1..Sec 4 once (`1x`) + `0x0010` relay.         | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Hands Block 5 one verified Tier-2 POD without re-running parser probes per caller query.            | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `C.1` (`unit_rules_flight_card`) & `C.4` (`commit_unit_rules_verdict`).      | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Rules Unit Proof Sheet Synthesizer ([STD]) ]----------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `unit_rules_proof_sheet` & Baton Interlock ] - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates Tier-2 `unit::rules` criteria once (`1x`) into a 16-byte [`UnitRulesProofSheet`].
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn unit_rules_proof_sheet() -> UnitRulesProofSheet {                                                             // | || [A.5] FN_PS     ||
    let sec1: i8 = if UNIT_RULES_REV == 5                                                                            // | || [A.5] PS_S1A    ||
        && ERROR_SEALED == 1                                                                                         // | || [A.5] PS_S1B    ||
        && COMMON_SEALED == 1                                                                                        // | || [A.5] PS_S1C    ||
        && CORE_SEALED == 1                                                                                          // | || [A.5] PS_S1D    ||
        && RULES_SEALED == 1                                                                                         // | || [A.5] PS_S1E    ||
        && verify_stage1_rules_filter_gate()                                                                         // | || [A.5] PS_S1F    ||
    {                                                                                                                // | || [A.5] PS_S1G    ||
        1                                                                                                            // | || [A.5] PS_S1H    ||
    } else {                                                                                                         // | || [A.5] PS_S1I    ||
        -2                                                                                                           // | || [A.5] PS_S1J    ||
    };                                                                                                               // | || [A.5] PS_S1     ||
    let sec2: i8 = if unit_rules_self_audit().is_ok() { 1 } else { -2 };                                             // | || [A.5] PS_S2     ||
    let hub_ps = rules_proof_sheet(RULES_FULL_MASK);                                                                 // | || [A.5] PS_HUB    ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 && hub_ps.earned_baton != 0 {                                             // | || [A.5] PS_S3A    ||
        UnitRulesStatus::Proceed as i8                                                                               // | || [A.5] PS_S3B    ||
    } else if sec1 <= 0 || sec2 <= 0 {                                                                               // | || [A.5] PS_S3C    ||
        UnitRulesStatus::Halt as i8                                                                                  // | || [A.5] PS_S3D    ||
    } else {                                                                                                         // | || [A.5] PS_S3E    ||
        UnitRulesStatus::Rollback as i8                                                                              // | || [A.5] PS_S3F    ||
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
        703                                                                                                          // | || [A.5] PS_E3     ||
    } else {                                                                                                         // | || [A.5] PS_E4     ||
        702                                                                                                          // | || [A.5] PS_E5     ||
    };                                                                                                               // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (UNIT_RULES_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                 // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    UnitRulesProofSheet {                                                                                            // | || [A.5] PS_LIT    ||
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
// ||   : For Everyday Builders: Runs all four check groups automatically so rule-loader bugs never slip through.       : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Houses 6 static calipers, `unit_rules_self_audit`, Signal Triad, DAR_MAP, 4      : || [A.6] INTERMED  ||
// ||   :   `#[test]` functions & executable `unit_rules_proof_sheet` inside Block 4 with zero test leakage outside.    : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep external Rust 2024 Tier-2 mirror (`rust_unit_suite`) proving   : || [A.6] ENGINE    ||
// ||   :   1:1 Rung-4 `src/rules/` parity, Stage-1 filter gate, callback decoupling & `0x0010` baton release.          : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Suite Readiness : `unit_rules_flight_card`, `is_unit_rules_ready` (`main` OMITTED). | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors  : Live Double-Rail & Tryte5 projectors + 4 safe-stop positions.     | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Suite Seal      : `UNIT_RULES_MODULE_ID`, `UNIT_RULES_SEALED` & Block 4 A.5 ref.    | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate     : `can_commit_unit_rules`, `commit_unit_rules_verdict` & contract.  | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd  : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Suite Flight Card & Readiness Port (`main()` [OMITTED]) | Z=0 EXEC ]---------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Publishes `unit_rules_flight_card`, `is_unit_rules_ready` & `unit_rules_status` from A.5 (`1x`).    | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Test binaries delegate `fn main()` to `cargo test` (`[OMITTED]`) while consuming A.5 Proof Sheets.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Single-pass `unit_rules_proof_sheet()` call populates the 12B Flight Card without duplicate runs.   | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Suite Flight Card & Harness Readiness Handshake ([MIN/REQ]) ]-------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Suite Rollup & Status Port ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * Populates a 12-byte [`UnitRulesFlightCard`] from Block 4 `A.5` [`unit_rules_proof_sheet`].
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn unit_rules_flight_card() -> UnitRulesFlightCard {                                                             // | || [C.1] FN_FC     ||
    let ps = unit_rules_proof_sheet();                                                                               // | || [C.1] FC_PS     ||
    UnitRulesFlightCard {                                                                                            // | || [C.1] FC_LIT    ||
        static_asserts: UNIT_RULES_STATIC_ASSERTS,                                                                   // | || [C.1] FC_SA     ||
        unit_tests: UNIT_RULES_TEST_COUNT,                                                                           // | || [C.1] FC_UT     ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        sections: UNIT_RULES_SECTIONS,                                                                               // | || [C.1] FC_SEC    ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when this Tier-2 suite earns a baton via [`unit_rules_proof_sheet`].
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_unit_rules_ready() -> bool {                                                                               // | || [C.1] FN_RDY    ||
    unit_rules_proof_sheet().earned_baton != 0                                                                       // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for lightweight Tier-2 harness diagnostics.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn unit_rules_status() -> &'static str {                                                                         // | || [C.1] FN_STS    ||
    if is_unit_rules_ready() { "READY" } else { "UNAVAILABLE" }                                                      // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || | NOTE (Test Harness): Custom `fn main()` is intentionally [OMITTED]; `cargo test` drives Block 4 `#[test]`s.     | || [C.1] OMIT_NOTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Live Double-Rail DAR Projectors | Z=0 PROJECT ]--------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `UnitRulesFlightCard` onto 4 safe-stop T4 exits, Double-Rail posture & Tryte5 octets.      | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - A red test triggers DAR `HALT:ROLLBACK` with exact Tryte5 coordinates instead of eroding checks.    | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors walk `Closing <-- Audit <-- Subject` onto `CLEAR/THROW/TRIP` & `243..=255`.        | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live Projectors ([MIN/REQ]) ]----------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Reverse-Walk Rails & Projection Functions ] - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( All 4 rules unit sections green under `cargo test`; 12B Card & 16B Proof clear )    | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Optional/quarantined test vector paused calmly at Tryte5 245 pending review )       | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Failing assertion or Proof Sheet drift -> Closing <-- Audit DAR triage )            | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken static caliper or self-audit locks suite closed at Tryte5 243 )              | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`UnitRulesFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` posture label.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_unit_rules_double_rail(card: &UnitRulesFlightCard) -> &'static str {                            // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (UnitRulesStatus::Halt as i8) {                                       // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (UnitRulesStatus::Rollback as i8) {                                                   // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (UnitRulesStatus::Await as i8) {                                                      // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`UnitRulesFlightCard`] onto its Track 0 aligned Tryte5 sentinel octet (`243..=246`).
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_unit_rules_tryte5(card: &UnitRulesFlightCard) -> u8 {                                           // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= (UnitRulesStatus::Halt as i8) {                                       // | || [C.2] PT5_H     ||
        Tryte5Trunk::Halt.as_u8()                                                                                    // | || [C.2] PT5_HR    ||
    } else if card.micro_si == (UnitRulesStatus::Rollback as i8) {                                                   // | || [C.2] PT5_R     ||
        Tryte5Trunk::Rollback.as_u8()                                                                                // | || [C.2] PT5_RR    ||
    } else if card.micro_si == (UnitRulesStatus::Await as i8) {                                                      // | || [C.2] PT5_A     ||
        Tryte5Trunk::Await.as_u8()                                                                                   // | || [C.2] PT5_AR    ||
    } else {                                                                                                         // | || [C.2] PT5_P     ||
        Tryte5Trunk::Proceed.as_u8()                                                                               // ==| || [C.2] PT5_PR    ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Suite Identity Seal & Earned Verification Baton | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `UNIT_RULES_MODULE_ID` matching Block 1 `@id` and `UNIT_RULES_SEALED` earned baton.       | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Pairs this Tier-2 external unit suite cleanly 1:1 with sealed Rung-4 `src/rules/mod.rs`.            | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Suite Identity Constant & Earned Baton ([MIN/REQ]) ]----------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Suite ID & Verification Baton ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated module identity constant for `tests/unit/rules/mod.rs`.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const UNIT_RULES_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.tests.unit.rules";                       // | || [C.3] SEAL_ID   ||
/**
 * Earned compile-time verification baton certifying lockstep Tier-2 closure (`1`).
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const UNIT_RULES_SEALED: u32 = 1;                                                                              // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Suite Verdict Commit Gate & @closing_contract | Z=0 COMMIT ]---------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces the Commit Law in live `const fn` releasing Tier-2 baton `0x0010` + `@closing_contract`.   | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses to sign off external unit closure unless all 4 sections and 6 calipers stand verified.      | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_unit_rules` checks 12B POD pins; `commit_unit_rules_verdict` returns `Ok(0x0010)`.      | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Suite Commit Law Predicate & Baton Release Gate ([STD]) ]------------------------------------------ | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On Suite Commit Predicate & `0x0010` Verdict Emitter ] - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release Tier-2 baton `0x0010`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_unit_rules(card: &UnitRulesFlightCard) -> bool {                                             // | || [C.4] FN_CAN    ||
    ERROR_SEALED == 1                                                                                                // | || [C.4] CAN_R1    ||
        && COMMON_SEALED == 1                                                                                        // | || [C.4] CAN_R2    ||
        && CORE_SEALED == 1                                                                                          // | || [C.4] CAN_R3    ||
        && RULES_SEALED == 1                                                                                         // | || [C.4] CAN_R4    ||
        && UNIT_RULES_SEALED == 1                                                                                    // | || [C.4] CAN_SLD   ||
        && !UNIT_RULES_MODULE_ID.is_empty()                                                                          // | || [C.4] CAN_ID    ||
        && card.static_asserts == UNIT_RULES_STATIC_ASSERTS                                                          // | || [C.4] CAN_SA    ||
        && card.unit_tests == UNIT_RULES_TEST_COUNT                                                                  // | || [C.4] CAN_UT    ||
        && card.sections == UNIT_RULES_SECTIONS                                                                      // | || [C.4] CAN_SEC   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si == (UnitRulesStatus::Proceed as i8)                                                         // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_unit_rules`] and releases Tier-2 baton (`0x0010`).
 *
 * # Errors
 * Returns `Err("E-TEST-0703")` on halt or `Err("E-TEST-0702")` on rollback/incomplete suite state.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_unit_rules_verdict(card: &UnitRulesFlightCard) -> Result<u32, &'static str> {                    // | || [C.4] FN_CMT    ||
    if !can_commit_unit_rules(card) {                                                                                // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (UnitRulesStatus::Halt as i8) {                                   // | || [C.4] CMT_H     ||
            return Err("E-TEST-0703");                                                                               // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_H2    ||
        return Err("E-TEST-0702");                                                                                   // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(UNIT_RULES_BATON_BIT)                                                                                       // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Releases Tier-2 baton `0x0010` ONLY when all 4 sections & 6 calipers pass (`+1:PROCEED`).           | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.unit_test | archetype=rust_closing_port | role=unit_test_suite             | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=test_harness | flight_card=true | readiness_probe=true | module_id=true            | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms every rule parser & parity check in `omnicheck::rules` works from outside.    : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Mirrors `src/rules/` 1:1 with Block 3 synthetic fixtures & custom callback,      : || [C.5] INTERMED  ||
// ||   :   Block 4 Stage-1 gated 4-section `#[test]`s + 1x Proof Sheet, and Block 5 Flight Card / commit gate.         : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Tier-2 external suite proving all 6 Rung-4 leaf Proof Sheets,  : || [C.5] ENGINE    ||
// ||   :   `0x0010` hub baton, cumulative `0x001F` foundation rollup, and callback decoupling with zero leakage.       : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Stage-1 gate + all 4 rules unit sections pass; `0x0010` commits cleanly.   : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Optional test slot pauses calmly at Tryte5 245 without error.              : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Oracle or Proof Sheet mismatch (`0701`/`0702`) triggers DAR triage.        : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken caliper or self-audit (`E-TEST-0703`) locks suite closed.           : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Numbers 1:1 (open:WEB) [C14.203[+000+]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "Yahweh spoke to Moses in the wilderness of Sinai, in the Tent of Meeting, on the first day of the second   : || [C.5] 3RD_TXT   ||
// ||   :    month, in the second year after they had come out of the land of Egypt, saying,"                           : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
