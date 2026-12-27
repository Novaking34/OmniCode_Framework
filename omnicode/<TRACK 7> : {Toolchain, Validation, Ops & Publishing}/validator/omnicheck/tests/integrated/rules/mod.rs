// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Tier-3 Rules Integrated Suite (`0x0010`)| [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, Tier-3 rules pipeline chassis & seams.    | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Integrated-Test Identity ] - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omnicheck/tests/integrated/rules/mod.rs                                                | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.tests.integrated.rules                                       | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Verification Floor - Tier-3 Integrated Rules <-> CLI Pipeline Suite (`0x0010`)           | || [M.2] LAYER     ||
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
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Pipeline Seams ([MIN/REQ]) ]-------------------------------- | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Track 7 Verification Floor (`integrated_tests` Stage-3 Rules Pipeline)                  | || [M.4] SYSTEM    ||
// || | @role          Verify 14-File Rule Clones, `--rules` CLI Override, Skew Traps & TrackPolicy Into `0x0010`       | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Tier-3 Integrated Suite)                          | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(R + N) over 7-pair (`14`-file) scratch rulesets, pre-audit hooks, CLI dispatch & TrackPolicy   | || [M.5] SCALE     ||
// || | @format        rust_vault_unit_test                                                                             | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=2 (pair) | IDEAL=14 (7 rule twins) | MAX=16B CleanWaterFilterReceipt        | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests class:rust_metadata.unit_test schema_tier:standard                                  | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         tests_int_of: validator/rules/* -> rules -> cli | mounted_by: tests/integrated/main.rs           | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Gates Sec 1 on Stage-2 Clean Water Filter receipt and preserves all `--rules`/skew proofs.    | || [M.6] INVAR 2   ||
// || |                3. Uses isolated `TempDirGuard` rule clones with zero live repo mutation & zero `#[test]` leaks. | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Psalms 25:10                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "All the paths of the LORD are mercy and truth unto such as keep his covenant and his testimonies."         : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web 2 Corinthians 13:8                                                                             : || [Z:-1] WEB (+1) ||
// ||   :   "For we can do nothing against the truth, but for the truth."                                               : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C58.167[+--0+]] (Psalms 25:10) | [C119.134[00+++]] (2 Corinthians 13:8) dual-witness coords   : || [Z:-1] ANCHOR   ||
// ||   : @principle     Paired .toml and .tablet rule contracts drive live CLI checks and reject drift on contact      : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:37aafa4b06f30344e4df6698:205f5d282dea77d460809ad6b478248dea4c554b280c19c8      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Proves changing a rule file on disk genuinely changes what `omnicheck` enforces,     : || [M.8] HUMAN     ||
// ||   :     while mismatched `.toml`/`.tablet` twins are caught immediately before causing silent drift.              : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Clones all 14 live rule files into `TempDirGuard`, mutates `max_line_cols`,    : || [M.8] INTERMED  ||
// ||   :     tests `--rules`, parity skew (`E-RULE-0603`), `RuleFilePreAuditor` & `TrackPolicy` into Stage-3 `0x0010`. : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Tier-3 Clean Water Filter suite replacing legacy `rules/rules.rs`     : || [M.8] ENGINE    ||
// ||   :     with full Option A `+1:STANDARD` proofs and `FILTER_TIER_SYSTEM` Clean Water Filter handoff readiness.    : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.unit_test | modules=10 | tags=24 | seal=V2 | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, integrated-suite ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.  : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Tier-3 Rules Integrated Harness   | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Suite Doc | O.2 Imports | O.3 Pins | O.4 Card & Proof | O.5 Model | O.6 Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Tier-3 Rules Pipeline Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.unit_test : Tier-3 rules pipeline cloning live `validator/rules/` into `TempDirGuard`.  | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Suite Rustdoc       : Multi-line `/*! ... */` header with `[T/I/E-TEST-0930..0933]`.       | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Crate Public Imports: Curated imports from `common`, `rules`, `cli`, `core`, and `error`.  | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Vector & Rung Pins  : Rev 5, `0x0010` baton, 7 stems, 4 sections, 4 tests & 6 asserts.     | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Status, Card & Proof: `IntRulesStatus`, 12B `IntRulesFlightCard` & 16B ProofSheet POD.     | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Suite Multi-Line Rustdoc Header | Z=0 THRESHOLD ]------------------------------------------------------+ || [O.1] SUITE_DOC ||
// || | DOC: WHAT - Documents the Tier-3 `tests/integrated/rules/mod.rs` suite and its DAR codes via `/*! ... */`.      | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps custom `--rules` override and parity-skew pipelines self-describing for DAR triage agents.    | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses Option A multi-line `/*! ... */` docstring window (`<= 100` cols, zero rail pollution).        | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Suite Documentation ([MIN/REQ]) ]------------------------------------------------ | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Tri-Audience Suite Header & Fault Codes ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Tier-3 integrated pipeline suite for data-driven `omnicheck::rules` <-> `omnicheck::cli`.
 *
 * # Diagnostic & DAR Suite Codes
 * - `[T-TEST-0930 | Tryte5 246/0xF6 Proceed    | +1:PROCEED]`: All 4 rules pipeline proofs ok.
 * - `[I-TEST-0930 | Tryte5 245/0xF5 Await      | 0:AWAIT   ]`: Optional probe resting cleanly.
 * - `[E-TEST-0931 | Tryte5 244/0xF4 Rollback   | -1:ROLLBACK]`: Custom rules or skew trap fail.
 * - `[E-TEST-0932 | Tryte5 251/0xFB TrapParity | -1:ROLLBACK]`: Proof Sheet or filter drift.
 * - `[E-TEST-0933 | Tryte5 243/0xF3 Halt       | NULL:HALT ]`: Suite self-audit or caliper halt.
 *
 * # Clean Water Filter Stage-3 Gate
 * Gates Sec 1 on `screen_stage2_rules_baseline()` and emits a Stage-3 receipt (`0x0010`) feeding
 * Tier-4 system tests (`FILTER_TIER_SYSTEM`).
 */                                                                                                                  // | || [O.1] DOC_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-Dep Public Crate Import Firewall | Z=0 FIREWALL ]-------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits `std::fs`, `ExitCode`, `crate::common`, `rules`, `cli`, `core`, `common`, and `error`.       | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Clones live 14-file rules into `TempDirGuard` and exercises `--rules`, skew traps & TrackPolicy.    | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports confined strictly to `O.2.1` with zero leakage into Blocks 3, 4, or 5.       | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Workbench & Rules-to-CLI Public Bindings ([MIN/REQ]) ]--------------------------------------------- | || [O.2.1] TARGET  ||
// || | - - [ Group O.2.1.a: Stage-2 Gate, Guard, Rules Loaders & Standalone CLI Imports ] - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use std::fs;                                                                                                         // | || [O.2] USE_FS    ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PATH  ||
use std::process::ExitCode;                                                                                          // | || [O.2] USE_EXIT  ||
use crate::common::{                                                                                                 // | || [O.2] USE_W0    ||
    CleanWaterFilterReceipt, FILTER_TIER_INTEGRATED, FILTER_TIER_SYSTEM, TempDirGuard,                               // | || [O.2] USE_W1    ||
    assert_proof_released, assert_report_has_code, can_advance_filter_stage, make_filter_receipt,                    // | || [O.2] USE_W2    ||
    rules_dir, screen_stage2_rules_baseline, track7_dir,                                                             // | || [O.2] USE_W3    ||
};                                                                                                                   // | || [O.2] USE_WE    ||
use omnicheck::cli::run_standalone_cli;                                                                              // | || [O.2] USE_CLI   ||
use omnicheck::common::COMMON_SEALED;                                                                                // | || [O.2] USE_CM    ||
use omnicheck::core::{CORE_SEALED, CheckReport, Severity};                                                           // | || [O.2] USE_CR    ||
use omnicheck::error::{ERROR_SEALED, Tryte5Trunk};                                                                   // | || [O.2] USE_ER    ||
use omnicheck::rules::parity::DIAG_RULE_PARITY_MISMATCH;                                                             // | || [O.2] USE_PM    ||
use omnicheck::rules::{                                                                                              // | || [O.2] USE_R0    ||
    RULES_CRATE_BATON_RUNG4, RULES_FULL_MASK, RULES_SEALED, RuleSet, load_ruleset_from_dir,                          // | || [O.2] USE_R1    ||
    load_ruleset_from_dir_with, parse_track_policy_toml, rules_proof_sheet, rules_self_audit,                        // | || [O.2] USE_R2    ||
};                                                                                                                 // ==| || [O.2] USE_RE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Suite Revision, Baton & Rule Stem Pins | Z=0 PINS ]------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, Stage-3 rules baton `0x0010`, 7 canonical rule stems, 4 sections & 6 static asserts.   | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees every live rule pair is cloned cleanly into scratch sandboxes before mutation checks.    | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified statically in Block 4 `A.1` before any runtime integration test executes.                  | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Baton, Rule Stems & 4-Section Quotas ([MIN/REQ]) ]--------------------------------------- | || [O.3.1] VECTORS ||
// || | - - [ Group O.3.1.a: Tier-3 Rules Integrated Suite Constants ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/** Tier-3 `integrated::rules` suite ABI revision pin (`Rev 5`). */                                                  // | || [O.3] DOC_REV   ||
pub const INT_RULES_REV: u32 = 5;                                                                                  // ==| || [PIN] REV=5     ||
/** Rung-4 baton bit certified by this Tier-3 integrated suite (`0x0010`). */                                        // | || [O.3] DOC_BTN   ||
pub const INT_RULES_BATON_BIT: u32 = RULES_CRATE_BATON_RUNG4;                                                      // ==| || [PIN] BTN=0010  ||
/** Coded diagnostic links verified by this Stage-3 rules pipeline (`6`). */                                         // | || [O.3] DOC_LNK   ||
pub const INT_RULES_DIAG_LINKS: u16 = 6;                                                                           // ==| || [PIN] LINKS=6   ||
/** Count of canonical ontological sections (`4`). */                                                                // | || [O.3] DOC_SEC   ||
pub const INT_RULES_SECTIONS: u8 = 4;                                                                              // ==| || [PIN] SECS=4    ||
/** Count of live `#[test]` functions hosted in Block 4 `A.4` (`4`). */                                              // | || [O.3] DOC_TST   ||
pub const INT_RULES_TEST_COUNT: u32 = 4;                                                                           // ==| || [PIN] TESTS=4   ||
/** Count of compile-time static calipers pinned in Block 4 `A.1` (`6`). */                                          // | || [O.3] DOC_SA    ||
pub const INT_RULES_STATIC_ASSERTS: u32 = 6;                                                                       // ==| || [PIN] ASSRT=6   ||
/** Seven canonical paired rule stems cloned from live `validator/rules/` (`14` files total). */                     // | || [O.3] DOC_STM   ||
pub const RULE_STEMS: [&str; 7] = [                                                                                  // | || [PIN] STM_0     ||
    "structural_rulers", "language_policies", "metadata_standard", "opening_standard",                               // | || [PIN] STM_1     ||
    "body_standard", "audit_standard", "closing_standard",                                                           // | || [PIN] STM_2     ||
];                                                                                                                 // ==| || [PIN] STEMS     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Quad-State Status, 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]-----------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `IntRulesStatus`, 12B `IntRulesFlightCard` & 16B `IntRulesProofSheet` PODs.                 | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Provides uniform stack-only C-ABI telemetry for Tier-3 rules pipeline readiness.                    | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(i8)]` enum + `#[repr(C)]` zero-padding PODs pinned statically in Block 4 `A.1`.             | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Integrated Rules Status Enum & Proof PODs ([STD]) ]------------------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: IntRulesStatus, 12B Flight Card & 16B Proof Sheet ] - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/** Quad-state T4 outcome for the Tier-3 `integrated::rules` verification suite (`+1/0/-1/-2`). */                   // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum IntRulesStatus {                                                                                            // | || [O.4] ST_DEF    ||
    /** All 4 rules pipeline proofs and Stage-2 gate cleared (`+1:PROCEED`). */                                      // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Suite resting calmly at standby (`0:AWAIT`). */                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** Custom rules override, skew trap, or filter receipt drifted (`-1:ROLLBACK`). */                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Caliper or self-audit tripwire fired (`NULL:HALT`). */                                                       // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/** Fixed 12-byte `#[repr(C)]` zero-padding Tier-3 Rules Integrated Flight Card POD. */                              // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct IntRulesFlightCard {                                                                                      // | || [O.4] FC_DEF    ||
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
/** Fixed 16-byte `#[repr(C)]` zero-padding Tier-3 Rules Integrated Proof Sheet POD. */                              // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct IntRulesProofSheet {                                                                                      // | || [O.4] PS_DEF    ||
    /** Earned Tier-3 baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`). */                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold). */                               // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else suite DAR subcode (`932` or `933`). */                                                 // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 static calipers & Stage-2 gate verdict (`+1` or `-2`). */                                          // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 self-audit verdict (`+1` or `-2`). */                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 live rules pipeline oracle verdict (`+1`, `0`, `-1`, or `-2`). */                                  // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /** Section 4 emergent Stage-3 filter receipt verdict (`+1`, `0`, `-1`, or `-2`). */                             // | || [O.4] PS_F7     ||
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
// ||   : For Everyday Builders: Prepares the scratch rule-copy toolbox before testing live rule changes and skews.     : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Connects Stage-2 filter gates, `RULE_STEMS` (7 pairs), `run_standalone_cli`,     : || [O.5] INTERMED  ||
// ||   :   and `load_ruleset_from_dir_with` inside Block 2 ahead of Block 3 rule cloning and mutation helpers.         : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Tier-3 `rust_opening.unit_test` pinning Rung-4 (`0x0010`)      : || [O.5] ENGINE    ||
// ||   :   PODs (`12B`/`16B`) and Stage-3 `CleanWaterFilterReceipt` advancement invariants toward Tier-4 `system`.     : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.unit_test | zero_deps=true | zero_unsafe=true | repr_c=true                : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Rule Cloning, Mutation & Filter Receipt   | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Rule Clone | [B.2] Mutate/Hooks | [B.3] Filter Receipt | [B.4] WHY/Gate       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] rust_body.unit_test : Live 14-file rule cloning, tablet column mutation, pre-audit hook & receipt.    | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Rule Cloning     : `copy_live_rules_to` & `update_tablet_max_cols` helpers.                  | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Pre-Audit Hook   : `rejecting_int_preaudit` verifying `RuleFilePreAuditor` fail-closed.      | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Stage-3 Oracles  : `verify_stage2_rules_filter_gate`, `int_rules_filter_receipt` & eval.     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY : Strict zero-`#[test]` Body boundary + `@body_contract`.                   | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Live 14-File Rule Cloning & Tablet Ruler Mutator | Z=0 PIPELINE ]-----------------------------+ || [B.1] PIPELINE  ||
// || | DOC: WHAT - Clones all 7 paired `.toml`/`.tablet` rule stems into `TempDirGuard` & updates tablet max cols.     | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Lets custom `--rules` overrides and skew traps run freely on disk without mutating live rules.      | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Copies 14 files from `rules_dir()` and preserves `.tablet` right-column spacing cleanly on mutate.  | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Live Rule Cloner & Tablet Ruler Patcher ([MIN/REQ]) ]---------------------------------------------- | || [B.1.1] PIPE_FN ||
// || | - - [ Group B.1.1.a: 14-File Scratch Rule Cloner & Column-Preserving Tablet Mutator ] - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Copies all 14 live `.toml`/`.tablet` rule files from `validator/rules/` into `guard`.
 */                                                                                                                  // | || [B.1] DOC_CP    ||
pub fn copy_live_rules_to(guard: &TempDirGuard) {                                                                    // | || [B.1] FN_CP     ||
    let src_dir = rules_dir();                                                                                       // | || [B.1] CP_SRC    ||
    for stem in RULE_STEMS {                                                                                         // | || [B.1] CP_L1     ||
        for ext in ["toml", "tablet"] {                                                                              // | || [B.1] CP_L2     ||
            let rel = format!("{stem}/{stem}.{ext}");                                                                // | || [B.1] CP_REL    ||
            let bytes = fs::read(src_dir.join(&rel)).expect("repo rule file must exist");                            // | || [B.1] CP_RD     ||
            let _ = guard.write(&rel, &bytes);                                                                       // | || [B.1] CP_WR     ||
        }                                                                                                            // | || [B.1] CP_L2E    ||
    }                                                                                                                // | || [B.1] CP_L1E    ||
}                                                                                                                    // | || [B.1] FN_CPE    ||
/**
 * Replaces `max_line_cols : 100` in a `.tablet` rule file preserving column alignment.
 */                                                                                                                  // | || [B.1] DOC_UT    ||
#[must_use]                                                                                                          // | || [B.1] MU_UT     ||
pub fn update_tablet_max_cols(tab: &str, new_val: &str) -> String {                                                  // | || [B.1] FN_UT     ||
    let mut out = String::with_capacity(tab.len());                                                                  // | || [B.1] UT_OUT    ||
    for line in tab.split_inclusive('\n') {                                                                          // | || [B.1] UT_LP     ||
        if line.contains("| | max_line_cols") && line.contains(": 100") {                                            // | || [B.1] UT_IF     ||
            let mut replacement = String::from(": ");                                                                // | || [B.1] UT_R0     ||
            replacement.push_str(new_val);                                                                           // | || [B.1] UT_R1     ||
            while replacement.len() < ": 100".len() { replacement.push(' '); }                                       // | || [B.1] UT_R2     ||
            out.push_str(&line.replacen(": 100", &replacement, 1));                                                  // | || [B.1] UT_RP     ||
        } else {                                                                                                     // | || [B.1] UT_EL     ||
            out.push_str(line);                                                                                      // | || [B.1] UT_PS     ||
        }                                                                                                            // | || [B.1] UT_IFE    ||
    }                                                                                                                // | || [B.1] UT_LPE    ||
    out                                                                                                              // | || [B.1] UT_RET    ||
}                                                                                                                    // | || [B.1] FN_UTE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Adversarial Pre-Audit Callback Hook | Z=0 FAULT_VECTORS ]-----------------------------------+ || [B.2] FAULTS    ||
// || | DOC: WHAT - Provides `rejecting_int_preaudit` testing `load_ruleset_from_dir_with` hook error propagation.      | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Surface 1 (`RuleFilePreAuditor`) injects auditor failures into rule loading cleanly.       | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Records one deterministic blocking error on the first `.toml` rule file passed to the callback.     | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Rejecting Pre-Audit Callback ([MIN/REQ]) ]--------------------------------------------------------- | || [B.2.1] FAULT_FN||
// || | - - [ Group B.2.1.a: `RuleFilePreAuditor` Rejection Probe ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * Adversarial `RuleFilePreAuditor` callback flagging `.toml` rule files to test hook propagation.
 */                                                                                                                  // | || [B.2] DOC_HK    ||
pub fn rejecting_int_preaudit(                                                                                       // | || [B.2] FN_HK0    ||
    path: &Path, _raw: &[u8], _is_tablet: bool, _rules: &RuleSet, rep: &mut CheckReport,                             // | || [B.2] FN_HK1    ||
) {                                                                                                                  // | || [B.2] FN_HK     ||
    if path.extension().and_then(|e| e.to_str()) == Some("toml") && rep.error_count() == 0 {                         // | || [B.2] HK_IF     ||
        rep.push_error(path, Some(1), "injected integrated pre-audit rejection");                                    // | || [B.2] HK_ERR    ||
    }                                                                                                                // | || [B.2] HK_END    ||
}                                                                                                                    // | || [B.2] FN_HKE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Stage-2 Gate, Stage-3 Receipt & Status Oracle | Z=0 ORACLE ]----------------------------------+ || [B.3] ORACLE    ||
// || | DOC: WHAT - Verifies Stage-2 filter gate, emits Stage-3 `CleanWaterFilterReceipt` (`0x0010`) & evals status.    | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Connects Stage-2 (`unit`) cleanly into Stage-3 (`integrated`) and Stage-4 (`system`) progression.   | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Gates `s1` on `screen_stage2_rules_baseline()` and returns `tier_rank = FILTER_TIER_INTEGRATED`.    | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Stage-2 Gate, Stage-3 Receipt Synthesizer & Oracle ([MIN/REQ]) ]----------------------------------- | || [B.3.1] ORACLE_F||
// || | - - [ Group B.3.1.a: Clean Water Filter Stage-3 Rules Receipt (`0x0010`) ] - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/** Returns `true` when Stage-2 rules screen cleanly clears advancement into Stage-3. */                             // | || [B.3] DOC_SG    ||
#[must_use]                                                                                                          // | || [B.3] MU_SG     ||
pub fn verify_stage2_rules_filter_gate() -> bool {                                                                   // | || [B.3] FN_SG     ||
    let prev = screen_stage2_rules_baseline();                                                                       // | || [B.3] SG_PR     ||
    can_advance_filter_stage(&prev, FILTER_TIER_INTEGRATED)                                                          // | || [B.3] SG_RET    ||
}                                                                                                                    // | || [B.3] FN_SGE    ||
/** Synthesizes the Stage-3 Clean Water Filter receipt for `integrated::rules` (`0x0010`). */                        // | || [B.3] DOC_FR    ||
#[must_use]                                                                                                          // | || [B.3] MU_FR     ||
pub fn int_rules_filter_receipt() -> CleanWaterFilterReceipt {                                                       // | || [B.3] FN_FR     ||
    let s1 = if verify_stage2_rules_filter_gate() { 1 } else { -1 };                                                 // | || [B.3] FR_S1     ||
    let mut rep = CheckReport::default();                                                                            // | || [B.3] FR_RP     ||
    let (live_rs, _) = load_ruleset_from_dir(&rules_dir(), &mut rep);                                                // | || [B.3] FR_LD     ||
    let builtin = RuleSet::builtin_rev5();                                                                           // | || [B.3] FR_BL     ||
    let s2 = if rep.error_count() == 0 && live_rs.max_line_cols == builtin.max_line_cols {                           // | || [B.3] FR_S2A    ||
        1                                                                                                            // | || [B.3] FR_S2B    ||
    } else {                                                                                                         // | || [B.3] FR_S2C    ||
        -1                                                                                                           // | || [B.3] FR_S2D    ||
    };                                                                                                               // | || [B.3] FR_S2     ||
    let t7_toml = fs::read(track7_dir().join("track.toml")).unwrap_or_default();                                     // | || [B.3] FR_T7     ||
    let s3 = if parse_track_policy_toml(&t7_toml, &live_rs).is_ok() { 1 } else { -1 };                               // | || [B.3] FR_S3     ||
    let ps = rules_proof_sheet(RULES_FULL_MASK);                                                                     // | || [B.3] FR_PS     ||
    let s4 = if ps.earned_baton != 0 && ps.t4_verdict >= 0 { 1 } else { -1 };                                        // | || [B.3] FR_S4     ||
    make_filter_receipt(                                                                                             // | || [B.3] FR_M0     ||
        FILTER_TIER_INTEGRATED,                                                                                      // | || [B.3] FR_M1     ||
        RULES_FULL_MASK as u16,                                                                                      // | || [B.3] FR_M2     ||
        INT_RULES_DIAG_LINKS,                                                                                        // | || [B.3] FR_M3     ||
        INT_RULES_BATON_BIT,                                                                                         // | || [B.3] FR_M4     ||
        s1,                                                                                                          // | || [B.3] FR_M5     ||
        s2,                                                                                                          // | || [B.3] FR_M6     ||
        s3,                                                                                                          // | || [B.3] FR_M7     ||
        s4,                                                                                                          // | || [B.3] FR_M8     ||
    )                                                                                                                // | || [B.3] FR_ME     ||
}                                                                                                                    // | || [B.3] FN_FRE    ||
/** Evaluates the Stage-3 rules integration oracle into [`IntRulesStatus`]. */                                       // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub fn eval_int_rules_oracle() -> IntRulesStatus {                                                                   // | || [B.3] FN_EV     ||
    let rcpt = int_rules_filter_receipt();                                                                           // | || [B.3] EV_RC     ||
    if rcpt.tier_rank != FILTER_TIER_INTEGRATED {                                                                    // | || [B.3] EV_H      ||
        IntRulesStatus::Halt                                                                                         // | || [B.3] EV_HR     ||
    } else if can_advance_filter_stage(&rcpt, FILTER_TIER_SYSTEM) {                                                  // | || [B.3] EV_P      ||
        IntRulesStatus::Proceed                                                                                    // ==| || [B.3] EV_PR     ||
    } else {                                                                                                         // | || [B.3] EV_R      ||
        IntRulesStatus::Rollback                                                                                     // | || [B.3] EV_RR     ||
    }                                                                                                                // | || [B.3] EV_E      ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Copies all 14 rule files into safe temp folders before testing live limit changes.     : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Keeps `copy_live_rules_to`, `update_tablet_max_cols`, `rejecting_int_preaudit`,  : || [B.4] INTERMED  ||
// ||   :   and Stage-3 receipt synthesis cleanly in Block 3 so Block 4 owns every `#[test]` (`no_leak=true`).          : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Tier-3 `rust_body.unit_test` proving 14-file rule parity,      : || [B.4] ENGINE    ||
// ||   :   `RuleFilePreAuditor` decoupling, `TrackPolicy` parsing, and `FILTER_TIER_SYSTEM` progression (`0x0010`).    : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.unit_test | archetype=verification_probe | subsystems=3 | zero_deps=true       : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri                                                : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTRACT++||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Rules Integration Bench | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Rules Integration 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]-----------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.unit_test : Stage-3 rules pipeline bench, Signal Triad, 4 `#[test]`s & 16B Proof Sheet.    | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 compile-time calipers pinning Rev 5, `0x0010`, 7 stems & 12B/16B PODs.     | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `int_rules_self_audit` verifying Rung-4 `rules_self_audit` & Stage-2 gate.   | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `int_rules_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP`.             | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Int Tests   : 4 live `#[test]` functions proving `--rules`, skew traps & `TrackPolicy`.    | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable 1x `int_rules_proof_sheet` (16B POD, earned baton `0x0010`).      | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`archetype=rust_unit_suite`).          | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED (`0x0010`) | 0:AWAIT | -1:ROLLBACK (`E-TEST-0931/0932`) | NULL:HALT (`E-TEST-0933`).   | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (6 Compile-Time Calipers) | Z=0 CALIBERS ]----------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 6 compile-time calipers for Rev 5, `0x0010`, Rung 1..4 seals, 7 stems & 12B/16B POD sizes.    | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Fails compilation immediately if lower-rung seals, rule stem count, or POD sizes ever drift.        | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluated at zero runtime cost by `rustc` before any Stage-3 `#[test]` executes.                    | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Seal, Baton, Stems & POD Calipers ([MIN/REQ]) ]--------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Compile-Time Tier-3 Rules Integration Invariants ] - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(                                                                                               // | || [A.1] REV_0     ||
    INT_RULES_REV == 5 && INT_RULES_BATON_BIT == 0x0010                                                              // | || [A.1] REV_1     ||
        && INT_RULES_SECTIONS == 4 && INT_RULES_TEST_COUNT == 4                                                      // | || [A.1] REV_2     ||
);                                                                                                                 // ==| || [A.1] REV_PIN   ||
const _: () = assert!(                                                                                               // | || [A.1] SLD_0     ||
    ERROR_SEALED == 1 && COMMON_SEALED == 1 && CORE_SEALED == 1 && RULES_SEALED == 1                                 // | || [A.1] SLD_1     ||
);                                                                                                                 // ==| || [A.1] SLD_PIN   ||
const _: () = assert!(RULE_STEMS.len() == 7 && INT_RULES_STATIC_ASSERTS == 6);                                     // ==| || [A.1] STM_PIN   ||
const _: () = assert!(std::mem::size_of::<IntRulesFlightCard>() == 12);                                            // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(std::mem::size_of::<IntRulesProofSheet>() == 16);                                            // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (IntRulesStatus::Proceed as i8) == 1 && (IntRulesStatus::Await as i8) == 0                                       // | || [A.1] T4_POS    ||
        && (IntRulesStatus::Rollback as i8) == -1 && (IntRulesStatus::Halt as i8) == -2                              // | || [A.1] T4_NEG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Suite Self-Audit) | Z=0 RUNTIME PROBE ]-------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `int_rules_self_audit` verifying Rung-4 `rules_self_audit` & Stage-2 Clean Water Filter gate.  | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guards against running Stage-3 rule mutation tests over a broken Stage-2 unit screen.               | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive check consumed 1x by `int_rules_proof_sheet` and Block 4 `#[test]` verification.    | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Suite Self-Audit & Stage-2 Gate Probe ([MIN/REQ]) ]------------------------------------------------ | || [A.2.1] PROBE   ||
// || | - - [ Group A.2.1.a: Upstream Self-Audit & Stage-2 Gate Check ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Executes non-destructive Tier-3 suite self-audit across Rung-4 `rules` and Stage-2 filter gate.
 *
 * # Errors
 * Returns `Err("[E-TEST-0933] ...")` if upstream self-audit fails, or `Err("[E-TEST-0932] ...")`
 * if the Stage-2 Clean Water Filter gate declines advancement.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn int_rules_self_audit() -> Result<(), &'static str> {                                                          // | || [A.2] SELF      ||
    if rules_self_audit().is_err() {                                                                                 // | || [A.2] SA_UP     ||
        return Err("[E-TEST-0933] integrated::rules failed: src/rules self-audit failed");                           // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_UPE    ||
    if !verify_stage2_rules_filter_gate() {                                                                          // | || [A.2] SA_SG     ||
        return Err("[E-TEST-0932] integrated::rules failed: Stage-2 rules filter gate declined");                    // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_SGE    ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `int_rules_triad_gate` (`Catch`/`Throw`/`Tripwire`) + 4-Signal Quad & `DAR_MAP`.               | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) when suite self-audit trips before reporting Stage-3 readiness upward.        | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `int_rules_self_audit()` first, then returns `eval_int_rules_oracle()`.                   | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Suite Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------ | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the Tier-3 `integrated::rules` Signal Triad gate returning [`IntRulesStatus`].
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] TG_MU     ||
pub fn int_rules_triad_gate() -> IntRulesStatus {                                                                    // | || [A.3] TRIAD_FN  ||
    if int_rules_self_audit().is_err() {                                                                             // | || [A.3] GATE_WIRE ||
        return IntRulesStatus::Halt;                                                                                 // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    eval_int_rules_oracle()                                                                                        // ==| || [A.3] EVAL_RET  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Integrated Rules Signal Semantics                   | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_0x0010@R20 | A.2=stage2_gate@R10 | A.3=triad_gate@R15 | A.4=four_sec_tests@R5                | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Live Four-Section Integrated Rules Tests | Z=0 INT_TESTS ]------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Executes 4 canonical Stage-3 `#[test]` cases proving `--rules` override, skew traps & parity.       | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Preserves every prior `rules/rules.rs` integration check while adding Stage-3 Clean Water gates.    | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Executed via `cargo test --test integrated_tests rules::` with zero test leaks outside Block 4.     | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Integrated Rules Test Functions ([STD]) ]--------------------------------------------- | || [A.4.1] UNIT_FNS||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[test]                                                                                                              // | || [A.4] T1_ATTR   ||
fn test_int_rules_sec1_always_pass_custom_rules_override_drives_rust_limit() {                                       // | || [A.4] SEC1_PASS ||
    assert!(verify_stage2_rules_filter_gate());                                                                      // | || [A.4] T1_SG     ||
    let g = TempDirGuard::new("int_rules_override");                                                                 // | || [A.4] T1_G      ||
    copy_live_rules_to(&g);                                                                                          // | || [A.4] T1_CP     ||
    let p_toml = g.path().join("structural_rulers/structural_rulers.toml");                                          // | || [A.4] T1_PT     ||
    let p_tab = g.path().join("structural_rulers/structural_rulers.tablet");                                         // | || [A.4] T1_PB     ||
    let r_toml = fs::read_to_string(p_toml).unwrap();                                                                // | || [A.4] T1_RT     ||
    let r_tab = fs::read_to_string(p_tab).unwrap();                                                                  // | || [A.4] T1_RB     ||
    let mod_toml = r_toml.replacen("max_line_cols = 100", "max_line_cols = 60", 1);                                  // | || [A.4] T1_MT     ||
    let mod_tab = update_tablet_max_cols(&r_tab, "60");                                                              // | || [A.4] T1_MB     ||
    assert_ne!(r_tab, mod_tab, "tablet rule room replacement must match");                                           // | || [A.4] T1_NE     ||
    let _ = g.write("structural_rulers/structural_rulers.toml", mod_toml.as_bytes());                                // | || [A.4] T1_WT     ||
    let _ = g.write("structural_rulers/structural_rulers.tablet", mod_tab.as_bytes());                               // | || [A.4] T1_WB     ||
    let rs_70 = g.write(                                                                                             // | || [A.4] T1_P0     ||
        "probe_70.rs",                                                                                               // | || [A.4] T1_P1     ||
        format!(                                                                                                     // | || [A.4] T1_P2     ||
            "// BLOCK 1:\n// BLOCK 2:\n// Doc.\n// BLOCK 3:\n// {}\n// BLOCK 4:\n// BLOCK 5:\n",                     // | || [A.4] T1_P3     ||
            "x".repeat(65)                                                                                           // | || [A.4] T1_P4     ||
        )                                                                                                            // | || [A.4] T1_P5     ||
        .as_bytes(),                                                                                                 // | || [A.4] T1_P6     ||
    );                                                                                                               // | || [A.4] T1_PE     ||
    let mut out = Vec::new();                                                                                        // | || [A.4] T1_O      ||
    let mut err = Vec::new();                                                                                        // | || [A.4] T1_E      ||
    let code = run_standalone_cli(                                                                                   // | || [A.4] T1_C0     ||
        &[                                                                                                           // | || [A.4] T1_C1     ||
            "--rules".into(), g.path().display().to_string(),                                                        // | || [A.4] T1_C2     ||
            "rust".into(), rs_70.display().to_string(),                                                              // | || [A.4] T1_C3     ||
        ],                                                                                                           // | || [A.4] T1_C4     ||
        &mut out, &mut err,                                                                                          // | || [A.4] T1_C5     ||
    );                                                                                                               // | || [A.4] T1_CE     ||
    assert_eq!(code, ExitCode::from(1));                                                                             // | || [A.4] T1_EX     ||
    assert!(String::from_utf8_lossy(&out).contains("VERDICT: -1:ROLLBACK"));                                         // | || [A.4] T1_VR     ||
}                                                                                                                    // | || [A.4] T1_END    ||
#[test]                                                                                                              // | || [A.4] T2_ATTR   ||
fn test_int_rules_sec2_never_fail_detects_toml_vs_tablet_rule_skew() {                                               // | || [A.4] SEC2_FAIL ||
    let g = TempDirGuard::new("int_rules_skew");                                                                     // | || [A.4] T2_G      ||
    copy_live_rules_to(&g);                                                                                          // | || [A.4] T2_CP     ||
    let p_toml = g.path().join("structural_rulers/structural_rulers.toml");                                          // | || [A.4] T2_PT     ||
    let r_toml = fs::read_to_string(p_toml).unwrap();                                                                // | || [A.4] T2_RT     ||
    let skewed = r_toml.replacen("max_line_cols = 100", "max_line_cols = 95", 1);                                    // | || [A.4] T2_SK     ||
    let _ = g.write("structural_rulers/structural_rulers.toml", skewed.as_bytes());                                  // | || [A.4] T2_WT     ||
    let mut rep = CheckReport::default();                                                                            // | || [A.4] T2_RP     ||
    let _ = load_ruleset_from_dir(g.path(), &mut rep);                                                               // | || [A.4] T2_LD     ||
    assert_report_has_code(&rep, DIAG_RULE_PARITY_MISMATCH, "int_rules_skew_0603");                                  // | || [A.4] T2_CD     ||
    let mut out = Vec::new();                                                                                        // | || [A.4] T2_O      ||
    let mut err = Vec::new();                                                                                        // | || [A.4] T2_E      ||
    let args = ["rules".into(), g.path().display().to_string()];                                                     // | || [A.4] T2_AR     ||
    let code = run_standalone_cli(&args, &mut out, &mut err);                                                        // | || [A.4] T2_CL     ||
    assert_eq!(code, ExitCode::from(1));                                                                             // | || [A.4] T2_EX     ||
    assert!(String::from_utf8_lossy(&out).contains("Rule parity mismatch"));                                         // | || [A.4] T2_MS     ||
    let mut hk_rep = CheckReport::default();                                                                         // | || [A.4] T2_HR     ||
    let _ = load_ruleset_from_dir_with(&rules_dir(), rejecting_int_preaudit, &mut hk_rep);                           // | || [A.4] T2_HK     ||
    let has_pre = hk_rep.issues.iter().any(|i| {                                                                     // | || [A.4] T2_H0     ||
        i.severity == Severity::Error && i.message.contains("pre-audit")                                             // | || [A.4] T2_H1     ||
    });                                                                                                              // | || [A.4] T2_H2     ||
    assert!(has_pre);                                                                                                // | || [A.4] T2_HE     ||
}                                                                                                                    // | || [A.4] T2_END    ||
#[test]                                                                                                              // | || [A.4] T3_ATTR   ||
fn test_int_rules_sec3_invariants_exact_disk_rules_and_track_policy() {                                              // | || [A.4] SEC3_INV  ||
    let g = TempDirGuard::new("int_rules_clean");                                                                    // | || [A.4] T3_G      ||
    copy_live_rules_to(&g);                                                                                          // | || [A.4] T3_CP     ||
    let mut out = Vec::new();                                                                                        // | || [A.4] T3_O      ||
    let mut err = Vec::new();                                                                                        // | || [A.4] T3_E      ||
    let args = ["-v".into(), "rules".into(), g.path().display().to_string()];                                        // | || [A.4] T3_AR     ||
    let code = run_standalone_cli(&args, &mut out, &mut err);                                                        // | || [A.4] T3_CL     ||
    assert_eq!(code, ExitCode::from(0));                                                                             // | || [A.4] T3_EX     ||
    assert!(String::from_utf8_lossy(&out).contains("parity=exact"));                                                 // | || [A.4] T3_PR     ||
    let t7 = fs::read(track7_dir().join("track.toml")).unwrap_or_default();                                          // | || [A.4] T3_T7     ||
    let pol = parse_track_policy_toml(&t7, &RuleSet::builtin_rev5())                                                 // | || [A.4] T3_PL0    ||
        .expect("live track7 policy parses");                                                                        // | || [A.4] T3_PL     ||
    assert_eq!(pol.track_id, "track_7");                                                                             // | || [A.4] T3_TN     ||
    assert!(!pol.python_allowed);                                                                                    // | || [A.4] T3_PY     ||
    assert_eq!(INT_RULES_MODULE_ID, "omnicode.track7.validator.omnicheck.tests.integrated.rules");                   // | || [A.4] T3_ID     ||
}                                                                                                                    // | || [A.4] T3_END    ||
#[test]                                                                                                              // | || [A.4] T4_ATTR   ||
fn test_int_rules_sec4_emergence_receipt_proof_and_readiness() {                                                     // | || [A.4] SEC4_EMER ||
    let rcpt = int_rules_filter_receipt();                                                                           // | || [A.4] T4_RC     ||
    assert_eq!(rcpt.tier_rank, FILTER_TIER_INTEGRATED);                                                              // | || [A.4] T4_TR     ||
    assert_eq!(rcpt.earned_baton, INT_RULES_BATON_BIT);                                                              // | || [A.4] T4_BT     ||
    assert!(can_advance_filter_stage(&rcpt, FILTER_TIER_SYSTEM));                                                    // | || [A.4] T4_ADV    ||
    let ps = int_rules_proof_sheet();                                                                                // | || [A.4] T4_PS     ||
    let card = int_rules_flight_card();                                                                              // | || [A.4] T4_FC     ||
    assert_proof_released(ps.earned_baton, ps.validity, ps.t4_verdict, "int_rules_proof");                           // | || [A.4] T4_PR     ||
    assert_eq!(int_rules_triad_gate(), IntRulesStatus::Proceed);                                                     // | || [A.4] T4_TG     ||
    assert_eq!(project_int_rules_double_rail(&card), "CLEAR:PROCEED");                                               // | || [A.4] T4_DR     ||
    assert_eq!(commit_int_rules_verdict(&card), Ok(INT_RULES_BATON_BIT));                                            // | || [A.4] T4_CM     ||
    assert!(is_int_rules_ready() && int_rules_status() == "READY");                                                  // | || [A.4] T4_RDY    ||
}                                                                                                                    // | || [A.4] T4_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Tier-3 Rules Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]--------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `IntRulesProofSheet` evaluating Sec 1..Sec 4 once (`1x`) + `0x0010` relay.          | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Hands Block 5 one verified Stage-3 POD without repeating upstream rules checks per query.           | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `C.1` (`int_rules_flight_card`) & `C.4` (`commit_int_rules_verdict`).        | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Integrated Rules Proof Sheet Synthesizer ([STD]) ]----------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `int_rules_proof_sheet` & Baton Interlock ] - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates Tier-3 `integrated::rules` criteria once (`1x`) into [`IntRulesProofSheet`].
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn int_rules_proof_sheet() -> IntRulesProofSheet {                                                               // | || [A.5] FN_PS     ||
    let sec1: i8 = if INT_RULES_REV == 5 && ERROR_SEALED == 1 && COMMON_SEALED == 1                                  // | || [A.5] PS_S1A    ||
        && CORE_SEALED == 1 && RULES_SEALED == 1 && verify_stage2_rules_filter_gate()                                // | || [A.5] PS_S1B    ||
    {                                                                                                                // | || [A.5] PS_S1C    ||
        1                                                                                                            // | || [A.5] PS_S1D    ||
    } else {                                                                                                         // | || [A.5] PS_S1E    ||
        -2                                                                                                           // | || [A.5] PS_S1F    ||
    };                                                                                                               // | || [A.5] PS_S1     ||
    let sec2: i8 = if int_rules_self_audit().is_ok() { 1 } else { -2 };                                              // | || [A.5] PS_S2     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 {                                                                         // | || [A.5] PS_S3A    ||
        eval_int_rules_oracle() as i8                                                                                // | || [A.5] PS_S3B    ||
    } else {                                                                                                         // | || [A.5] PS_S3C    ||
        IntRulesStatus::Halt as i8                                                                                   // | || [A.5] PS_S3D    ||
    };                                                                                                               // | || [A.5] PS_S3E    ||
    let sec4: i8 = if sec1 > 0 && sec2 > 0 && sec3 >= 0 && INT_RULES_SEALED == 1 {                                   // | || [A.5] PS_S4A    ||
        1                                                                                                            // | || [A.5] PS_S4B    ||
    } else {                                                                                                         // | || [A.5] PS_S4C    ||
        sec3                                                                                                         // | || [A.5] PS_S4D    ||
    };                                                                                                               // | || [A.5] PS_S4     ||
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
        933                                                                                                          // | || [A.5] PS_E3     ||
    } else {                                                                                                         // | || [A.5] PS_E4     ||
        932                                                                                                          // | || [A.5] PS_E5     ||
    };                                                                                                               // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (INT_RULES_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                  // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    IntRulesProofSheet {                                                                                             // | || [A.5] PS_LIT    ||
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
// ||   : For Everyday Builders: Confirms custom rule folders actually enforce new limits and catch mismatched twins.   : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pins 6 static calipers, `int_rules_self_audit`, Signal Triad, 4 `#[test]` cases  : || [A.6] INTERMED  ||
// ||   :   & executable `int_rules_proof_sheet` inside Block 4 certifying Stage-3 rules integration (`0x0010`).        : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Tier-3 `rust_unit_suite` proving 14-file `--rules` overrides,  : || [A.6] ENGINE    ||
// ||   :   skew rollback (`E-RULE-0603`), `RuleFilePreAuditor`, `TrackPolicy` & Stage-4 `FILTER_TIER_SYSTEM` handoff.  : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Suite Readiness : `int_rules_flight_card`, `is_int_rules_ready` & status port.      | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors  : Live Double-Rail & Tryte5 projectors + 4 safe-stop exits.         | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Suite Seal      : `INT_RULES_MODULE_ID`, `INT_RULES_SEALED` & Block 4 A.5 ref.      | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate     : `can_commit_int_rules`, `commit_int_rules_verdict` & contract.    | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd  : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Suite Flight Card & Readiness Port (`main()` [OMITTED]) | Z=0 EXEC ]---------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Populates 12B `IntRulesFlightCard` & publishes `is_int_rules_ready` & `int_rules_status`.           | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives `tests/integrated/main.rs` one O(1) readiness port for Stage-3 rules integration (`0x0010`).  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Block 4 `int_rules_proof_sheet()` once (`1x`) without repeating disk rule copies.         | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Suite Flight Card & Readiness Handshake ([MIN/REQ]) ]---------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Rollup & Status Port ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * Populates a 12-byte stack [`IntRulesFlightCard`] from [`int_rules_proof_sheet`] (`1x`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn int_rules_flight_card() -> IntRulesFlightCard {                                                               // | || [C.1] FN_FC     ||
    let ps = int_rules_proof_sheet();                                                                                // | || [C.1] FC_PS     ||
    IntRulesFlightCard {                                                                                             // | || [C.1] FC_LIT    ||
        static_asserts: INT_RULES_STATIC_ASSERTS,                                                                    // | || [C.1] FC_SA     ||
        unit_tests: INT_RULES_TEST_COUNT,                                                                            // | || [C.1] FC_UT     ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        sections: INT_RULES_SECTIONS,                                                                                // | || [C.1] FC_SEC    ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `integrated::rules` earns its Stage-3 baton (`0x0010`).
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_int_rules_ready() -> bool {                                                                                // | || [C.1] FN_RDY    ||
    int_rules_proof_sheet().earned_baton != 0                                                                        // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for Tier-3 rules integration diagnostics.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn int_rules_status() -> &'static str {                                                                          // | || [C.1] FN_STS    ||
    if is_int_rules_ready() { "READY" } else { "UNAVAILABLE" }                                                       // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || | NOTE (Test Harness): Custom `fn main()` is intentionally [OMITTED]; `cargo test` drives Block 4 `#[test]`s.     | || [C.1] OMIT_NOTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Live Double-Rail DAR Projectors | Z=0 PROJECT ]--------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `IntRulesFlightCard` onto 4 safe-stop T4 exits, Double-Rail labels & Tryte5 octets.        | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps 14-file `--rules` override and parity skew faults legible before Tier-4 binary tests run.     | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors reverse-walk `Closing <-- Audit <-- Rung 4` onto `CLEAR/THROW/TRIP`.               | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live Projectors ([MIN/REQ]) ]----------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Reverse-Walk Rails & Projection Functions ] - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Stage-3 14-file rules pipeline earns baton `0x0010`, 6 links -> Tier-4 open )       | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Integrated rules suite resting calmly at Tryte5 245 pending review )                | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Rule skew or TrackPolicy drift -> `E-TEST-0931/0932` back to failing rule pair )    | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken caliper or upstream self-audit halts closed at `E-TEST-0933` Tryte5 243 )    | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects an [`IntRulesFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` label.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_int_rules_double_rail(card: &IntRulesFlightCard) -> &'static str {                              // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (IntRulesStatus::Halt as i8) {                                        // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (IntRulesStatus::Rollback as i8) {                                                    // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (IntRulesStatus::Await as i8) {                                                       // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects an [`IntRulesFlightCard`] onto its Tryte5 sentinel octet (`243..=246`).
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_int_rules_tryte5(card: &IntRulesFlightCard) -> u8 {                                             // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= (IntRulesStatus::Halt as i8) {                                        // | || [C.2] PT5_H     ||
        Tryte5Trunk::Halt.as_u8()                                                                                    // | || [C.2] PT5_HR    ||
    } else if card.micro_si == (IntRulesStatus::Rollback as i8) {                                                    // | || [C.2] PT5_R     ||
        Tryte5Trunk::Rollback.as_u8()                                                                                // | || [C.2] PT5_RR    ||
    } else if card.micro_si == (IntRulesStatus::Await as i8) {                                                       // | || [C.2] PT5_A     ||
        Tryte5Trunk::Await.as_u8()                                                                                   // | || [C.2] PT5_AR    ||
    } else {                                                                                                         // | || [C.2] PT5_P     ||
        Tryte5Trunk::Proceed.as_u8()                                                                               // ==| || [C.2] PT5_PR    ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Suite Identity Seal & Earned Baton | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `INT_RULES_MODULE_ID` matching Block 1 `@id` and `INT_RULES_SEALED` baton (`1`).          | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Lets `tests/integrated/main.rs` anchor Rung-4 Stage-3 integration at compile time (`0x0010`).       | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Suite Identity Constant & Baton Pin ([MIN/REQ]) ]-------------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Suite ID & Seal Baton ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/** Canonical dot-separated identity matching Block 1 `@id` for `tests.integrated.rules`. */                         // | || [C.3] DOC_ID    ||
pub const INT_RULES_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.tests.integrated.rules";                  // | || [C.3] SEAL_ID   ||
/** Earned compile-time verification baton certifying Tier-3 rules integration closure (`1`). */                     // | || [C.3] DOC_SLD   ||
pub const INT_RULES_SEALED: u32 = 1;                                                                               // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Suite Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in `const fn` (`can_commit_int_rules` & `commit_int_rules_verdict`).            | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases Rung-4 Stage-3 baton `0x0010` ONLY when all 4 sections clear with zero padding drift.      | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_int_rules` checks 12B POD pins; `commit_int_rules_verdict` emits `Ok(0x0010)`.          | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Stage-3 Baton Emitter ([STD]) ]--------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On Predicate & Atomic Stage-3 Rules Gate ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release Stage-3 `0x0010`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_int_rules(card: &IntRulesFlightCard) -> bool {                                               // | || [C.4] FN_CAN    ||
    INT_RULES_SEALED == 1                                                                                            // | || [C.4] CAN_SLD   ||
        && !INT_RULES_MODULE_ID.is_empty()                                                                           // | || [C.4] CAN_ID    ||
        && card.static_asserts == INT_RULES_STATIC_ASSERTS                                                           // | || [C.4] CAN_SA    ||
        && card.unit_tests == INT_RULES_TEST_COUNT                                                                   // | || [C.4] CAN_UT    ||
        && card.sections == INT_RULES_SECTIONS                                                                       // | || [C.4] CAN_SEC   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (IntRulesStatus::Await as i8)                                                            // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_int_rules`] before releasing Stage-3 baton `0x0010`.
 *
 * # Errors
 * Returns `Err("E-TEST-0933")` on halt or `Err("E-TEST-0931")` on rollback.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_int_rules_verdict(                                                                               // | || [C.4] FN_CMT0   ||
    card: &IntRulesFlightCard,                                                                                       // | || [C.4] FN_CMT1   ||
) -> Result<u32, &'static str> {                                                                                     // | || [C.4] FN_CMT    ||
    if !can_commit_int_rules(card) {                                                                                 // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (IntRulesStatus::Halt as i8) {                                    // | || [C.4] CMT_H     ||
            return Err("E-TEST-0933");                                                                               // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        return Err("E-TEST-0931");                                                                                   // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(INT_RULES_BATON_BIT)                                                                                        // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to DAR triage.         | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.unit_test | archetype=rust_test_suite | role=unit_test_suite               | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=test_harness | flight_card=true | readiness_probe=true | module_id=true            | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms custom rule folders actually govern checks and catch broken rule pairs.       : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Feeds 12B `IntRulesFlightCard` from Block 4 `A.5` (`1x`), projects               : || [C.5] INTERMED  ||
// ||   :   Double-Rail/Tryte5 & releases Stage-3 baton `0x0010` (`6` coded links) cleanly toward `system_tests`.       : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Tier-3 Clean Water Filter rules pipeline closing 14-file parity,        : || [C.5] ENGINE    ||
// ||   :   `RuleFilePreAuditor` decoupling, and `TrackPolicy` parsing with ALGO-02 V2 3rd key ahead of Tier-4 trials.  : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Stage-3 14-file rules pipeline earns `0x0010` (`6` links); Tier-4 open.    : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Integrated rules suite pauses calmly at Tryte5 245 without mutating disks. : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Rule skew or TrackPolicy drift routes back via `E-TEST-0931/0932`.         : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken caliper or upstream self-audit halts closed via `E-TEST-0933`.      : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Psalms 72:19 (open:WEB) [C61.200[+00-+]]                                                 : || [C.5] 3RD_KEY   ||
// ||   :   "Blessed be his glorious name forever! Let the whole earth be filled with his glory!                        : || [C.5] 3RD_TXT   ||
// ||   :    Amen and amen."                                                                                            : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
