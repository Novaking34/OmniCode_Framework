// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Test Fixtures & Stage-1 Filter Screens  | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, std-only fixture leaf chassis & seams.    | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Unit-Test Identity ] - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omnicheck/tests/common/fixtures.rs                                                     | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.tests.common.fixtures                                        | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Verification Floor - Deterministic Fixtures & Stage-1 Clean Water Filter Screens Leaf    | || [M.2] LAYER     ||
// || | @archetype     rust_unit_test | verification_probe | std_only | zero_deps | zero_unsafe | tier_1_working        | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_unit_test ] | Option A 143+1 LF = 144 B | Rust 2024                        | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-25                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-25                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Fixture Seams ([MIN/REQ]) ]--------------------------------- | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Track 7 Verification Floor (`omnicheck` + `omnitool`)                                   | || [M.4] SYSTEM    ||
// || | @role          Supply Deterministic Test Payloads & Stage-1 Clean Water Filter Baseline Screens (`error..rules`)| || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Shared Test Fixtures Leaf)                        | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(1) static fixtures + O(N) Stage-1 functional baseline probes feeding Tier-2 unit entry gates   | || [M.5] SCALE     ||
// || | @format        rust_vault_unit_test                                                                             | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 (fixture) | IDEAL=4 (4 Stage-1 screens) | MAX=16B ProofSheet              | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests class:rust_metadata.unit_test schema_tier:standard                                  | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: tests/common/mod.rs | peers: workspace, assertions | used_by: functional & unit tiers    | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Deterministic pure payloads: zero random state, zero network calls, zero persistent debris.   | || [M.6] INVAR 2   ||
// || |                3. Stage-1 baseline screens feed `CleanWaterFilterReceipt` (`tier_rank = 1`) into Tier-2 units.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Job 28:1                                                                                       : || [Z:-1] KJV (0)  ||
// ||   :   "Surely there is a vein for the silver, and a place for gold where they fine it."                           : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web John 6:6                                                                                       : || [Z:-1] WEB (+1) ||
// ||   :   "This he said to test him, for he himself knew what he would do."                                           : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C55.140[0+-0+]] (Job 28:1) | [C108.27[-0---]] (John 6:6) dual-witness coordinates             : || [Z:-1] ANCHOR   ||
// ||   : @principle     Prepared test samples and Stage-1 screens refine coarse surface checks before deep unit trials : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:f4b29f6cdaa69d3029814a39:2dabefb4286d85c41110639d8da6f8418b44a1104fb77511      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Keeps reusable clean and broken test samples in one toolbox so individual tests      : || [M.8] HUMAN     ||
// ||   :     stay short, focused on what they check, and free of duplicated setup boilerplate.                         : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Provides `sample_clean_rust`, fault samples, `write_minimal_rule_pair`, and    : || [M.8] INTERMED  ||
// ||   :     `screen_stage1_{error,common,core,rules}_baseline` returning `CleanWaterFilterReceipt` (`tier_rank = 1`). : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Shared workbench leaf (`0x04`, `E-TEST-0031..0033`) bridging coarse   : || [M.8] ENGINE    ||
// ||   :     Stage-1 functional screening directly into Tier-2 unit entry gates across `omnicheck` Cargo binaries.     : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.unit_test | modules=10 | tags=24 | seal=V2 | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, unit-test ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.         : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Deterministic Fixtures & Screens  | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Imports | O.3 Pins | O.4 Status & PODs | O.5 Model | O.6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Fixtures Leaf Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.unit_test : Shared deterministic payloads & Stage-1 Clean Water Filter screens leaf.    | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Leaf Rustdoc & Allow : Closed `/*! ... */` docs + `#![allow(dead_code)]` for 4 binaries.   | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Zero-Dep Firewall    : Peer `assertions`/`workspace` + `omnicheck::{error..scripture}`.    | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Pins & Diag Codes    : Rev 5, baton `0x04`, Stage-1 domain count & `DIAG_TEST_FIXTURE_*`.  | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Status & Proof PODs  : `FixturesStatus`, 12B `FixturesFlightCard` & 16B ProofSheet.        | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Leaf Multi-Line Rustdoc & Dead-Code Allowance | Z=0 THRESHOLD ]----------------------------------------+ || [O.1] SUITE_DOC ||
// || | DOC: WHAT - Documents shared deterministic fixture payloads and Stage-1 functional baseline screens.            | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Concentrating fixture builders here keeps individual test suites short, readable, and focused.      | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Option A multi-line `/*! ... */` plus `#![allow(dead_code)]` cleanly inside `O.1.1`.                | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Documentation & Allow Latch ([MIN/REQ]) ]---------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Module Documentation & Diagnostic Code Map ] - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Shared deterministic test fixtures & Stage-1 Clean Water Filter screens for Track 7 suites.
 *
 * # Diagnostic & DAR Codes
 * - `[E-AUDT-0031 | Tryte5 248/0xF8 TrapBus       | -1:ROLLBACK]`: Fixture scratch write fault.
 * - `[E-AUDT-0032 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Stage-1 baseline screen drift.
 * - `[E-AUDT-0033 | Tryte5 243/0xF3 Halt          | NULL:HALT  ]`: Fixtures self-audit tripwire.
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
#![allow(dead_code)]                                                                                               // ==| || [PIN] ALLOW_DC  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-Dep Peer & Crate Import Firewall | Z=0 FIREWALL ]-------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits peer `assertions`/`workspace` types plus Rung 1..5 public `omnicheck` screen surfaces.       | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enables Stage-1 baseline screens to verify real crate Proof Sheets and coded faults directly.       | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports confined strictly to `O.2.1` with zero leakage into Blocks 3, 4, or 5.       | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Peer Helpers & Rung 1..5 Public Crate Bindings ([MIN/REQ]) ]--------------------------------------- | || [O.2.1] TARGET  ||
// || | - - [ Group O.2.1.a: Peer Receipts/Guards & `omnicheck::{error,common,core,rules,scripture}` ] - - - - - - - -  | || [GRP] O.2.1.a   ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PATH  ||
use super::assertions::{                                                                                             // | || [O.2] USE_A0    ||
    CleanWaterFilterReceipt, FILTER_TIER_FUNCTIONAL, FILTER_TIER_INTEGRATED, FILTER_TIER_SYSTEM,                     // | || [O.2] USE_A1    ||
    FILTER_TIER_UNIT, can_advance_filter_stage,                                                                      // | || [O.2] USE_A2    ||
};                                                                                                                   // | || [O.2] USE_AE    ||
use super::workspace::TempDirGuard;                                                                                  // | || [O.2] USE_WSP   ||
use omnicheck::common::{                                                                                             // | || [O.2] USE_C0    ||
    COMMON_CRATE_BATON_RUNG2, COMMON_FULL_MASK, SOVEREIGN_VAULT_COLS, common_proof_sheet,                            // | || [O.2] USE_C1    ||
    find_non_ascii, parse_contract_kv_tokens, vault_proof_sheet,                                                     // | || [O.2] USE_C2    ||
};                                                                                                                   // | || [O.2] USE_CE    ||
use omnicheck::core::{                                                                                               // | || [O.2] USE_K0    ||
    AuditScope, CORE_BATON_RUNG3, CheckReport, DIAG_CORE_CRLF_LINE_ENDING, DIAG_CORE_NON_ASCII,                      // | || [O.2] USE_K1    ||
    DefaultHygieneRulers, ScopeMode, Severity, T4Verdict, audit_common_hygiene,                                      // | || [O.2] USE_K2    ||
    audit_common_hygiene_scoped, core_proof_sheet,                                                                   // | || [O.2] USE_K3    ||
};                                                                                                                   // | || [O.2] USE_KE    ||
use omnicheck::error::{                                                                                              // | || [O.2] USE_E0    ||
    DIAG_BUILD_MODA_PROCEED, DIAG_DAR_EMPTY_HINT, DIAG_FRWK_HUB_EMPTY, DIAG_META_EMPTY_TAG,                          // | || [O.2] USE_E1    ||
    DarRepairTicket, DarRepairTier, DiagCoord, DiagDomain, DiagLevel, ERROR_CRATE_BATON_RUNG1,                       // | || [O.2] USE_E2    ||
    ERROR_FULL_MASK, OmniDiagCode, StructuredLogRecord, Tryte5Trunk, codes_proof_sheet,                              // | || [O.2] USE_E3    ||
    error_proof_sheet,                                                                                               // | || [O.2] USE_E4    ||
};                                                                                                                   // | || [O.2] USE_EE    ||
use omnicheck::rules::{                                                                                              // | || [O.2] USE_R0    ||
    DIAG_RULE_PARITY_IO_MISSING, RULES_CRATE_BATON_RUNG4, RULES_FULL_MASK, RuleSet,                                  // | || [O.2] USE_R1    ||
    load_ruleset_from_dir, parse_structural_rulers_tablet, parse_structural_rulers_toml,                             // | || [O.2] USE_R2    ||
    rules_proof_sheet,                                                                                               // | || [O.2] USE_R3    ||
};                                                                                                                   // | || [O.2] USE_RE    ||
use omnicheck::scripture::{                                                                                          // | || [O.2] USE_S0    ||
    SCRIPTURE_CRATE_BATON_RUNG5, SCRIPTURE_FULL_MASK, canon::CANON_TOTAL_BOOKS,                                      // | || [O.2] USE_S1    ||
    cipher_seam::{CipherAvailability, CipherSeamStatus, eval_cipher_seam_status},                                    // | || [O.2] USE_S2    ||
    crypto::is_valid_v2_seal_syntax, cube::coord_from_ordinal,                                                       // | || [O.2] USE_S3    ||
    ledger_toml::parse_ledger_toml_entries, scripture_proof_sheet,                                                   // | || [O.2] USE_S4    ||
    store::prelock_sentinel_for_trite,                                                                               // | || [O.2] USE_S5    ||
};                                                                                                                   // | || [O.2] USE_SE    ||
use omnicheck::auditors::framework::metadata::MetadataFileKind;                                                      // | || [O.2] USE_FK    ||
use omnicheck::auditors::framework::{                                                                                // | || [O.2] USE_F0    ||
    FRAMEWORK_BATON_BIT, FRAMEWORK_FULL_MASK, detect_framework_file_kind,                                            // | || [O.2] USE_F1    ||
    evaluate_framework_content_with_rules, framework_proof_sheet,                                                    // | || [O.2] USE_F2    ||
};                                                                                                                   // | || [O.2] USE_FE    ||
use omnicheck::auditors::languages::omnicode::tablet::audit_tablet_content_with_rules;                               // | || [O.2] USE_LT    ||
use omnicheck::auditors::languages::traditional::c::audit_c_content_with_rules;                                      // | || [O.2] USE_LC    ||
use omnicheck::auditors::languages::{                                                                                // | || [O.2] USE_L0    ||
    LANGUAGES_WING_MASK, languages_hub_proof_sheet,                                                                  // | || [O.2] USE_L1    ||
};                                                                                                                   // | || [O.2] USE_LE    ||
use omnicheck::error::{                                                                                              // | || [O.2] USE_LD0   ||
    DIAG_LANG_C_FORBIDDEN_CONSTRUCT, DIAG_OMNI_TABLET_WALL_OR_BLANK,                                                 // | || [O.2] USE_LD1   ||
};                                                                                                                 // ==| || [O.2] USE_LDE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Fixture Pins, Screen Count & Codes | Z=0 PINS ]----------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, baton `0x04`, 6 active Stage-1 screen domains & `DIAG_TEST_FIXTURE_*` codes.           | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Stage-1 baseline screen expectations synchronized with Rungs `1..6` (`error..framework`).     | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified statically by Block 4 `A.1` const calipers before Block 5 readiness checks execute.        | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Baton Bit, Domain Count & Diagnostic Codes ([MIN/REQ]) ]--------------------------------- | || [O.3.1] VECTORS ||
// || | - - [ Group O.3.1.a: Fixture Pins & E-AUDT-0031..0033 Codes ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/** Shared test fixtures leaf ABI revision pin (`Rev 5`). */                                                         // | || [O.3] DOC_REV   ||
pub const FIXTURES_REV: u32 = 5;                                                                                   // ==| || [PIN] REV=5     ||
/** Earned child baton bit for `tests::common::fixtures` (`0x04`). */                                                // | || [O.3] DOC_BTN   ||
pub const FIXTURES_BATON_BIT: u32 = 0x04;                                                                          // ==| || [PIN] BATON=04  ||
/**
 * Count of Rung `1..7` Stage-1 baseline screens provided (`7`: error..languages).
 *
 * # Value & Invariants
 * Fixed at `7`; verified statically in Block 4 `A.1` and iterated in `eval_fixtures_status()`.
 */                                                                                                                  // | || [O.3] DOC_CNT   ||
pub const STAGE1_SCREEN_DOMAINS: u32 = 7;                                                                          // ==| || [PIN] SCR=7     ||
/** Diagnostic code `[E-AUDT-0031 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]` for write fault. */                      // | || [O.3] DOC_D1    ||
pub const DIAG_TEST_FIXTURE_WRITE: OmniDiagCode =                                                                    // | || [O.3] D1_DEF    ||
    OmniDiagCode::with_trunk(DiagLevel::Error, DiagDomain::Audit, 31, Tryte5Trunk::TrapBus);                         // | || [PIN] E_0031    ||
/** Diagnostic code `[E-AUDT-0032 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]` for screen err. */                 // | || [O.3] DOC_D2    ||
pub const DIAG_TEST_FIXTURE_SCREEN: OmniDiagCode =                                                                   // | || [O.3] D2_DEF    ||
    OmniDiagCode::with_trunk(DiagLevel::Error, DiagDomain::Audit, 32, Tryte5Trunk::TrapParityCrc);                   // | || [PIN] E_0032    ||
/** Diagnostic code `[E-AUDT-0033 | Tryte5 243/0xF3 Halt | NULL:HALT]` for fixtures self-audit. */                   // | || [O.3] DOC_D3    ||
pub const DIAG_TEST_FIXTURE_SELF_AUDIT: OmniDiagCode =                                                               // | || [O.3] D3_DEF    ||
    OmniDiagCode::with_trunk(DiagLevel::Error, DiagDomain::Audit, 33, Tryte5Trunk::Halt);                          // ==| || [PIN] E_0033    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: FixturesStatus, 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]--------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `FixturesStatus`, 12B `FixturesFlightCard` & 16B `FixturesProofSheet` PODs.                 | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Locks exact zero-padding C-ABI layouts before Block 3 builds sample payloads and Stage-1 screens.   | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(i8)]` enum + `#[repr(C)]` zero-padding PODs pinned statically in Block 4 `A.1`.             | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Fixture Status Enum & Proof PODs ([STD]) ]--------------------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: FixturesStatus, 12B Flight Card & 16B Proof Sheet ] - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/** Quad-state T4 outcome for `tests::common::fixtures` verification (`+1/0/-1/-2`). */                              // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum FixturesStatus {                                                                                            // | || [O.4] ST_DEF    ||
    /** All 4 Stage-1 baseline screens and static fixtures hold (`+1:PROCEED`). */                                   // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Partial baseline screens standing cleanly at rest (`0:AWAIT`). */                                            // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** Fixture payload or Stage-1 baseline screen rejected (`-1:ROLLBACK`). */                                      // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Fixtures self-audit or caliper tripped fail-closed (`NULL:HALT`). */                                         // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/** Fixed 12-byte `#[repr(C)]` zero-padding Fixtures Flight Card POD. */                                             // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct FixturesFlightCard {                                                                                      // | || [O.4] FC_DEF    ||
    /** Count of static assertions pinned in Block 4 (`5`). */                                                       // | || [O.4] FC_F1     ||
    pub static_asserts: u32,                                                                                         // | || [POD] ASSERTS   ||
    /** Earned child baton bit (`FIXTURES_BATON_BIT == 0x04` when ready, else `0`). */                               // | || [O.4] FC_F2     ||
    pub baton_bit: u32,                                                                                              // | || [POD] BATON     ||
    /** Macro CPI- rail ground clarity (`+1` clear, `-2` trip). */                                                   // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /** Micro -SI rail fixtures leaf status (`+1`, `0`, `-1`, `-2`). */                                              // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /** Track 0 aligned Tryte5 sentinel trunk byte (`243..=255`). */                                                 // | || [O.4] FC_F5     ||
    pub tryte5_trunk: u8,                                                                                            // | || [POD] TRUNK     ||
    /** Explicit zero alignment pad byte locking exact 12-byte ABI size. */                                          // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/** Fixed 16-byte `#[repr(C)]` zero-padding Fixtures Proof Sheet POD synthesized in Block 4. */                      // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct FixturesProofSheet {                                                                                      // | || [O.4] PS_DEF    ||
    /** Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`). */                                     // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold). */                               // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else DAR subcode (`31..=33`). */                                                            // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 static calipers verdict (`+1` or `-2`). */                                                         // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 self-audit verdict (`+1` or `-2`). */                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 live Stage-1 screens verdict (`+1`, `0`, `-1`, or `-2`). */                                        // | || [O.4] PS_F6     ||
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
// ||   : For Everyday Builders: Keeps ready-made good and bad sample inputs in one place for every test suite to use.  : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Connects `TempDirGuard` and `CleanWaterFilterReceipt` to real `omnicheck` Rung   : || [O.5] INTERMED  ||
// ||   :   1..4 Proof Sheets before Block 3 builds sample payloads and Stage-1 functional baseline screens.            : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep fixture workbench leaf (`0x04`) pinning `E-AUDT-0031..0033`    : || [O.5] ENGINE    ||
// ||   :   and 12B/16B `#[repr(C)]` PODs feeding Tier-2 unit entry gates across all Cargo verification binaries.       : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.unit_test | zero_deps=true | zero_unsafe=true | repr_c=true                : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Fixtures & Stage-1 Filter Screens         | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Fixtures | [B.2] Stage-1 Screens | [B.3] Status Eval | [B.4] WHY/Gate        || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] rust_body.unit_test : Deterministic test payloads & Stage-1 Clean Water Filter baseline screens.      | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Pure Fixtures    : `sample_clean_rust`, fault byte vectors & `write_minimal_rule_pair`.      | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Stage-1 Screens  : `screen_stage1_{error,common,core,rules,scripture}_baseline` (`tier 1`).  | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Status Evaluator : `eval_fixtures_status` & `fixtures_diag_for_status` (`E-AUDT-0031..33`).  | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY : Strict zero-`#[test]` Body boundary + `@body_contract`.                   | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Pure Source, Fault & Minimal Rule-Capsule Fixtures | Z=0 FIXTURES ]---------------------------+ || [B.1] FIXTURES  ||
// || | DOC: WHAT - Supplies clean Rust skeletons, non-ASCII/CRLF/block-order faults & minimal `.toml`/`.tablet` twins. | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps individual functional and unit tests short and focused strictly on verifying target behavior. | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Static `&'static` payloads plus `write_minimal_rule_pair` writing cleanly into a `TempDirGuard`.    | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Static Payloads & Scratch Rule-Pair Writer ([MIN/REQ]) ]------------------------------------------- | || [B.1.1] FIX_FNS ||
// || | - - [ Group B.1.1.a: Clean Skeleton, Adversarial Faults & Minimal Dual-Witness Capsules ] - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Returns a minimal clean 5-Block `.rs` fixture matching Rev 5 hygiene rules.
 */                                                                                                                  // | || [B.1] DOC_CR    ||
#[must_use]                                                                                                          // | || [B.1] MU_CR     ||
pub fn sample_clean_rust() -> &'static str {                                                                         // | || [B.1] FN_CR     ||
    concat!(                                                                                                         // | || [B.1] CR_0      ||
        "// BLOCK 1:\n// BLOCK 2:\n/",                                                                               // | || [B.1] CR_1      ||
        "/! Test module docs.\n// BLOCK 3:\n/",                                                                      // | || [B.1] CR_2      ||
        "// Doc.\npub fn demo() {}\n// BLOCK 4:\n// BLOCK 5:\n",                                                     // | || [B.1] CR_3      ||
    )                                                                                                                // | || [B.1] CR_RET    ||
}                                                                                                                    // | || [B.1] FN_CRE    ||
/**
 * Returns a 5-Block byte vector carrying one UTF-8 non-ASCII byte (`0xC3, 0xA9`, `E-CORE-1001`).
 */                                                                                                                  // | || [B.1] DOC_NA    ||
#[must_use]                                                                                                          // | || [B.1] MU_NA     ||
pub fn sample_non_ascii_bytes() -> &'static [u8] {                                                                   // | || [B.1] FN_NA     ||
    b"// BLOCK 1:\n// BLOCK 2:\n// caf\xC3\xA9\n// BLOCK 3:\n// BLOCK 4:\n// BLOCK 5:\n"                             // | || [B.1] NA_RET    ||
}                                                                                                                    // | || [B.1] FN_NAE    ||
/**
 * Returns a 5-Block byte vector containing Windows CRLF (`\r\n`, `E-CORE-1002`).
 */                                                                                                                  // | || [B.1] DOC_CL    ||
#[must_use]                                                                                                          // | || [B.1] MU_CL     ||
pub fn sample_crlf_bytes() -> &'static [u8] {                                                                        // | || [B.1] FN_CL     ||
    b"// BLOCK 1:\r\n// BLOCK 2:\n// BLOCK 3:\n// BLOCK 4:\n// BLOCK 5:\n"                                           // | || [B.1] CL_RET    ||
}                                                                                                                    // | || [B.1] FN_CLE    ||
/**
 * Returns a byte vector with `BLOCK 3:` before `BLOCK 2:` (`E-CORE-1004`).
 */                                                                                                                  // | || [B.1] DOC_OO    ||
#[must_use]                                                                                                          // | || [B.1] MU_OO     ||
pub fn sample_out_of_order_blocks() -> &'static [u8] {                                                               // | || [B.1] FN_OO     ||
    b"// BLOCK 1:\n// BLOCK 3:\n// BLOCK 2:\n// BLOCK 4:\n// BLOCK 5:\n"                                             // | || [B.1] OO_RET    ||
}                                                                                                                    // | || [B.1] FN_OOE    ||
/**
 * Returns a minimal valid `structural_rulers.toml` capsule matching builtin Rev 5 defaults.
 */                                                                                                                  // | || [B.1] DOC_RT    ||
#[must_use]                                                                                                          // | || [B.1] MU_RT     ||
pub fn sample_minimal_rulers_toml() -> &'static str {                                                                // | || [B.1] FN_RT     ||
    concat!(                                                                                                         // | || [B.1] RT_0      ||
        "# BLOCK 1:\n# BLOCK 2:\n[rulers]\n",                                                                        // | || [B.1] RT_1      ||
        "banner_cols = 80\n",                                                                                        // | || [B.1] RT_2      ||
        "max_line_cols = 100\n",                                                                                     // | || [B.1] RT_3      ||
        "tablet_vault_cols = 100\n",                                                                                 // | || [B.1] RT_4      ||
        "tablet_pillar_col = 77\n",                                                                                  // | || [B.1] RT_5      ||
        "tablet_room_left_col = 3\n",                                                                                // | || [B.1] RT_6      ||
        "tablet_room_right_col = 75\n",                                                                              // | || [B.1] RT_7      ||
        "ascii_only = true\n",                                                                                       // | || [B.1] RT_8      ||
        "require_5block = true\n",                                                                                   // | || [B.1] RT_9      ||
        "# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",                                                                      // | || [B.1] RT_10     ||
    )                                                                                                                // | || [B.1] RT_E      ||
}                                                                                                                    // | || [B.1] FN_RTE    ||
/**
 * Returns a minimal valid `structural_rulers.tablet` twin (`diverge=true` shifts max cols to 96).
 */                                                                                                                  // | || [B.1] DOC_RB    ||
#[must_use]                                                                                                          // | || [B.1] MU_RB     ||
pub fn sample_minimal_rulers_tablet(diverge: bool) -> &'static str {                                                 // | || [B.1] FN_RB     ||
    if diverge {                                                                                                     // | || [B.1] RB_0      ||
        concat!(                                                                                                     // | || [B.1] RB_1      ||
            "BLOCK 1:\nBLOCK 2:\n",                                                                                  // | || [B.1] RB_2      ||
            "| | banner_cols           : 80                                             |\n",                        // | || [B.1] RB_3      ||
            "| | max_line_cols         : 96                                             |\n",                        // | || [B.1] RB_4      ||
            "| | tablet_vault_cols     : 100                                            |\n",                        // | || [B.1] RB_5      ||
            "| | tablet_pillar_col     : 77                                             |\n",                        // | || [B.1] RB_6      ||
            "| | tablet_room_left_col  : 3                                              |\n",                        // | || [B.1] RB_7      ||
            "| | tablet_room_right_col : 75                                             |\n",                        // | || [B.1] RB_8      ||
            "| | ascii_only            : true                                           |\n",                        // | || [B.1] RB_9      ||
            "| | require_5block        : true                                           |\n",                        // | || [B.1] RB_10     ||
            "BLOCK 3:\nBLOCK 4:\nBLOCK 5:\n",                                                                        // | || [B.1] RB_11     ||
        )                                                                                                            // | || [B.1] RB_12     ||
    } else {                                                                                                         // | || [B.1] RB_13     ||
        concat!(                                                                                                     // | || [B.1] RB_14     ||
            "BLOCK 1:\nBLOCK 2:\n",                                                                                  // | || [B.1] RB_15     ||
            "| | banner_cols           : 80                                             |\n",                        // | || [B.1] RB_16     ||
            "| | max_line_cols         : 100                                            |\n",                        // | || [B.1] RB_17     ||
            "| | tablet_vault_cols     : 100                                            |\n",                        // | || [B.1] RB_18     ||
            "| | tablet_pillar_col     : 77                                             |\n",                        // | || [B.1] RB_19     ||
            "| | tablet_room_left_col  : 3                                              |\n",                        // | || [B.1] RB_20     ||
            "| | tablet_room_right_col : 75                                             |\n",                        // | || [B.1] RB_21     ||
            "| | ascii_only            : true                                           |\n",                        // | || [B.1] RB_22     ||
            "| | require_5block        : true                                           |\n",                        // | || [B.1] RB_23     ||
            "BLOCK 3:\nBLOCK 4:\nBLOCK 5:\n",                                                                        // | || [B.1] RB_24     ||
        )                                                                                                            // | || [B.1] RB_25     ||
    }                                                                                                                // | || [B.1] RB_E      ||
}                                                                                                                    // | || [B.1] FN_RBE    ||
/**
 * Writes paired `structural_rulers.{toml,tablet}` & `language_policies.{toml,tablet}` into `dir`.
 *
 * When `diverge_tablet` is `true`, `structural_rulers.tablet` intentionally drifts (`96 != 100`)
 * so callers can verify `[E-RULE-0603 | Tryte5 251/0xFB TrapParityCrc]`.
 */                                                                                                                  // | || [B.1] DOC_WP    ||
pub fn write_minimal_rule_pair(dir: &TempDirGuard, diverge_tablet: bool) {                                           // | || [B.1] FN_WP     ||
    let lang_toml = concat!(                                                                                         // | || [B.1] WP_M0     ||
        "# BLOCK 1:\n# BLOCK 2:\n[omni_policy]\n",                                                                   // | || [B.1] WP_M1     ||
        "forbid_shebang = true\n",                                                                                   // | || [B.1] WP_M2     ||
        "# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",                                                                      // | || [B.1] WP_M3     ||
    );                                                                                                               // | || [B.1] WP_ME     ||
    let lang_tab = concat!(                                                                                          // | || [B.1] WP_T0     ||
        "BLOCK 1:\nBLOCK 2:\n",                                                                                      // | || [B.1] WP_T1     ||
        "| | forbid_shebang        : true                                           |\n",                            // | || [B.1] WP_T2     ||
        "BLOCK 3:\nBLOCK 4:\nBLOCK 5:\n",                                                                            // | || [B.1] WP_T3     ||
    );                                                                                                               // | || [B.1] WP_TE     ||
    let _ = dir.write("structural_rulers.toml", sample_minimal_rulers_toml().as_bytes());                            // | || [B.1] WP_W1     ||
    let _ = dir.write(                                                                                               // | || [B.1] WP_W2A    ||
        "structural_rulers.tablet",                                                                                  // | || [B.1] WP_W2B    ||
        sample_minimal_rulers_tablet(diverge_tablet).as_bytes(),                                                     // | || [B.1] WP_W2C    ||
    );                                                                                                               // | || [B.1] WP_W2E    ||
    let _ = dir.write("language_policies.toml", lang_toml.as_bytes());                                               // | || [B.1] WP_W3     ||
    let _ = dir.write("language_policies.tablet", lang_tab.as_bytes());                                              // | || [B.1] WP_W4     ||
}                                                                                                                    // | || [B.1] FN_WPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Stage-1 Clean Water Filter Baseline Screens (Rungs 1..4) | Z=0 STAGE1_SCREENS ]-------------+ || [B.2] SCREENS   ||
// || | DOC: WHAT - Runs fast Stage-1 functional baseline screens for `error`, `common`, `core`, and `rules`.           | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets Tier-2 unit suites confirm coarse functional clarity first via `can_advance_filter_stage`.     | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Evaluates each rung's Proof Sheet + coded fault probe into a 16B `CleanWaterFilterReceipt`.         | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Rung 1..4 Stage-1 Functional Screen Functions ([MIN/REQ]) ]---------------------------------------- | || [B.2.1] SCR_FNS ||
// || | - - [ Group B.2.1.a: Error, Common, Core & Rules Stage-1 Clean Water Receipts ] - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * Runs the Stage-1 Clean Water Filter baseline screen for Rung 1 (`src/error/`).
 *
 * Verifies `error_proof_sheet(ERROR_FULL_MASK)` plus canonical code validity (`I-SEAL-0001` &
 * `E-CORE-0203`), emitting a `tier_rank = 1` [`CleanWaterFilterReceipt`].
 */                                                                                                                  // | || [B.2] DOC_SE    ||
#[must_use]                                                                                                          // | || [B.2] MU_SE     ||
pub fn screen_stage1_error_baseline() -> CleanWaterFilterReceipt {                                                   // | || [B.2] FN_SE     ||
    let ps = error_proof_sheet(ERROR_FULL_MASK);                                                                     // | || [B.2] SE_PS     ||
    let s1 = if ps.earned_baton != 0 && ps.validity == 1 { 1 } else { -1 };                                          // | || [B.2] SE_S1     ||
    let s2 = if DIAG_DAR_EMPTY_HINT.is_valid() && DIAG_DAR_EMPTY_HINT.subcode == 203 {                               // | || [B.2] SE_S2A    ||
        1                                                                                                            // | || [B.2] SE_S2B    ||
    } else {                                                                                                         // | || [B.2] SE_S2C    ||
        -1                                                                                                           // | || [B.2] SE_S2D    ||
    };                                                                                                               // | || [B.2] SE_S2E    ||
    let s3 = if DIAG_BUILD_MODA_PROCEED.is_valid() { 1 } else { -1 };                                                // | || [B.2] SE_S3     ||
    let s4 = if ps.t4_verdict >= 0 { 1 } else { -1 };                                                                // | || [B.2] SE_S4     ||
    super::assertions::make_filter_receipt(                                                                          // | || [B.2] SE_R0     ||
        FILTER_TIER_FUNCTIONAL,                                                                                      // | || [B.2] SE_R1     ||
        ERROR_FULL_MASK as u16,                                                                                      // | || [B.2] SE_R2     ||
        2,                                                                                                           // | || [B.2] SE_R3     ||
        ERROR_CRATE_BATON_RUNG1,                                                                                     // | || [B.2] SE_R4     ||
        s1,                                                                                                          // | || [B.2] SE_R5     ||
        s2,                                                                                                          // | || [B.2] SE_R6     ||
        s3,                                                                                                          // | || [B.2] SE_R7     ||
        s4,                                                                                                          // | || [B.2] SE_R8     ||
    )                                                                                                                // | || [B.2] SE_RE     ||
}                                                                                                                    // | || [B.2] FN_SEE    ||
/**
 * Runs the Stage-1 Clean Water Filter baseline screen for Rung 2 (`src/common/`).
 *
 * Verifies `common_proof_sheet(COMMON_FULL_MASK)` and live ASCII scanner polarity on clean vs.
 * non-ASCII payloads, emitting a `tier_rank = 1` [`CleanWaterFilterReceipt`].
 */                                                                                                                  // | || [B.2] DOC_SC    ||
#[must_use]                                                                                                          // | || [B.2] MU_SC     ||
pub fn screen_stage1_common_baseline() -> CleanWaterFilterReceipt {                                                  // | || [B.2] FN_SC     ||
    let ps = common_proof_sheet(COMMON_FULL_MASK);                                                                   // | || [B.2] SC_PS     ||
    let s1 = if find_non_ascii(sample_clean_rust().as_bytes()).is_none() { 1 } else { -1 };                          // | || [B.2] SC_S1     ||
    let s2 = if find_non_ascii(sample_non_ascii_bytes()).is_some() { 1 } else { -1 };                                // | || [B.2] SC_S2     ||
    let s3 = if ps.validity == 1 && ps.criteria_mask == 0x000F { 1 } else { -1 };                                    // | || [B.2] SC_S3     ||
    let s4 = if ps.earned_baton != 0 && ps.t4_verdict >= 0 { 1 } else { -1 };                                        // | || [B.2] SC_S4     ||
    super::assertions::make_filter_receipt(                                                                          // | || [B.2] SC_R0     ||
        FILTER_TIER_FUNCTIONAL,                                                                                      // | || [B.2] SC_R1     ||
        COMMON_FULL_MASK as u16,                                                                                     // | || [B.2] SC_R2     ||
        2,                                                                                                           // | || [B.2] SC_R3     ||
        COMMON_CRATE_BATON_RUNG2,                                                                                    // | || [B.2] SC_R4     ||
        s1,                                                                                                          // | || [B.2] SC_R5     ||
        s2,                                                                                                          // | || [B.2] SC_R6     ||
        s3,                                                                                                          // | || [B.2] SC_R7     ||
        s4,                                                                                                          // | || [B.2] SC_R8     ||
    )                                                                                                                // | || [B.2] SC_RE     ||
}                                                                                                                    // | || [B.2] FN_SCE    ||
/**
 * Runs the Stage-1 Clean Water Filter baseline screen for Rung 3 (`src/core.rs`).
 *
 * Verifies `core_proof_sheet(true)`, clean hygiene `+1:PROCEED`, and coded `DIAG_CORE_NON_ASCII`
 * (`E-CORE-1001`) detection, emitting a `tier_rank = 1` [`CleanWaterFilterReceipt`].
 */                                                                                                                  // | || [B.2] DOC_SK    ||
#[must_use]                                                                                                          // | || [B.2] MU_SK     ||
pub fn screen_stage1_core_baseline() -> CleanWaterFilterReceipt {                                                    // | || [B.2] FN_SK     ||
    let ps = core_proof_sheet(true);                                                                                 // | || [B.2] SK_PS     ||
    let mut clean_rep = CheckReport::default();                                                                      // | || [B.2] SK_CR     ||
    let _ = audit_common_hygiene(                                                                                    // | || [B.2] SK_C0     ||
        Path::new("stage1_clean.rs"),                                                                                // | || [B.2] SK_C1     ||
        sample_clean_rust().as_bytes(),                                                                              // | || [B.2] SK_C2     ||
        true,                                                                                                        // | || [B.2] SK_C3     ||
        &mut clean_rep,                                                                                              // | || [B.2] SK_C4     ||
    );                                                                                                               // | || [B.2] SK_CE     ||
    let mut bad_rep = CheckReport::default();                                                                        // | || [B.2] SK_BR     ||
    let _ = audit_common_hygiene(                                                                                    // | || [B.2] SK_B0     ||
        Path::new("stage1_non_ascii.rs"),                                                                            // | || [B.2] SK_B1     ||
        sample_non_ascii_bytes(),                                                                                    // | || [B.2] SK_B2     ||
        true,                                                                                                        // | || [B.2] SK_B3     ||
        &mut bad_rep,                                                                                                // | || [B.2] SK_B4     ||
    );                                                                                                               // | || [B.2] SK_BE     ||
    let s1 = if clean_rep.verdict() == T4Verdict::Proceed { 1 } else { -1 };                                         // | || [B.2] SK_S1     ||
    let s2 = if bad_rep.has_diag_code(DIAG_CORE_NON_ASCII) { 1 } else { -1 };                                        // | || [B.2] SK_S2     ||
    let s3 = if ps.validity == 1 && ps.criteria_mask == 0x000F { 1 } else { -1 };                                    // | || [B.2] SK_S3     ||
    let s4 = if ps.earned_baton != 0 && ps.t4_verdict >= 0 { 1 } else { -1 };                                        // | || [B.2] SK_S4     ||
    super::assertions::make_filter_receipt(                                                                          // | || [B.2] SK_R0     ||
        FILTER_TIER_FUNCTIONAL,                                                                                      // | || [B.2] SK_R1     ||
        0x0001,                                                                                                      // | || [B.2] SK_R2     ||
        2,                                                                                                           // | || [B.2] SK_R3     ||
        CORE_BATON_RUNG3,                                                                                            // | || [B.2] SK_R4     ||
        s1,                                                                                                          // | || [B.2] SK_R5     ||
        s2,                                                                                                          // | || [B.2] SK_R6     ||
        s3,                                                                                                          // | || [B.2] SK_R7     ||
        s4,                                                                                                          // | || [B.2] SK_R8     ||
    )                                                                                                                // | || [B.2] SK_RE     ||
}                                                                                                                    // | || [B.2] FN_SKE    ||
/**
 * Runs the Stage-1 Clean Water Filter baseline screen for Rung 4 (`src/rules/`).
 *
 * Verifies `rules_proof_sheet(RULES_FULL_MASK)`, builtin Rev 5 defaults, and coded missing-dir
 * `DIAG_RULE_PARITY_IO_MISSING` (`E-RULE-0601`), emitting a `tier_rank = 1` receipt.
 */                                                                                                                  // | || [B.2] DOC_SR    ||
#[must_use]                                                                                                          // | || [B.2] MU_SR     ||
pub fn screen_stage1_rules_baseline() -> CleanWaterFilterReceipt {                                                   // | || [B.2] FN_SR     ||
    let ps = rules_proof_sheet(RULES_FULL_MASK);                                                                     // | || [B.2] SR_PS     ||
    let builtin = RuleSet::builtin_rev5();                                                                           // | || [B.2] SR_BL     ||
    let mut miss_rep = CheckReport::default();                                                                       // | || [B.2] SR_MR     ||
    let _ = load_ruleset_from_dir(Path::new("__missing_stage1_rules_dir__"), &mut miss_rep);                         // | || [B.2] SR_LD     ||
    let s1 = if builtin.banner_cols == 80 && builtin.max_line_cols == 100 { 1 } else { -1 };                         // | || [B.2] SR_S1     ||
    let s2 = if miss_rep.has_diag_code(DIAG_RULE_PARITY_IO_MISSING) { 1 } else { -1 };                               // | || [B.2] SR_S2     ||
    let s3 = if ps.validity == 1 && ps.criteria_mask == 0x000F { 1 } else { -1 };                                    // | || [B.2] SR_S3     ||
    let s4 = if ps.earned_baton != 0 && ps.t4_verdict >= 0 { 1 } else { -1 };                                        // | || [B.2] SR_S4     ||
    super::assertions::make_filter_receipt(                                                                          // | || [B.2] SR_R0     ||
        FILTER_TIER_FUNCTIONAL,                                                                                      // | || [B.2] SR_R1     ||
        RULES_FULL_MASK as u16,                                                                                      // | || [B.2] SR_R2     ||
        2,                                                                                                           // | || [B.2] SR_R3     ||
        RULES_CRATE_BATON_RUNG4,                                                                                     // | || [B.2] SR_R4     ||
        s1,                                                                                                          // | || [B.2] SR_R5     ||
        s2,                                                                                                          // | || [B.2] SR_R6     ||
        s3,                                                                                                          // | || [B.2] SR_R7     ||
        s4,                                                                                                          // | || [B.2] SR_R8     ||
    )                                                                                                                // | || [B.2] SR_RE     ||
}                                                                                                                    // | || [B.2] FN_SRE    ||
/**
 * Runs the Stage-1 Clean Water Filter baseline screen for Rung 5 (`src/scripture/`).
 *
 * Verifies `scripture_proof_sheet(SCRIPTURE_FULL_MASK)`, 66-book canon, cube origin, `0xFF`
 * sentinel pre-lock, and Mode B `0:AWAIT` seam honesty, emitting a `tier_rank = 1` receipt.
 */                                                                                                                  // | || [B.2] DOC_SS    ||
#[must_use]                                                                                                          // | || [B.2] MU_SS     ||
pub fn screen_stage1_scripture_baseline() -> CleanWaterFilterReceipt {                                               // | || [B.2] FN_SS     ||
    let ps = scripture_proof_sheet(SCRIPTURE_FULL_MASK);                                                             // | || [B.2] SS_PS     ||
    let c1 = coord_from_ordinal(1);                                                                                  // | || [B.2] SS_C1     ||
    let s1 = if CANON_TOTAL_BOOKS == 66 && c1.high == 0 && c1.low == 0 { 1 } else { -1 };                            // | || [B.2] SS_S1     ||
    let seam_b = eval_cipher_seam_status(Some(CipherAvailability::ModeBPublicOnly));                                 // | || [B.2] SS_SB     ||
    let s2 = if prelock_sentinel_for_trite(255).is_some() && seam_b == CipherSeamStatus::Await {                     // | || [B.2] SS_S2A    ||
        1                                                                                                            // | || [B.2] SS_S2B    ||
    } else {                                                                                                         // | || [B.2] SS_S2C    ||
        -1                                                                                                           // | || [B.2] SS_S2D    ||
    };                                                                                                               // | || [B.2] SS_S2E    ||
    let s3 = if ps.validity == 1 && ps.criteria_mask == 0x000F { 1 } else { -1 };                                    // | || [B.2] SS_S3     ||
    let s4 = if ps.earned_baton != 0 && ps.t4_verdict >= 0 { 1 } else { -1 };                                        // | || [B.2] SS_S4     ||
    super::assertions::make_filter_receipt(                                                                          // | || [B.2] SS_R0     ||
        FILTER_TIER_FUNCTIONAL,                                                                                      // | || [B.2] SS_R1     ||
        SCRIPTURE_FULL_MASK as u16,                                                                                  // | || [B.2] SS_R2     ||
        40,                                                                                                          // | || [B.2] SS_R3     ||
        SCRIPTURE_CRATE_BATON_RUNG5,                                                                                 // | || [B.2] SS_R4     ||
        s1,                                                                                                          // | || [B.2] SS_R5     ||
        s2,                                                                                                          // | || [B.2] SS_R6     ||
        s3,                                                                                                          // | || [B.2] SS_R7     ||
        s4,                                                                                                          // | || [B.2] SS_R8     ||
    )                                                                                                                // | || [B.2] SS_RE     ||
}                                                                                                                    // | || [B.2] FN_SSE    ||
/**
 * Runs the Stage-1 Clean Water Filter baseline screen for Rung 6 (`src/auditors/framework/`).
 *
 * Verifies `framework_proof_sheet(FRAMEWORK_FULL_MASK)`, `Shell`/`Json`/`Jsonc` kind routing,
 * and canonical framework error presets (`DIAG_META_EMPTY_TAG` & `DIAG_FRWK_HUB_EMPTY`).
 */                                                                                                                  // | || [B.2] DOC_SF    ||
#[must_use]                                                                                                          // | || [B.2] MU_SF     ||
pub fn screen_stage1_framework_baseline() -> CleanWaterFilterReceipt {                                               // | || [B.2] FN_SF     ||
    let ps = framework_proof_sheet(FRAMEWORK_FULL_MASK);                                                             // | || [B.2] SF_PS     ||
    let kinds_ok = detect_framework_file_kind(Path::new("run.sh")) == MetadataFileKind::Shell                        // | || [B.2] SF_K0     ||
        && detect_framework_file_kind(Path::new("cfg.json")) == MetadataFileKind::Json                               // | || [B.2] SF_K1     ||
        && detect_framework_file_kind(Path::new("cfg.jsonc")) == MetadataFileKind::Jsonc;                            // | || [B.2] SF_K2     ||
    let s1 = if kinds_ok { 1 } else { -1 };                                                                          // | || [B.2] SF_S1     ||
    let s2 = if DIAG_META_EMPTY_TAG.is_valid() && DIAG_FRWK_HUB_EMPTY.is_valid() { 1 } else { -1 };                  // | || [B.2] SF_S2     ||
    let s3 = if ps.validity == 1 && ps.criteria_mask == 0x000F { 1 } else { -1 };                                    // | || [B.2] SF_S3     ||
    let s4 = if ps.earned_baton != 0 && ps.t4_verdict >= 0 { 1 } else { -1 };                                        // | || [B.2] SF_S4     ||
    super::assertions::make_filter_receipt(                                                                          // | || [B.2] SF_R0     ||
        FILTER_TIER_FUNCTIONAL,                                                                                      // | || [B.2] SF_R1     ||
        FRAMEWORK_FULL_MASK as u16,                                                                                  // | || [B.2] SF_R2     ||
        30,                                                                                                          // | || [B.2] SF_R3     ||
        FRAMEWORK_BATON_BIT,                                                                                         // | || [B.2] SF_R4     ||
        s1,                                                                                                          // | || [B.2] SF_R5     ||
        s2,                                                                                                          // | || [B.2] SF_R6     ||
        s3,                                                                                                          // | || [B.2] SF_R7     ||
        s4,                                                                                                          // | || [B.2] SF_R8     ||
    )                                                                                                                // | || [B.2] SF_RE     ||
}                                                                                                                    // | || [B.2] FN_SFE    ||
/**
 * Runs the Stage-2 Clean Water Filter baseline screen for Rung 1 (`src/error/`).
 *
 * Gates on `screen_stage1_error_baseline()` and proves corrupted Tryte5 `242` withholds baton.
 */                                                                                                                  // | || [B.2] DOC_S2E   ||
#[must_use]                                                                                                          // | || [B.2] MU_S2E    ||
pub fn screen_stage2_error_baseline() -> CleanWaterFilterReceipt {                                                   // | || [B.2] FN_S2E    ||
    let prev = screen_stage1_error_baseline();                                                                       // | || [B.2] S2E_PR    ||
    let s1 = if can_advance_filter_stage(&prev, FILTER_TIER_UNIT) { 1 } else { -1 };                                 // | || [B.2] S2E_S1    ||
    let bad = OmniDiagCode {                                                                                         // | || [B.2] S2E_B0    ||
        level: DiagLevel::Error,                                                                                     // | || [B.2] S2E_B1    ||
        domain: DiagDomain::Core,                                                                                    // | || [B.2] S2E_B2    ||
        subcode: 101,                                                                                                // | || [B.2] S2E_B3    ||
        tryte5_trunk: 242,                                                                                           // | || [B.2] S2E_B4    ||
    };                                                                                                               // | || [B.2] S2E_BE    ||
    let bps = codes_proof_sheet(Some(&bad));                                                                         // | || [B.2] S2E_BP    ||
    let s2 = if bps.earned_baton == 0 && bps.escalation_code == 101 { 1 } else { -1 };                               // | || [B.2] S2E_S2    ||
    let ps = error_proof_sheet(ERROR_FULL_MASK);                                                                     // | || [B.2] S2E_PS    ||
    let s3 = if ps.validity == 1 && ps.criteria_mask == 0x000F { 1 } else { -1 };                                    // | || [B.2] S2E_S3    ||
    let s4 = if ps.earned_baton != 0 && ps.t4_verdict >= 0 { 1 } else { -1 };                                        // | || [B.2] S2E_S4    ||
    super::assertions::make_filter_receipt(                                                                          // | || [B.2] S2E_R0    ||
        FILTER_TIER_UNIT,                                                                                            // | || [B.2] S2E_R1    ||
        ERROR_FULL_MASK as u16,                                                                                      // | || [B.2] S2E_R2    ||
        4,                                                                                                           // | || [B.2] S2E_R3    ||
        ERROR_CRATE_BATON_RUNG1,                                                                                     // | || [B.2] S2E_R4    ||
        s1,                                                                                                          // | || [B.2] S2E_R5    ||
        s2,                                                                                                          // | || [B.2] S2E_R6    ||
        s3,                                                                                                          // | || [B.2] S2E_R7    ||
        s4,                                                                                                          // | || [B.2] S2E_R8    ||
    )                                                                                                                // | || [B.2] S2E_RE    ||
}                                                                                                                    // | || [B.2] FN_S2EE   ||
/**
 * Runs the Stage-2 Clean Water Filter baseline screen for Rung 2 (`src/common/`).
 *
 * Gates on `screen_stage1_common_baseline()` and verifies Option A vault + contract tokens.
 */                                                                                                                  // | || [B.2] DOC_S2C   ||
#[must_use]                                                                                                          // | || [B.2] MU_S2C    ||
pub fn screen_stage2_common_baseline() -> CleanWaterFilterReceipt {                                                  // | || [B.2] FN_S2C    ||
    let prev = screen_stage1_common_baseline();                                                                      // | || [B.2] S2C_PR    ||
    let s1 = if can_advance_filter_stage(&prev, FILTER_TIER_UNIT) { 1 } else { -1 };                                 // | || [B.2] S2C_S1    ||
    let vps = vault_proof_sheet(None, SOVEREIGN_VAULT_COLS);                                                         // | || [B.2] S2C_VP    ||
    let s2 = if vps.earned_baton != 0 && vps.validity == 1 { 1 } else { -1 };                                        // | || [B.2] S2C_S2    ||
    let kvs = parse_contract_kv_tokens("class=rust_body.unit_test | no_leak=true");                                  // | || [B.2] S2C_KV    ||
    let s3 = if kvs.as_ref().is_some_and(|p| p.len() == 2) { 1 } else { -1 };                                        // | || [B.2] S2C_S3    ||
    let ps = common_proof_sheet(COMMON_FULL_MASK);                                                                   // | || [B.2] S2C_PS    ||
    let s4 = if ps.earned_baton != 0 && ps.t4_verdict >= 0 { 1 } else { -1 };                                        // | || [B.2] S2C_S4    ||
    super::assertions::make_filter_receipt(                                                                          // | || [B.2] S2C_R0    ||
        FILTER_TIER_UNIT,                                                                                            // | || [B.2] S2C_R1    ||
        COMMON_FULL_MASK as u16,                                                                                     // | || [B.2] S2C_R2    ||
        4,                                                                                                           // | || [B.2] S2C_R3    ||
        COMMON_CRATE_BATON_RUNG2,                                                                                    // | || [B.2] S2C_R4    ||
        s1,                                                                                                          // | || [B.2] S2C_R5    ||
        s2,                                                                                                          // | || [B.2] S2C_R6    ||
        s3,                                                                                                          // | || [B.2] S2C_R7    ||
        s4,                                                                                                          // | || [B.2] S2C_R8    ||
    )                                                                                                                // | || [B.2] S2C_RE    ||
}                                                                                                                    // | || [B.2] FN_S2CE   ||
/**
 * Runs the Stage-2 Clean Water Filter baseline screen for Rung 3 (`src/core.rs`).
 *
 * Gates on `screen_stage1_core_baseline()` and verifies `BlockUnit` vs `WholeFile` CRLF trap.
 */                                                                                                                  // | || [B.2] DOC_S2K   ||
#[must_use]                                                                                                          // | || [B.2] MU_S2K    ||
pub fn screen_stage2_core_baseline() -> CleanWaterFilterReceipt {                                                    // | || [B.2] FN_S2K    ||
    let prev = screen_stage1_core_baseline();                                                                        // | || [B.2] S2K_PR    ||
    let s1 = if can_advance_filter_stage(&prev, FILTER_TIER_UNIT) { 1 } else { -1 };                                 // | || [B.2] S2K_S1    ||
    let mut rep = CheckReport::default();                                                                            // | || [B.2] S2K_RP    ||
    let rulers = DefaultHygieneRulers;                                                                               // | || [B.2] S2K_RL    ||
    let _ = audit_common_hygiene_scoped(                                                                             // | || [B.2] S2K_A0    ||
        Path::new("stage2_crlf.rs"),                                                                                 // | || [B.2] S2K_A1    ||
        sample_crlf_bytes(),                                                                                         // | || [B.2] S2K_A2    ||
        true,                                                                                                        // | || [B.2] S2K_A3    ||
        &rulers,                                                                                                     // | || [B.2] S2K_A4    ||
        AuditScope::WholeFile,                                                                                       // | || [B.2] S2K_A5    ||
        &mut rep,                                                                                                    // | || [B.2] S2K_A6    ||
    );                                                                                                               // | || [B.2] S2K_AE    ||
    let s2 = if rep.has_diag_code(DIAG_CORE_CRLF_LINE_ENDING) { 1 } else { -1 };                                     // | || [B.2] S2K_S2    ||
    let s3 = if ScopeMode::parse("block") == Ok(ScopeMode::Block) { 1 } else { -1 };                                 // | || [B.2] S2K_S3    ||
    let ps = core_proof_sheet(true);                                                                                 // | || [B.2] S2K_PS    ||
    let s4 = if ps.earned_baton != 0 && ps.t4_verdict >= 0 { 1 } else { -1 };                                        // | || [B.2] S2K_S4    ||
    super::assertions::make_filter_receipt(                                                                          // | || [B.2] S2K_R0    ||
        FILTER_TIER_UNIT,                                                                                            // | || [B.2] S2K_R1    ||
        0x0001,                                                                                                      // | || [B.2] S2K_R2    ||
        4,                                                                                                           // | || [B.2] S2K_R3    ||
        CORE_BATON_RUNG3,                                                                                            // | || [B.2] S2K_R4    ||
        s1,                                                                                                          // | || [B.2] S2K_R5    ||
        s2,                                                                                                          // | || [B.2] S2K_R6    ||
        s3,                                                                                                          // | || [B.2] S2K_R7    ||
        s4,                                                                                                          // | || [B.2] S2K_R8    ||
    )                                                                                                                // | || [B.2] S2K_RE    ||
}                                                                                                                    // | || [B.2] FN_S2KE   ||
/**
 * Runs the Stage-2 Clean Water Filter baseline screen for Rung 4 (`src/rules/`).
 *
 * Gates on `screen_stage1_rules_baseline()` and verifies `.toml`/`.tablet` ruler skew polarity.
 */                                                                                                                  // | || [B.2] DOC_S2R   ||
#[must_use]                                                                                                          // | || [B.2] MU_S2R    ||
pub fn screen_stage2_rules_baseline() -> CleanWaterFilterReceipt {                                                   // | || [B.2] FN_S2R    ||
    let prev = screen_stage1_rules_baseline();                                                                       // | || [B.2] S2R_PR    ||
    let s1 = if can_advance_filter_stage(&prev, FILTER_TIER_UNIT) { 1 } else { -1 };                                 // | || [B.2] S2R_S1    ||
    let mut r_tm = RuleSet::builtin_rev5();                                                                          // | || [B.2] S2R_TM    ||
    let mut r_tb = RuleSet::builtin_rev5();                                                                          // | || [B.2] S2R_TB    ||
    let ok_tm = parse_structural_rulers_toml(sample_minimal_rulers_toml().as_bytes(), &mut r_tm);                    // | || [B.2] S2R_PT    ||
    let ok_tb =                                                                                                      // | || [B.2] S2R_PB0   ||
        parse_structural_rulers_tablet(sample_minimal_rulers_tablet(true).as_bytes(), &mut r_tb);                    // | || [B.2] S2R_PB1   ||
    let s2 = if ok_tm.is_ok() && ok_tb.is_ok() && r_tm.max_line_cols != r_tb.max_line_cols {                         // | || [B.2] S2R_S2A   ||
        1                                                                                                            // | || [B.2] S2R_S2B   ||
    } else {                                                                                                         // | || [B.2] S2R_S2C   ||
        -1                                                                                                           // | || [B.2] S2R_S2D   ||
    };                                                                                                               // | || [B.2] S2R_S2E   ||
    let ps = rules_proof_sheet(RULES_FULL_MASK);                                                                     // | || [B.2] S2R_PS    ||
    let s3 = if ps.validity == 1 && ps.criteria_mask == 0x000F { 1 } else { -1 };                                    // | || [B.2] S2R_S3    ||
    let s4 = if ps.earned_baton != 0 && ps.t4_verdict >= 0 { 1 } else { -1 };                                        // | || [B.2] S2R_S4    ||
    super::assertions::make_filter_receipt(                                                                          // | || [B.2] S2R_R0    ||
        FILTER_TIER_UNIT,                                                                                            // | || [B.2] S2R_R1    ||
        RULES_FULL_MASK as u16,                                                                                      // | || [B.2] S2R_R2    ||
        4,                                                                                                           // | || [B.2] S2R_R3    ||
        RULES_CRATE_BATON_RUNG4,                                                                                     // | || [B.2] S2R_R4    ||
        s1,                                                                                                          // | || [B.2] S2R_R5    ||
        s2,                                                                                                          // | || [B.2] S2R_R6    ||
        s3,                                                                                                          // | || [B.2] S2R_R7    ||
        s4,                                                                                                          // | || [B.2] S2R_R8    ||
    )                                                                                                                // | || [B.2] S2R_RE    ||
}                                                                                                                    // | || [B.2] FN_S2RE   ||
/**
 * Runs the Stage-2 Clean Water Filter baseline screen for Rung 5 (`src/scripture/`).
 *
 * Gates on `screen_stage1_scripture_baseline()` and verifies V2 seal syntax polarity + seam.
 */                                                                                                                  // | || [B.2] DOC_S2S   ||
#[must_use]                                                                                                          // | || [B.2] MU_S2S    ||
pub fn screen_stage2_scripture_baseline() -> CleanWaterFilterReceipt {                                               // | || [B.2] FN_S2S    ||
    let prev = screen_stage1_scripture_baseline();                                                                   // | || [B.2] S2S_PR    ||
    let s1 = if can_advance_filter_stage(&prev, FILTER_TIER_UNIT) { 1 } else { -1 };                                 // | || [B.2] S2S_S1    ||
    let good_v2 = format!("OMNI-SEAL-V2:O:{}:{}", "a".repeat(24), "b".repeat(48));                                   // | || [B.2] S2S_V2    ||
    let s2 = if is_valid_v2_seal_syntax(&good_v2) && !is_valid_v2_seal_syntax("BAD-TOKEN") {                         // | || [B.2] S2S_S2A   ||
        1                                                                                                            // | || [B.2] S2S_S2B   ||
    } else {                                                                                                         // | || [B.2] S2S_S2C   ||
        -1                                                                                                           // | || [B.2] S2S_S2D   ||
    };                                                                                                               // | || [B.2] S2S_S2E   ||
    let ps = scripture_proof_sheet(SCRIPTURE_FULL_MASK);                                                             // | || [B.2] S2S_PS    ||
    let s3 = if ps.validity == 1 && ps.criteria_mask == 0x000F { 1 } else { -1 };                                    // | || [B.2] S2S_S3    ||
    let s4 = if ps.earned_baton != 0 && ps.t4_verdict >= 0 { 1 } else { -1 };                                        // | || [B.2] S2S_S4    ||
    super::assertions::make_filter_receipt(                                                                          // | || [B.2] S2S_R0    ||
        FILTER_TIER_UNIT,                                                                                            // | || [B.2] S2S_R1    ||
        SCRIPTURE_FULL_MASK as u16,                                                                                  // | || [B.2] S2S_R2    ||
        8,                                                                                                           // | || [B.2] S2S_R3    ||
        SCRIPTURE_CRATE_BATON_RUNG5,                                                                                 // | || [B.2] S2S_R4    ||
        s1,                                                                                                          // | || [B.2] S2S_R5    ||
        s2,                                                                                                          // | || [B.2] S2S_R6    ||
        s3,                                                                                                          // | || [B.2] S2S_R7    ||
        s4,                                                                                                          // | || [B.2] S2S_R8    ||
    )                                                                                                                // | || [B.2] S2S_RE    ||
}                                                                                                                    // | || [B.2] FN_S2SE   ||
/**
 * Runs the Stage-2 Clean Water Filter baseline screen for Rung 6 (`src/auditors/framework/`).
 *
 * Gates on `screen_stage1_framework_baseline()` and verifies clean unframed `Generic` `.gitignore`
 * passes with `0` errors alongside `framework_proof_sheet(FRAMEWORK_FULL_MASK)`.
 */                                                                                                                  // | || [B.2] DOC_S2F   ||
#[must_use]                                                                                                          // | || [B.2] MU_S2F    ||
pub fn screen_stage2_framework_baseline() -> CleanWaterFilterReceipt {                                               // | || [B.2] FN_S2F    ||
    let prev = screen_stage1_framework_baseline();                                                                   // | || [B.2] S2F_PR    ||
    let s1 = if can_advance_filter_stage(&prev, FILTER_TIER_UNIT) { 1 } else { -1 };                                 // | || [B.2] S2F_S1    ||
    let rules = RuleSet::builtin_rev5();                                                                             // | || [B.2] S2F_RL    ||
    let mut rep = CheckReport::default();                                                                            // | || [B.2] S2F_RP    ||
    let ev = evaluate_framework_content_with_rules(                                                                  // | || [B.2] S2F_E0    ||
        Path::new(".gitignore"),                                                                                     // | || [B.2] S2F_E1    ||
        "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\ntarget/\n# BLOCK 4:\n# BLOCK 5:\n",                                     // | || [B.2] S2F_E2    ||
        MetadataFileKind::Generic,                                                                                   // | || [B.2] S2F_E2K   ||
        &rules,                                                                                                      // | || [B.2] S2F_E3    ||
        &mut rep,                                                                                                    // | || [B.2] S2F_E4    ||
    );                                                                                                               // | || [B.2] S2F_EE    ||
    let s2 = if ev.is_passing() && rep.verdict() == T4Verdict::Proceed { 1 } else { -1 };                            // | || [B.2] S2F_S2    ||
    let ps = framework_proof_sheet(FRAMEWORK_FULL_MASK);                                                             // | || [B.2] S2F_PS    ||
    let s3 = if ps.validity == 1 && ps.criteria_mask == 0x000F { 1 } else { -1 };                                    // | || [B.2] S2F_S3    ||
    let s4 = if ps.earned_baton != 0 && ps.t4_verdict >= 0 { 1 } else { -1 };                                        // | || [B.2] S2F_S4    ||
    super::assertions::make_filter_receipt(                                                                          // | || [B.2] S2F_R0    ||
        FILTER_TIER_UNIT,                                                                                            // | || [B.2] S2F_R1    ||
        FRAMEWORK_FULL_MASK as u16,                                                                                  // | || [B.2] S2F_R2    ||
        6,                                                                                                           // | || [B.2] S2F_R3    ||
        FRAMEWORK_BATON_BIT,                                                                                         // | || [B.2] S2F_R4    ||
        s1,                                                                                                          // | || [B.2] S2F_R5    ||
        s2,                                                                                                          // | || [B.2] S2F_R6    ||
        s3,                                                                                                          // | || [B.2] S2F_R7    ||
        s4,                                                                                                          // | || [B.2] S2F_R8    ||
    )                                                                                                                // | || [B.2] S2F_RE    ||
}                                                                                                                    // | || [B.2] FN_S2FE   ||
/**
 * Runs the Stage-3 Clean Water Filter baseline screen for Rung 1 (`error <-> core`).
 *
 * Gates on `screen_stage2_error_baseline()` and verifies `DarRepairTicket -> CheckReport`.
 */                                                                                                                  // | || [B.2] DOC_S3E   ||
#[must_use]                                                                                                          // | || [B.2] MU_S3E    ||
pub fn screen_stage3_error_baseline() -> CleanWaterFilterReceipt {                                                   // | || [B.2] FN_S3E    ||
    let prev = screen_stage2_error_baseline();                                                                       // | || [B.2] S3E_PR    ||
    let s1 = if can_advance_filter_stage(&prev, FILTER_TIER_INTEGRATED) { 1 } else { -1 };                           // | || [B.2] S3E_S1    ||
    let mut rep = CheckReport::default();                                                                            // | || [B.2] S3E_RP    ||
    let tkt = DarRepairTicket::new(                                                                                  // | || [B.2] S3E_T0    ||
        DIAG_CORE_NON_ASCII,                                                                                         // | || [B.2] S3E_T1    ||
        DiagCoord::at_line(3),                                                                                       // | || [B.2] S3E_T2    ||
        DarRepairTier::Tier1Mechanical,                                                                              // | || [B.2] S3E_T3    ||
        "Strip non-ASCII byte",                                                                                      // | || [B.2] S3E_T4    ||
        None,                                                                                                        // | || [B.2] S3E_T5    ||
    );                                                                                                               // | || [B.2] S3E_TE    ||
    rep.push_dar_issue(Path::new("s3.rs"), Some(3), Severity::Error, tkt, "non-ascii");                              // | || [B.2] S3E_PD    ||
    let s2 = if rep.has_diag_code(DIAG_CORE_NON_ASCII)                                                               // | || [B.2] S3E_S2A   ||
        && rep.first_dar_ticket(DIAG_CORE_NON_ASCII).is_some()                                                       // | || [B.2] S3E_S2B   ||
    {                                                                                                                // | || [B.2] S3E_S2C   ||
        1                                                                                                            // | || [B.2] S3E_S2D   ||
    } else {                                                                                                         // | || [B.2] S3E_S2E   ||
        -1                                                                                                           // | || [B.2] S3E_S2F   ||
    };                                                                                                               // | || [B.2] S3E_S2    ||
    let s3 = if rep.verdict() == T4Verdict::Rollback { 1 } else { -1 };                                              // | || [B.2] S3E_S3    ||
    let s4 = if prev.earned_baton != 0 { 1 } else { -1 };                                                            // | || [B.2] S3E_S4    ||
    super::assertions::make_filter_receipt(                                                                          // | || [B.2] S3E_R0    ||
        FILTER_TIER_INTEGRATED,                                                                                      // | || [B.2] S3E_R1    ||
        ERROR_FULL_MASK as u16,                                                                                      // | || [B.2] S3E_R2    ||
        4,                                                                                                           // | || [B.2] S3E_R3    ||
        ERROR_CRATE_BATON_RUNG1,                                                                                     // | || [B.2] S3E_R4    ||
        s1,                                                                                                          // | || [B.2] S3E_R5    ||
        s2,                                                                                                          // | || [B.2] S3E_R6    ||
        s3,                                                                                                          // | || [B.2] S3E_R7    ||
        s4,                                                                                                          // | || [B.2] S3E_R8    ||
    )                                                                                                                // | || [B.2] S3E_RE    ||
}                                                                                                                    // | || [B.2] FN_S3EE   ||
/**
 * Runs the Stage-3 Clean Water Filter baseline screen for Rung 2 (`common/` pipeline).
 *
 * Gates on `screen_stage2_common_baseline()` and chains `ascii + vault + contracts`.
 */                                                                                                                  // | || [B.2] DOC_S3C   ||
#[must_use]                                                                                                          // | || [B.2] MU_S3C    ||
pub fn screen_stage3_common_baseline() -> CleanWaterFilterReceipt {                                                  // | || [B.2] FN_S3C    ||
    let prev = screen_stage2_common_baseline();                                                                      // | || [B.2] S3C_PR    ||
    let s1 = if can_advance_filter_stage(&prev, FILTER_TIER_INTEGRATED) { 1 } else { -1 };                           // | || [B.2] S3C_S1    ||
    let s2 = if find_non_ascii(sample_clean_rust().as_bytes()).is_none() { 1 } else { -1 };                          // | || [B.2] S3C_S2    ||
    let kvs = parse_contract_kv_tokens("archetype=rust_metadata.unit_test | seal=V2");                               // | || [B.2] S3C_KV    ||
    let s3 = if kvs.as_ref().is_some_and(|p| p.len() == 2) { 1 } else { -1 };                                        // | || [B.2] S3C_S3    ||
    let s4 = if prev.earned_baton != 0 { 1 } else { -1 };                                                            // | || [B.2] S3C_S4    ||
    super::assertions::make_filter_receipt(                                                                          // | || [B.2] S3C_R0    ||
        FILTER_TIER_INTEGRATED,                                                                                      // | || [B.2] S3C_R1    ||
        COMMON_FULL_MASK as u16,                                                                                     // | || [B.2] S3C_R2    ||
        4,                                                                                                           // | || [B.2] S3C_R3    ||
        COMMON_CRATE_BATON_RUNG2,                                                                                    // | || [B.2] S3C_R4    ||
        s1,                                                                                                          // | || [B.2] S3C_R5    ||
        s2,                                                                                                          // | || [B.2] S3C_R6    ||
        s3,                                                                                                          // | || [B.2] S3C_R7    ||
        s4,                                                                                                          // | || [B.2] S3C_R8    ||
    )                                                                                                                // | || [B.2] S3C_RE    ||
}                                                                                                                    // | || [B.2] FN_S3CE   ||
/**
 * Runs the Stage-3 Clean Water Filter baseline screen for Rung 3 (`rules -> core`).
 *
 * Gates on `screen_stage2_core_baseline()` and runs `RuleSet::builtin_rev5()` into `core`.
 */                                                                                                                  // | || [B.2] DOC_S3K   ||
#[must_use]                                                                                                          // | || [B.2] MU_S3K    ||
pub fn screen_stage3_core_baseline() -> CleanWaterFilterReceipt {                                                    // | || [B.2] FN_S3K    ||
    let prev = screen_stage2_core_baseline();                                                                        // | || [B.2] S3K_PR    ||
    let s1 = if can_advance_filter_stage(&prev, FILTER_TIER_INTEGRATED) { 1 } else { -1 };                           // | || [B.2] S3K_S1    ||
    let rs = RuleSet::builtin_rev5();                                                                                // | || [B.2] S3K_RS    ||
    let mut rep = CheckReport::default();                                                                            // | || [B.2] S3K_RP    ||
    let _ = audit_common_hygiene_scoped(                                                                             // | || [B.2] S3K_A0    ||
        Path::new("s3_clean.rs"),                                                                                    // | || [B.2] S3K_A1    ||
        sample_clean_rust().as_bytes(),                                                                              // | || [B.2] S3K_A2    ||
        true,                                                                                                        // | || [B.2] S3K_A3    ||
        &rs,                                                                                                         // | || [B.2] S3K_A4    ||
        AuditScope::WholeFile,                                                                                       // | || [B.2] S3K_A5    ||
        &mut rep,                                                                                                    // | || [B.2] S3K_A6    ||
    );                                                                                                               // | || [B.2] S3K_AE    ||
    let s2 = if rep.verdict() == T4Verdict::Proceed { 1 } else { -1 };                                               // | || [B.2] S3K_S2    ||
    let s3 = if rs.max_line_cols == 100 && rs.banner_cols == 80 { 1 } else { -1 };                                   // | || [B.2] S3K_S3    ||
    let s4 = if prev.earned_baton != 0 { 1 } else { -1 };                                                            // | || [B.2] S3K_S4    ||
    super::assertions::make_filter_receipt(                                                                          // | || [B.2] S3K_R0    ||
        FILTER_TIER_INTEGRATED,                                                                                      // | || [B.2] S3K_R1    ||
        0x0001,                                                                                                      // | || [B.2] S3K_R2    ||
        4,                                                                                                           // | || [B.2] S3K_R3    ||
        CORE_BATON_RUNG3,                                                                                            // | || [B.2] S3K_R4    ||
        s1,                                                                                                          // | || [B.2] S3K_R5    ||
        s2,                                                                                                          // | || [B.2] S3K_R6    ||
        s3,                                                                                                          // | || [B.2] S3K_R7    ||
        s4,                                                                                                          // | || [B.2] S3K_R8    ||
    )                                                                                                                // | || [B.2] S3K_RE    ||
}                                                                                                                    // | || [B.2] FN_S3KE   ||
/**
 * Runs the Stage-3 Clean Water Filter baseline screen for Rung 4 (`toml <-> tablet` parity).
 *
 * Gates on `screen_stage2_rules_baseline()` and confirms matching `.toml`/`.tablet` parse equal.
 */                                                                                                                  // | || [B.2] DOC_S3R   ||
#[must_use]                                                                                                          // | || [B.2] MU_S3R    ||
pub fn screen_stage3_rules_baseline() -> CleanWaterFilterReceipt {                                                   // | || [B.2] FN_S3R    ||
    let prev = screen_stage2_rules_baseline();                                                                       // | || [B.2] S3R_PR    ||
    let s1 = if can_advance_filter_stage(&prev, FILTER_TIER_INTEGRATED) { 1 } else { -1 };                           // | || [B.2] S3R_S1    ||
    let mut r_tm = RuleSet::builtin_rev5();                                                                          // | || [B.2] S3R_TM    ||
    let mut r_tb = RuleSet::builtin_rev5();                                                                          // | || [B.2] S3R_TB    ||
    let ok_tm = parse_structural_rulers_toml(sample_minimal_rulers_toml().as_bytes(), &mut r_tm);                    // | || [B.2] S3R_PT    ||
    let ok_tb =                                                                                                      // | || [B.2] S3R_PB0   ||
        parse_structural_rulers_tablet(sample_minimal_rulers_tablet(false).as_bytes(), &mut r_tb);                   // | || [B.2] S3R_PB1   ||
    let s2 = if ok_tm.is_ok() && ok_tb.is_ok() && r_tm.max_line_cols == r_tb.max_line_cols {                         // | || [B.2] S3R_S2A   ||
        1                                                                                                            // | || [B.2] S3R_S2B   ||
    } else {                                                                                                         // | || [B.2] S3R_S2C   ||
        -1                                                                                                           // | || [B.2] S3R_S2D   ||
    };                                                                                                               // | || [B.2] S3R_S2E   ||
    let s3 = if r_tm.banner_cols == 80 && r_tb.banner_cols == 80 { 1 } else { -1 };                                  // | || [B.2] S3R_S3    ||
    let s4 = if prev.earned_baton != 0 { 1 } else { -1 };                                                            // | || [B.2] S3R_S4    ||
    super::assertions::make_filter_receipt(                                                                          // | || [B.2] S3R_R0    ||
        FILTER_TIER_INTEGRATED,                                                                                      // | || [B.2] S3R_R1    ||
        RULES_FULL_MASK as u16,                                                                                      // | || [B.2] S3R_R2    ||
        4,                                                                                                           // | || [B.2] S3R_R3    ||
        RULES_CRATE_BATON_RUNG4,                                                                                     // | || [B.2] S3R_R4    ||
        s1,                                                                                                          // | || [B.2] S3R_R5    ||
        s2,                                                                                                          // | || [B.2] S3R_R6    ||
        s3,                                                                                                          // | || [B.2] S3R_R7    ||
        s4,                                                                                                          // | || [B.2] S3R_R8    ||
    )                                                                                                                // | || [B.2] S3R_RE    ||
}                                                                                                                    // | || [B.2] FN_S3RE   ||
/**
 * Runs the Stage-3 Clean Water Filter baseline screen for Rung 5 (`canon -> cube -> ledger`).
 *
 * Gates on `screen_stage2_scripture_baseline()` and parses an empty ledger TOML cleanly.
 */                                                                                                                  // | || [B.2] DOC_S3S   ||
#[must_use]                                                                                                          // | || [B.2] MU_S3S    ||
pub fn screen_stage3_scripture_baseline() -> CleanWaterFilterReceipt {                                               // | || [B.2] FN_S3S    ||
    let prev = screen_stage2_scripture_baseline();                                                                   // | || [B.2] S3S_PR    ||
    let s1 = if can_advance_filter_stage(&prev, FILTER_TIER_INTEGRATED) { 1 } else { -1 };                           // | || [B.2] S3S_S1    ||
    let entries = parse_ledger_toml_entries(b"# empty ledger\n");                                                    // | || [B.2] S3S_LD    ||
    let s2 = if entries.as_ref().is_ok_and(Vec::is_empty) { 1 } else { -1 };                                         // | || [B.2] S3S_S2    ||
    let c1 = coord_from_ordinal(1);                                                                                  // | || [B.2] S3S_C1    ||
    let s3 = if CANON_TOTAL_BOOKS == 66 && c1.high == 0 && c1.low == 0 { 1 } else { -1 };                            // | || [B.2] S3S_S3    ||
    let s4 = if prev.earned_baton != 0 { 1 } else { -1 };                                                            // | || [B.2] S3S_S4    ||
    super::assertions::make_filter_receipt(                                                                          // | || [B.2] S3S_R0    ||
        FILTER_TIER_INTEGRATED,                                                                                      // | || [B.2] S3S_R1    ||
        SCRIPTURE_FULL_MASK as u16,                                                                                  // | || [B.2] S3S_R2    ||
        8,                                                                                                           // | || [B.2] S3S_R3    ||
        SCRIPTURE_CRATE_BATON_RUNG5,                                                                                 // | || [B.2] S3S_R4    ||
        s1,                                                                                                          // | || [B.2] S3S_R5    ||
        s2,                                                                                                          // | || [B.2] S3S_R6    ||
        s3,                                                                                                          // | || [B.2] S3S_R7    ||
        s4,                                                                                                          // | || [B.2] S3S_R8    ||
    )                                                                                                                // | || [B.2] S3S_RE    ||
}                                                                                                                    // | || [B.2] FN_S3SE   ||
/**
 * Runs the Stage-3 Clean Water Filter baseline screen for Rung 6 (`framework -> DAR log`).
 *
 * Gates on `screen_stage2_framework_baseline()` and chains illegal JSON comment rejection into
 * `StructuredLogRecord::from_dar_ticket` + `format_ascii_with_hint()`.
 */                                                                                                                  // | || [B.2] DOC_S3F   ||
#[must_use]                                                                                                          // | || [B.2] MU_S3F    ||
pub fn screen_stage3_framework_baseline() -> CleanWaterFilterReceipt {                                               // | || [B.2] FN_S3F    ||
    let prev = screen_stage2_framework_baseline();                                                                   // | || [B.2] S3F_PR    ||
    let s1 = if can_advance_filter_stage(&prev, FILTER_TIER_INTEGRATED) { 1 } else { -1 };                           // | || [B.2] S3F_S1    ||
    let rules = RuleSet::builtin_rev5();                                                                             // | || [B.2] S3F_RL    ||
    let mut rep = CheckReport::default();                                                                            // | || [B.2] S3F_RP    ||
    let bad = "{\n  // illegal comment in pure json\n  \"a\": 1\n}\n";                                               // | || [B.2] S3F_BD    ||
    let _ = evaluate_framework_content_with_rules(                                                                   // | || [B.2] S3F_EV0   ||
        Path::new("bad.json"), bad, MetadataFileKind::Json, &rules, &mut rep,                                        // | || [B.2] S3F_EV1   ||
    );                                                                                                               // | || [B.2] S3F_EV    ||
    let has_dar = rep                                                                                                // | || [B.2] S3F_D0    ||
        .issues                                                                                                      // | || [B.2] S3F_D1    ||
        .iter()                                                                                                      // | || [B.2] S3F_D2    ||
        .filter_map(|i| i.dar_ticket.clone())                                                                        // | || [B.2] S3F_D3    ||
        .any(|t| {                                                                                                   // | || [B.2] S3F_D4    ||
            let rec = StructuredLogRecord::from_dar_ticket(DiagLevel::Error, "bad.json", "json", t);                 // | || [B.2] S3F_D5    ||
            rec.format_ascii_with_hint().contains("[DAR ")                                                           // | || [B.2] S3F_D6    ||
        });                                                                                                          // | || [B.2] S3F_DE    ||
    let s2 = if rep.verdict() == T4Verdict::Rollback && has_dar { 1 } else { -1 };                                   // | || [B.2] S3F_S2    ||
    let s3 = if prev.domain_mask == FRAMEWORK_FULL_MASK as u16 { 1 } else { -1 };                                    // | || [B.2] S3F_S3    ||
    let s4 = if prev.earned_baton != 0 { 1 } else { -1 };                                                            // | || [B.2] S3F_S4    ||
    super::assertions::make_filter_receipt(                                                                          // | || [B.2] S3F_R0    ||
        FILTER_TIER_INTEGRATED,                                                                                      // | || [B.2] S3F_R1    ||
        FRAMEWORK_FULL_MASK as u16,                                                                                  // | || [B.2] S3F_R2    ||
        10,                                                                                                          // | || [B.2] S3F_R3    ||
        FRAMEWORK_BATON_BIT,                                                                                         // | || [B.2] S3F_R4    ||
        s1,                                                                                                          // | || [B.2] S3F_R5    ||
        s2,                                                                                                          // | || [B.2] S3F_R6    ||
        s3,                                                                                                          // | || [B.2] S3F_R7    ||
        s4,                                                                                                          // | || [B.2] S3F_R8    ||
    )                                                                                                                // | || [B.2] S3F_RE    ||
}                                                                                                                    // | || [B.2] FN_S3FE   ||
/**
 * Runs the Stage-1 Clean Water Filter baseline screen for Rung 7 (`auditors::languages`).
 *
 * # Returns
 * Fixed 16-byte Stage-1 [`CleanWaterFilterReceipt`] (`domain_mask = 0x0003`, `80` coded links,
 * `earned_baton = LANGUAGES_WING_MASK == 0x0300`) gating Tier-2 unit language isolation.
 *
 * # Panics & Invariants
 * Pure in-memory probe with zero disk mutation; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0801 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Withholds `0x0300` if hub proof drifts.
 */                                                                                                                  // | || [B.2] DOC_S1L   ||
#[must_use]                                                                                                          // | || [B.2] MU_S1L    ||
pub fn screen_stage1_languages_baseline() -> CleanWaterFilterReceipt {                                               // | || [B.2] FN_S1L    ||
    let ok_ps = languages_hub_proof_sheet(LANGUAGES_WING_MASK);                                                      // | || [B.2] S1L_OK    ||
    let bad_ps = languages_hub_proof_sheet(0);                                                                       // | || [B.2] S1L_BD    ||
    let s1 = if ok_ps.validity == 1 && ok_ps.t4_verdict == 1 && ok_ps.earned_baton != 0 {                            // | || [B.2] S1L_S1A   ||
        1                                                                                                            // | || [B.2] S1L_S1B   ||
    } else {                                                                                                         // | || [B.2] S1L_S1C   ||
        -1                                                                                                           // | || [B.2] S1L_S1D   ||
    };                                                                                                               // | || [B.2] S1L_S1    ||
    let s2 = if bad_ps.earned_baton == 0 && bad_ps.t4_verdict == -2 { 1 } else { -1 };                               // | || [B.2] S1L_S2    ||
    let s3 = if DIAG_LANG_C_FORBIDDEN_CONSTRUCT.is_valid()                                                           // | || [B.2] S1L_S3A   ||
        && DIAG_OMNI_TABLET_WALL_OR_BLANK.is_valid()                                                                 // | || [B.2] S1L_S3A2  ||
    {                                                                                                                // | || [B.2] S1L_S3A3  ||
        1                                                                                                            // | || [B.2] S1L_S3B   ||
    } else {                                                                                                         // | || [B.2] S1L_S3C   ||
        -1                                                                                                           // | || [B.2] S1L_S3D   ||
    };                                                                                                               // | || [B.2] S1L_S3    ||
    let s4 = if ok_ps.criteria_mask == 0x000F { 1 } else { -1 };                                                     // | || [B.2] S1L_S4    ||
    super::assertions::make_filter_receipt(                                                                          // | || [B.2] S1L_R0    ||
        FILTER_TIER_FUNCTIONAL,                                                                                      // | || [B.2] S1L_R1    ||
        0x0003,                                                                                                      // | || [B.2] S1L_R2    ||
        80,                                                                                                          // | || [B.2] S1L_R3    ||
        LANGUAGES_WING_MASK,                                                                                         // | || [B.2] S1L_R4    ||
        s1,                                                                                                          // | || [B.2] S1L_R5    ||
        s2,                                                                                                          // | || [B.2] S1L_R6    ||
        s3,                                                                                                          // | || [B.2] S1L_R7    ||
        s4,                                                                                                          // | || [B.2] S1L_R8    ||
    )                                                                                                                // | || [B.2] S1L_RE    ||
}                                                                                                                    // | || [B.2] FN_S1LE   ||
/**
 * Runs the Stage-2 Clean Water Filter baseline screen for Rung 7 (`auditors::languages`).
 *
 * # Returns
 * Fixed 16-byte Stage-2 [`CleanWaterFilterReceipt`] (`domain_mask = 0x0003`, `17` links,
 * `earned_baton = LANGUAGES_WING_MASK == 0x0300`) gating Tier-3 integrated language pipelines.
 *
 * # Panics & Invariants
 * Gates strictly on `screen_stage1_languages_baseline()` advancing to `FILTER_TIER_UNIT`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0102]` / `[E-OMNI-0401]`: Probes live C and `.tablet` isolation paths cleanly.
 */                                                                                                                  // | || [B.2] DOC_S2L   ||
#[must_use]                                                                                                          // | || [B.2] MU_S2L    ||
pub fn screen_stage2_languages_baseline() -> CleanWaterFilterReceipt {                                               // | || [B.2] FN_S2L    ||
    let prev = screen_stage1_languages_baseline();                                                                   // | || [B.2] S2L_PR    ||
    let s1 = if can_advance_filter_stage(&prev, FILTER_TIER_UNIT) { 1 } else { -1 };                                 // | || [B.2] S2L_S1    ||
    let rules = RuleSet::builtin_rev5();                                                                             // | || [B.2] S2L_RL    ||
    let mut rc = CheckReport::default();                                                                             // | || [B.2] S2L_RC    ||
    let bad_c = concat!(                                                                                             // | || [B.2] S2L_BC0   ||
        "/* BLOCK 1:\nBLOCK 2:\nBLOCK 3:\n*/\nvoid* p = malloc(8);\n",                                               // | || [B.2] S2L_BC1   ||
        "/* BLOCK 4:\nBLOCK 5: */\n",                                                                                // | || [B.2] S2L_BC2   ||
    );                                                                                                               // | || [B.2] S2L_BC    ||
    audit_c_content_with_rules(                                                                                      // | || [B.2] S2L_AC    ||
        Path::new("include/bedrock/s2_bad.h"), bad_c.as_bytes(), &rules, &mut rc,                                    // | || [B.2] S2L_AC2   ||
    );                                                                                                               // | || [B.2] S2L_AC3   ||
    let s2 = if rc.has_diag_code(DIAG_LANG_C_FORBIDDEN_CONSTRUCT) { 1 } else { -1 };                                 // | || [B.2] S2L_S2    ||
    let mut rt = CheckReport::default();                                                                             // | || [B.2] S2L_RT    ||
    audit_tablet_content_with_rules(Path::new("s2_bad.tablet"), b"broken\n", &rules, &mut rt);                       // | || [B.2] S2L_AT    ||
    let s3 = if rt.has_diag_code(DIAG_OMNI_TABLET_WALL_OR_BLANK) { 1 } else { -1 };                                  // | || [B.2] S2L_S3    ||
    let s4 = if prev.earned_baton == LANGUAGES_WING_MASK { 1 } else { -1 };                                          // | || [B.2] S2L_S4    ||
    super::assertions::make_filter_receipt(                                                                          // | || [B.2] S2L_R0    ||
        FILTER_TIER_UNIT,                                                                                            // | || [B.2] S2L_R1    ||
        0x0003,                                                                                                      // | || [B.2] S2L_R2    ||
        17,                                                                                                          // | || [B.2] S2L_R3    ||
        LANGUAGES_WING_MASK,                                                                                         // | || [B.2] S2L_R4    ||
        s1,                                                                                                          // | || [B.2] S2L_R5    ||
        s2,                                                                                                          // | || [B.2] S2L_R6    ||
        s3,                                                                                                          // | || [B.2] S2L_R7    ||
        s4,                                                                                                          // | || [B.2] S2L_R8    ||
    )                                                                                                                // | || [B.2] S2L_RE    ||
}                                                                                                                    // | || [B.2] FN_S2LE   ||
/**
 * Runs the Stage-3 Clean Water Filter baseline screen for Rung 7 (`languages -> DAR log`).
 *
 * # Returns
 * Fixed 16-byte Stage-3 [`CleanWaterFilterReceipt`] (`domain_mask = 0x0003`, `16` links,
 * `earned_baton = LANGUAGES_WING_MASK == 0x0300`) gating Tier-4 system language checks.
 *
 * # Panics & Invariants
 * Chains both `DIAG_LANG_C_FORBIDDEN_CONSTRUCT` and `DIAG_OMNI_TABLET_WALL_OR_BLANK` DAR
 * tickets through `StructuredLogRecord::from_dar_ticket`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0102]` & `[E-OMNI-0401]`: Formatted with `[DAR ` hints across both language wings.
 */                                                                                                                  // | || [B.2] DOC_S3L   ||
#[must_use]                                                                                                          // | || [B.2] MU_S3L    ||
pub fn screen_stage3_languages_baseline() -> CleanWaterFilterReceipt {                                               // | || [B.2] FN_S3L    ||
    let prev = screen_stage2_languages_baseline();                                                                   // | || [B.2] S3L_PR    ||
    let s1 = if can_advance_filter_stage(&prev, FILTER_TIER_INTEGRATED) { 1 } else { -1 };                           // | || [B.2] S3L_S1    ||
    let rules = RuleSet::builtin_rev5();                                                                             // | || [B.2] S3L_RL    ||
    let mut rc = CheckReport::default();                                                                             // | || [B.2] S3L_RC    ||
    let bad_c = concat!(                                                                                             // | || [B.2] S3L_BC0   ||
        "/* BLOCK 1:\nBLOCK 2:\nBLOCK 3:\n*/\nvoid* p = malloc(8);\n",                                               // | || [B.2] S3L_BC1   ||
        "/* BLOCK 4:\nBLOCK 5: */\n",                                                                                // | || [B.2] S3L_BC2   ||
    );                                                                                                               // | || [B.2] S3L_BC    ||
    audit_c_content_with_rules(                                                                                      // | || [B.2] S3L_AC    ||
        Path::new("include/bedrock/s3_bad.h"), bad_c.as_bytes(), &rules, &mut rc,                                    // | || [B.2] S3L_AC2   ||
    );                                                                                                               // | || [B.2] S3L_AC3   ||
    let c_dar = if rc.has_diag_code(DIAG_LANG_C_FORBIDDEN_CONSTRUCT) {                                               // | || [B.2] S3L_CD0   ||
        let tk = omnicheck::error::DarRepairTicket::for_framework_room(                                              // | || [B.2] S3L_CD1   ||
            DIAG_LANG_C_FORBIDDEN_CONSTRUCT, 3, "B.1", Some(1), Some(0),                                             // | || [B.2] S3L_CD2   ||
            omnicheck::error::DarRepairTier::Tier2Semantic, "zero heap",                                             // | || [B.2] S3L_CD3   ||
        );                                                                                                           // | || [B.2] S3L_CD3B  ||
        let r = StructuredLogRecord::from_dar_ticket(DiagLevel::Error, "s3_bad.h", "c", tk);                         // | || [B.2] S3L_CD3E  ||
        r.format_ascii_with_hint().contains("[DAR ")                                                                 // | || [B.2] S3L_CD4   ||
    } else {                                                                                                         // | || [B.2] S3L_CD5   ||
        false                                                                                                        // | || [B.2] S3L_CD6   ||
    };                                                                                                               // | || [B.2] S3L_CDE   ||
    let mut rt = CheckReport::default();                                                                             // | || [B.2] S3L_RT    ||
    audit_tablet_content_with_rules(Path::new("s3_bad.tablet"), b"broken\n", &rules, &mut rt);                       // | || [B.2] S3L_AT    ||
    let t_dar = if rt.has_diag_code(DIAG_OMNI_TABLET_WALL_OR_BLANK) {                                                // | || [B.2] S3L_TD0   ||
        let tk = omnicheck::error::DarRepairTicket::for_framework_room(                                              // | || [B.2] S3L_TD1   ||
            DIAG_OMNI_TABLET_WALL_OR_BLANK, 1, "M.1", Some(1), Some(0),                                              // | || [B.2] S3L_TD2   ||
            omnicheck::error::DarRepairTier::Tier2Semantic, "143 cols",                                              // | || [B.2] S3L_TD3   ||
        );                                                                                                           // | || [B.2] S3L_TD3B  ||
        let r = StructuredLogRecord::from_dar_ticket(DiagLevel::Error, "s3_bad.tablet", "tb", tk);                   // | || [B.2] S3L_TD3E  ||
        r.format_ascii_with_hint().contains("[DAR ")                                                                 // | || [B.2] S3L_TD4   ||
    } else {                                                                                                         // | || [B.2] S3L_TD5   ||
        false                                                                                                        // | || [B.2] S3L_TD6   ||
    };                                                                                                               // | || [B.2] S3L_TDE   ||
    let s2 = if c_dar && t_dar { 1 } else { -1 };                                                                    // | || [B.2] S3L_S2    ||
    let s3 = if rc.verdict() == T4Verdict::Rollback                                                                  // | || [B.2] S3L_S3A   ||
        && rt.verdict() == T4Verdict::Rollback                                                                       // | || [B.2] S3L_S3B   ||
    { 1 } else { -1 };                                                                                               // | || [B.2] S3L_S3    ||
    let s4 = if prev.earned_baton == LANGUAGES_WING_MASK { 1 } else { -1 };                                          // | || [B.2] S3L_S4    ||
    super::assertions::make_filter_receipt(                                                                          // | || [B.2] S3L_R0    ||
        FILTER_TIER_INTEGRATED,                                                                                      // | || [B.2] S3L_R1    ||
        0x0003,                                                                                                      // | || [B.2] S3L_R2    ||
        16,                                                                                                          // | || [B.2] S3L_R3    ||
        LANGUAGES_WING_MASK,                                                                                         // | || [B.2] S3L_R4    ||
        s1,                                                                                                          // | || [B.2] S3L_R5    ||
        s2,                                                                                                          // | || [B.2] S3L_R6    ||
        s3,                                                                                                          // | || [B.2] S3L_R7    ||
        s4,                                                                                                          // | || [B.2] S3L_R8    ||
    )                                                                                                                // | || [B.2] S3L_RE    ||
}                                                                                                                    // | || [B.2] FN_S3LE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Deterministic Fixtures Status Evaluator | Z=0 ORACLE ]----------------------------------------+ || [B.3] ORACLE    ||
// || | DOC: WHAT - Runs all 21 Stage-1..3 screens into `FixturesStatus` and maps faults onto `E-AUDT-0031..0033`.      | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 4 self-audit and Block 5 closing probes a non-panicking quad-state readiness verdict.   | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Verifies 7/7 Stage-1, Stage-2, and Stage-3 receipts advance cleanly toward `FILTER_TIER_SYSTEM`.    | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Stage-1..3 Screen Rollup & DAR Code Mapper ([MIN/REQ]) ]------------------------------------------- | || [B.3.1] ORACLE_F||
// || | - - [ Group B.3.1.a: Quad-State Screen Evaluation & Diagnostic Selector ] - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Evaluates all twenty-one Rung `1..7` Stage-1..3 baseline screens into [`FixturesStatus`].
 *
 * # Returns
 * [`FixturesStatus::Proceed`] when all 7 Stage-3 chains advance cleanly, else degraded status.
 *
 * # Diagnostic & DAR Codes
 * - Pin drift -> `Halt` (`[E-AUDT-0033 | Tryte5 243/0xF3 Halt]`)
 * - All 7 Stage-3 chains failed -> `Rollback` (`[E-AUDT-0032 | Tryte5 251/0xFB TrapParityCrc]`)
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub fn eval_fixtures_status() -> FixturesStatus {                                                                    // | || [B.3] FN_EV     ||
    if FIXTURES_REV != 5 || FIXTURES_BATON_BIT != 0x04 || STAGE1_SCREEN_DOMAINS != 7 {                               // | || [B.3] EV_REV    ||
        return FixturesStatus::Halt;                                                                                 // | || [B.3] EV_HALT   ||
    }                                                                                                                // | || [B.3] EV_REVE   ||
    let stage3_screens = [                                                                                           // | || [B.3] EV_S0     ||
        screen_stage3_error_baseline(),                                                                              // | || [B.3] EV_S1     ||
        screen_stage3_common_baseline(),                                                                             // | || [B.3] EV_S2     ||
        screen_stage3_core_baseline(),                                                                               // | || [B.3] EV_S3     ||
        screen_stage3_rules_baseline(),                                                                              // | || [B.3] EV_S4     ||
        screen_stage3_scripture_baseline(),                                                                          // | || [B.3] EV_S5     ||
        screen_stage3_framework_baseline(),                                                                          // | || [B.3] EV_S6     ||
        screen_stage3_languages_baseline(),                                                                          // | || [B.3] EV_S7     ||
    ];                                                                                                               // | || [B.3] EV_SE     ||
    let mut ok_count: u32 = 0;                                                                                       // | || [B.3] EV_C0     ||
    for sc in stage3_screens {                                                                                       // | || [B.3] EV_LP     ||
        if sc.earned_baton != 0                                                                                      // | || [B.3] EV_IF0    ||
            && sc.t4_verdict == 1                                                                                    // | || [B.3] EV_IF1    ||
            && can_advance_filter_stage(&sc, FILTER_TIER_SYSTEM)                                                     // | || [B.3] EV_IF2    ||
        {                                                                                                            // | || [B.3] EV_IF     ||
            ok_count += 1;                                                                                           // | || [B.3] EV_INC    ||
        }                                                                                                            // | || [B.3] EV_IFE    ||
    }                                                                                                                // | || [B.3] EV_LPE    ||
    if ok_count == STAGE1_SCREEN_DOMAINS {                                                                           // | || [B.3] EV_P0     ||
        FixturesStatus::Proceed                                                                                    // ==| || [B.3] EV_P1     ||
    } else if ok_count == 0 {                                                                                        // | || [B.3] EV_R0     ||
        FixturesStatus::Rollback                                                                                     // | || [B.3] EV_R1     ||
    } else {                                                                                                         // | || [B.3] EV_A0     ||
        FixturesStatus::Await                                                                                        // | || [B.3] EV_A1     ||
    }                                                                                                                // | || [B.3] EV_END    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
/**
 * Maps a [`FixturesStatus`] onto its canonical [`OmniDiagCode`] (`E-AUDT-0032` or `0033`).
 */                                                                                                                  // | || [B.3] DOC_DG    ||
#[must_use]                                                                                                          // | || [B.3] MU_DG     ||
pub const fn fixtures_diag_for_status(status: FixturesStatus) -> Option<OmniDiagCode> {                              // | || [B.3] FN_DG     ||
    match status {                                                                                                   // | || [B.3] DG_M      ||
        FixturesStatus::Proceed | FixturesStatus::Await => None,                                                     // | || [B.3] DG_NONE   ||
        FixturesStatus::Rollback => Some(DIAG_TEST_FIXTURE_SCREEN),                                                  // | || [B.3] DG_RB     ||
        FixturesStatus::Halt => Some(DIAG_TEST_FIXTURE_SELF_AUDIT),                                                  // | || [B.3] DG_H      ||
    }                                                                                                                // | || [B.3] DG_ME     ||
}                                                                                                                    // | || [B.3] FN_DGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Keeps ready-made clean/broken test inputs and Stage-1 quick checks in one toolbox.     : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Builds static hygiene & rule-capsule fixtures alongside Rung 1..5 Stage-1        : || [B.4] INTERMED  ||
// ||   :   Clean Water Filter screens returning 16B `CleanWaterFilterReceipt` (`tier_rank = 1`) for Tier-2 units.      : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep, zero-unsafe fixture workbench leaf (`0x04`) grounding         : || [B.4] ENGINE    ||
// ||   :   `functional -> unit` Clean Water Filter continuity directly on live `omnicheck` Proof Sheets & DAR codes.   : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.unit_test | archetype=verification_probe | subsystems=3 | zero_deps=true       : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri                                                : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTRACT++||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Fixtures Leaf QA Bench  | [Z:+1] QA      || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Fixtures Leaf 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]---------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.unit_test : Shared fixtures & Stage-1 screen bench, Triad & Proof Sheet (`unit_tests=0`).  | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 5 compile-time const assertions pinning Rev 5, baton `0x04` & 12B/16B PODs.  | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `fixtures_self_audit` checking clean/fault samples & all 7 Stage-1..3 runs.  | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `fixtures_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP` pointers.     | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Shared Gate : `fixtures_emerge_check` (`#[test]` [OMITTED] to avoid 4-binary duplication). | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable 1x `fixtures_proof_sheet` (16B POD, earned baton `0x04` relay).   | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`archetype=rust_unit_suite`).          | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (partial) | -1:ROLLBACK (E-AUDT-0032) | NULL:HALT (E-AUDT-0033).             | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (5 Compile-Time Fixtures Calipers) | Z=0 CALIBERS ]-------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 5 compile-time calipers for Rev 5, baton `0x04`, 7 Stage-1 domains, codes & 12B/16B PODs.     | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents Stage-1 screen count or fixture diagnostic subcodes from drifting silently at build time.  | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluated at zero runtime cost by `rustc` across all 4 Cargo integration test binaries.             | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Revision, Screen Count, Code & POD Calipers ([MIN/REQ]) ]----------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Five Compile-Time Fixtures Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(                                                                                               // | || [A.1] REV_0     ||
    FIXTURES_REV == 5 && FIXTURES_BATON_BIT == 0x04 && STAGE1_SCREEN_DOMAINS == 7                                    // | || [A.1] REV_1     ||
);                                                                                                                 // ==| || [A.1] REV_PIN   ||
const _: () = assert!(                                                                                               // | || [A.1] COD_0     ||
    DIAG_TEST_FIXTURE_WRITE.is_valid()                                                                               // | || [A.1] COD_1     ||
        && DIAG_TEST_FIXTURE_SCREEN.is_valid()                                                                       // | || [A.1] COD_2     ||
        && DIAG_TEST_FIXTURE_SELF_AUDIT.is_valid()                                                                   // | || [A.1] COD_3     ||
);                                                                                                                 // ==| || [A.1] COD_PIN   ||
const _: () = assert!(core::mem::size_of::<FixturesFlightCard>() == 12);                                           // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<FixturesProofSheet>() == 16);                                           // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (FixturesStatus::Proceed as i8) == 1 && (FixturesStatus::Await as i8) == 0                                       // | || [A.1] T4_POS    ||
        && (FixturesStatus::Rollback as i8) == -1 && (FixturesStatus::Halt as i8) == -2                              // | || [A.1] T4_NEG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Fixtures Self-Audit) | Z=0 RUNTIME PROBE ]----------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Verifies clean/fault static fixtures, minimal rule capsule strings & all 5 Stage-1 screens hold.    | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guards against empty or accidentally valid fault fixtures hiding real regressions downstream.       | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive check consumed by `fixtures_triad_gate` and `fixtures_proof_sheet`.                 | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Static Payload & Stage-1 Screen Self-Audit ([MIN/REQ]) ]------------------------------------------- | || [A.2.1] PROBE   ||
// || | - - [ Group A.2.1.a: Sample Polarity, Rule Strings & Stage-1 Baseline Verification ] - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Executes non-destructive self-audit across static fixtures and Rung 1..5 Stage-1 screens.
 *
 * # Errors
 * Returns `Err("[E-AUDT-0032] ...")` or `Err("[E-AUDT-0033] ...")` on fixture or screen drift.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn fixtures_self_audit() -> Result<(), &'static str> {                                                           // | || [A.2] SELF      ||
    if sample_clean_rust().is_empty()                                                                                // | || [A.2] SA_F0     ||
        || find_non_ascii(sample_non_ascii_bytes()).is_none()                                                        // | || [A.2] SA_F1     ||
        || !sample_crlf_bytes().contains(&b'\r')                                                                     // | || [A.2] SA_F2     ||
        || !sample_minimal_rulers_tablet(true).contains("96")                                                        // | || [A.2] SA_F3     ||
        || !sample_minimal_rulers_tablet(false).contains("100")                                                      // | || [A.2] SA_F4     ||
    {                                                                                                                // | || [A.2] SA_FB     ||
        return Err("[E-AUDT-0033] static fixture payload invariant drifted");                                        // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_FE     ||
    if !matches!(eval_fixtures_status(), FixturesStatus::Proceed)                                                    // | || [A.2] SA_S1     ||
        || fixtures_diag_for_status(FixturesStatus::Rollback) != Some(DIAG_TEST_FIXTURE_SCREEN)                      // | || [A.2] SA_S2     ||
        || fixtures_diag_for_status(FixturesStatus::Halt) != Some(DIAG_TEST_FIXTURE_SELF_AUDIT)                      // | || [A.2] SA_S3     ||
    {                                                                                                                // | || [A.2] SA_SB     ||
        return Err("[E-AUDT-0032] Stage-1 baseline screen or diag mapping drifted");                                 // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_SE     ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `fixtures_triad_gate` (`Catch`/`Throw`/`Tripwire`) and maps 4-Signal Quad + O(1) `DAR_MAP`.    | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) if fixture self-audit drifts before returning Stage-1 rollup status.          | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `fixtures_self_audit()` first, then returns live `eval_fixtures_status()`.                | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Fixtures Signal Triad Gate & DAR Coordinates ([STD]) ]--------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the fixtures Signal Triad gate returning [`FixturesStatus`].
 *
 * # Diagnostic & DAR Codes
 * - Self-audit failure -> `FixturesStatus::Halt` (`[E-AUDT-0033 | Tryte5 243/0xF3 Halt]`)
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] TG_MU     ||
pub fn fixtures_triad_gate() -> FixturesStatus {                                                                     // | || [A.3] TRIAD_FN  ||
    if fixtures_self_audit().is_err() {                                                                              // | || [A.3] GATE_WIRE ||
        return FixturesStatus::Halt;                                                                                 // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    eval_fixtures_status()                                                                                         // ==| || [A.3] EVAL_RET  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Fixtures Workbench Signal Semantics                 | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_pins@R20 | A.2=stage1_screens@R10 | A.3=fixtures_triad_gate@R15 | A.4=emerge_check@R5        | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Shared Helper Emergence Gate (`#[test]` [OMITTED]) | Z=0 SHARED_PROBE ]-----------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Provides non-`#[test]` `fixtures_emerge_check()` confirming Rung 1..5 Stage-1 baton union `0x003E`. | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Placing `#[test]` inside `tests/common/` duplicates runs across all 4 Cargo test binaries.          | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Executed via `fixtures_proof_sheet` and Tier-1/Tier-2 suites while keeping `unit_tests=0` clean.    | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Non-Duplicating Stage-1 Baton Convergence Probe ([STD]) ]------------------------------------------ | || [A.4.1] EMER_FN ||
// || | - - [ Group A.4.1.a: Rung 1..5 Stage-1 Earned Baton Union Check ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.4.1.a   ||
/**
 * Verifies Rung `1..7` Stage-1..3 baseline screens converge to cumulative baton `0x037E`.
 *
 * # Returns
 * `true` when `FIXTURES_SEALED == 1` and all 7 Stage-1, Stage-2, and Stage-3 baseline receipts
 * unite cleanly onto `0x037E`.
 */                                                                                                                  // | || [A.4] DOC_EM    ||
#[must_use]                                                                                                          // | || [A.4] MU_EM     ||
pub fn fixtures_emerge_check() -> bool {                                                                             // | || [A.4] FN_EM     ||
    let u1 = screen_stage1_error_baseline().earned_baton                                                             // | || [A.4] EM_U0     ||
        | screen_stage1_common_baseline().earned_baton                                                               // | || [A.4] EM_U1     ||
        | screen_stage1_core_baseline().earned_baton                                                                 // | || [A.4] EM_U2     ||
        | screen_stage1_rules_baseline().earned_baton                                                                // | || [A.4] EM_U3     ||
        | screen_stage1_scripture_baseline().earned_baton                                                            // | || [A.4] EM_U4     ||
        | screen_stage1_framework_baseline().earned_baton                                                            // | || [A.4] EM_U5     ||
        | screen_stage1_languages_baseline().earned_baton;                                                           // | || [A.4] EM_U6     ||
    let u2 = screen_stage2_error_baseline().earned_baton                                                             // | || [A.4] EM_V0     ||
        | screen_stage2_common_baseline().earned_baton                                                               // | || [A.4] EM_V1     ||
        | screen_stage2_core_baseline().earned_baton                                                                 // | || [A.4] EM_V2     ||
        | screen_stage2_rules_baseline().earned_baton                                                                // | || [A.4] EM_V3     ||
        | screen_stage2_scripture_baseline().earned_baton                                                            // | || [A.4] EM_V4     ||
        | screen_stage2_framework_baseline().earned_baton                                                            // | || [A.4] EM_V5     ||
        | screen_stage2_languages_baseline().earned_baton;                                                           // | || [A.4] EM_V6     ||
    let u3 = screen_stage3_error_baseline().earned_baton                                                             // | || [A.4] EM_W0     ||
        | screen_stage3_common_baseline().earned_baton                                                               // | || [A.4] EM_W1     ||
        | screen_stage3_core_baseline().earned_baton                                                                 // | || [A.4] EM_W2     ||
        | screen_stage3_rules_baseline().earned_baton                                                                // | || [A.4] EM_W3     ||
        | screen_stage3_scripture_baseline().earned_baton                                                            // | || [A.4] EM_W4     ||
        | screen_stage3_framework_baseline().earned_baton                                                            // | || [A.4] EM_W5     ||
        | screen_stage3_languages_baseline().earned_baton;                                                           // | || [A.4] EM_W6     ||
    FIXTURES_SEALED == 1                                                                                             // | || [A.4] EM_R0     ||
        && !FIXTURES_MODULE_ID.is_empty()                                                                            // | || [A.4] EM_R1     ||
        && u1 == 0x037E && u2 == 0x037E && u3 == 0x037E                                                            // ==| || [A.4] EM_RET    ||
}                                                                                                                    // | || [A.4] FN_EME    ||
// || | NOTE (Shared Workbench): `#[test]` is intentionally [OMITTED] in `tests/common/` (`unit_tests=0`).              | || [A.4] OMIT_NOTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Fixtures Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `FixturesProofSheet` evaluating Sec 1..Sec 4 once (`1x`) and releasing `0x04`.      | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `tests/common/mod.rs` collect fixtures & Stage-1 screen readiness in O(1) without duplication. | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `fixtures_flight_card`, `is_fixtures_ready` & `tests/common/mod.rs`.         | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Fixtures Proof Sheet Synthesizer ([STD]) ]------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `fixtures_proof_sheet` & Baton Interlock ] - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates fixtures criteria once (`1x`) and synthesizes a 16-byte [`FixturesProofSheet`].
 *
 * Releases `earned_baton != 0` carrying `FIXTURES_BATON_BIT` (`0x04`) strictly when `validity > 0`
 * and `t4_verdict >= 0`. Withholds `0` and stamps `escalation_code` (`32` or `33`) on any fault.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn fixtures_proof_sheet(live_probe: bool) -> FixturesProofSheet {                                                // | || [A.5] FN_PS     ||
    let sec1: i8 = if FIXTURES_REV == 5 && core::mem::size_of::<FixturesProofSheet>() == 16 {                        // | || [A.5] PS_S1A    ||
        1                                                                                                            // | || [A.5] PS_S1B    ||
    } else {                                                                                                         // | || [A.5] PS_S1C    ||
        -2                                                                                                           // | || [A.5] PS_S1D    ||
    };                                                                                                               // | || [A.5] PS_S1E    ||
    let sec2: i8 = if fixtures_self_audit().is_ok() { 1 } else { -2 };                                               // | || [A.5] PS_S2     ||
    let sec3: i8 = if !live_probe {                                                                                  // | || [A.5] PS_S3A    ||
        FixturesStatus::Rollback as i8                                                                               // | || [A.5] PS_S3B    ||
    } else if sec1 > 0 && sec2 > 0 {                                                                                 // | || [A.5] PS_S3C    ||
        eval_fixtures_status() as i8                                                                                 // | || [A.5] PS_S3D    ||
    } else {                                                                                                         // | || [A.5] PS_S3E    ||
        FixturesStatus::Halt as i8                                                                                   // | || [A.5] PS_S3F    ||
    };                                                                                                               // | || [A.5] PS_S3G    ||
    let sec4: i8 = if sec1 > 0 && sec2 > 0 && sec3 >= 0 && fixtures_emerge_check() {                                 // | || [A.5] PS_S4A    ||
        1                                                                                                            // | || [A.5] PS_S4B    ||
    } else {                                                                                                         // | || [A.5] PS_S4C    ||
        sec3                                                                                                         // | || [A.5] PS_S4D    ||
    };                                                                                                               // | || [A.5] PS_S4E    ||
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
        DIAG_TEST_FIXTURE_SELF_AUDIT.subcode                                                                         // | || [A.5] PS_E3     ||
    } else {                                                                                                         // | || [A.5] PS_E4     ||
        DIAG_TEST_FIXTURE_SCREEN.subcode                                                                             // | || [A.5] PS_E5     ||
    };                                                                                                               // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (FIXTURES_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                   // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    FixturesProofSheet {                                                                                             // | || [A.5] PS_LIT    ||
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
// ||   : For Everyday Builders: Confirms every test sample and Stage-1 quick screen works honestly before suites run.  : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Houses 5 static calipers, `fixtures_self_audit`, Signal Triad, Rung 1..4 `0x001E`: || [A.6] INTERMED  ||
// ||   :   emergence check (`unit_tests=0`) & 16B `fixtures_proof_sheet` cleanly inside Block 4.                       : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep shared fixtures audit bench (`0x04`) certifying Rung 1..4      : || [A.6] ENGINE    ||
// ||   :   Stage-1 Clean Water Filter screens without duplicating `#[test]` cases across 4 Cargo integration binaries. : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.unit_test | archetype=rust_unit_suite | domain=tests | subsystems=3          : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=5 | self_audit=true             : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ unit_tests=0 | live_assertions=true | proof_sheet=true | dar_table=true | dar_cell=true      : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ signal_triad=true | t4_tripwires=true | bounds_checked=true | non_destructive=true           : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=5 | groups=5                : || [A.6] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.unit_test | role=unit_test_suite | AUDIT --> CLOSING) | Z=0 PORT ]---+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Readiness Port  : `fixtures_flight_card`, `is_fixtures_ready` & `fixtures_status`.  | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors  : Live Double-Rail / Tryte5 projectors + 4 safe-stop positions.     | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Leaf Seal       : `FIXTURES_MODULE_ID`, `FIXTURES_SEALED` & Block 4 Proof ref.      | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate     : `can_commit_fixtures`, `commit_fixtures_baton` & contract.        | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd  : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Fixtures Flight Card & Readiness Port (`main()` [OMITTED]) | Z=0 EXEC ]------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Publishes `fixtures_flight_card()`, `is_fixtures_ready()` & `fixtures_status()`.                    | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Shared test helpers delegate execution to Cargo test binaries (`main()` [OMITTED]).                 | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Block 4 `fixtures_proof_sheet(true)` once (`1x`) to build a 12B stack Flight Card.        | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Fixtures Flight Card & Readiness Handshake ([MIN/REQ]) ]------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Fixtures Rollup & Status Port ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Populates a 12-byte stack [`FixturesFlightCard`] from Block 4 [`fixtures_proof_sheet`] (`1x`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn fixtures_flight_card() -> FixturesFlightCard {                                                                // | || [C.1] FN_FC     ||
    let ps = fixtures_proof_sheet(true);                                                                             // | || [C.1] FC_PS     ||
    let baton_bit = if ps.earned_baton != 0 { FIXTURES_BATON_BIT } else { 0 };                                       // | || [C.1] FC_BTN    ||
    let trunk: u8 = if ps.sec2_validate <= 0 || ps.t4_verdict <= -2 {                                                // | || [C.1] FC_T0     ||
        243                                                                                                          // | || [C.1] FC_T1     ||
    } else if ps.t4_verdict == -1 {                                                                                  // | || [C.1] FC_T2     ||
        251                                                                                                          // | || [C.1] FC_T3     ||
    } else if ps.t4_verdict == 0 {                                                                                   // | || [C.1] FC_T4     ||
        245                                                                                                          // | || [C.1] FC_T5     ||
    } else {                                                                                                         // | || [C.1] FC_T6     ||
        246                                                                                                          // | || [C.1] FC_T7     ||
    };                                                                                                               // | || [C.1] FC_TE     ||
    FixturesFlightCard {                                                                                             // | || [C.1] FC_LIT    ||
        static_asserts: 5,                                                                                           // | || [C.1] FC_SA     ||
        baton_bit,                                                                                                   // | || [C.1] FC_BT     ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        tryte5_trunk: trunk,                                                                                         // | || [C.1] FC_TR     ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `fixtures` earns its `0x04` baton via [`fixtures_proof_sheet`] (`1x`).
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_fixtures_ready() -> bool {                                                                                 // | || [C.1] FN_RDY    ||
    fixtures_proof_sheet(true).earned_baton != 0                                                                     // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for lightweight shared-fixtures diagnostics.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn fixtures_status() -> &'static str {                                                                           // | || [C.1] FN_STS    ||
    if is_fixtures_ready() { "READY" } else { "UNAVAILABLE" }                                                        // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || | NOTE (Test Workbench): Custom `fn main()` is intentionally [OMITTED]; Cargo test binaries mount `tests/common`. | || [C.1] OMIT_NOTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects Block 4 fixture verdicts onto 4 safe-stop T4 positions and Double/Triple-Rail traces.      | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Any broken sample payload or failed Stage-1 baseline screen halts cleanly before Tier-2 units run.  | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Non-`+1:PROCEED` exits reverse-walk `Closing <-- Audit <-- Fixtures` to exact `E-AUDT-0031..33`.    | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( All 5 Rung 1..5 Stage-1 screens clear `0x003E`; 0x04 baton commits cleanly )        | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Partial Stage-1 baseline screens resting calmly pending remaining rung closure )    | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Stage-1 screen drift E-AUDT-0032 -> Closing <-- Audit localization cleanly )        | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Corrupted static sample or self-audit E-AUDT-0033 locks fixture helper closed )     | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`FixturesFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` posture label.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_fixtures_rail_label(card: &FixturesFlightCard) -> &'static str {                                // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (FixturesStatus::Halt as i8) {                                        // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (FixturesStatus::Rollback as i8) {                                                    // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (FixturesStatus::Await as i8) {                                                       // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`FixturesFlightCard`] onto its Track 0 aligned Tryte5 sentinel octet (`243..=255`).
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_fixtures_tryte5(card: &FixturesFlightCard) -> u8 {                                              // | || [C.2] FN_PT5    ||
    card.tryte5_trunk                                                                                              // ==| || [C.2] PT5_RET   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Fixtures Leaf Seal & Earned Baton | Z=0 RECORD ]------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `FIXTURES_MODULE_ID` matching Block 1 `@id` and `FIXTURES_SEALED` earned baton (`1`).     | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Allows `tests/common/mod.rs` to verify child seal closure in O(1) at compile time.                  | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Fixtures Identity Constant & Earned Seal ([MIN/REQ]) ]--------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Leaf ID & Seal Constant ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/** Canonical dot-separated leaf identity constant matching Block 1 `@id`. */                                        // | || [C.3] DOC_ID    ||
pub const FIXTURES_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.tests.common.fixtures";                    // | || [C.3] SEAL_ID   ||
/** Earned compile-time seal certifying Block 1..5 closure cleanly (`1`). */                                         // | || [C.3] DOC_SLD   ||
pub const FIXTURES_SEALED: u32 = 1;                                                                                // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Fixtures Commit Gate & @closing_contract | Z=0 COMMIT ]--------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in live `const fn` (`can_commit_fixtures` & `commit_fixtures_baton`).           | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases child baton `0x04` strictly when static payloads and all 5 Stage-1 baseline screens pass.  | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_fixtures` checks 12B POD pins; `commit_fixtures_baton` emits `Ok(0x04)`.                | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Baton Emitter ([STD]) ]---------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate & Child Baton Gate ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release `FIXTURES_BATON_BIT`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_fixtures(card: &FixturesFlightCard) -> bool {                                                // | || [C.4] FN_CAN    ||
    FIXTURES_SEALED == 1                                                                                             // | || [C.4] CAN_SLD   ||
        && !FIXTURES_MODULE_ID.is_empty()                                                                            // | || [C.4] CAN_ID    ||
        && card.static_asserts >= 5                                                                                  // | || [C.4] CAN_SA    ||
        && card.baton_bit == FIXTURES_BATON_BIT                                                                      // | || [C.4] CAN_BT    ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (FixturesStatus::Await as i8)                                                            // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_fixtures`] before releasing `FIXTURES_BATON_BIT` (`0x04`).
 *
 * # Errors
 * Returns `Err(FixturesStatus::Halt)` (`E-AUDT-0033`) or `Err(FixturesStatus::Rollback)` (`0032`).
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_fixtures_baton(card: &FixturesFlightCard) -> Result<u32, FixturesStatus> {                       // | || [C.4] FN_CMT    ||
    if !can_commit_fixtures(card) {                                                                                  // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (FixturesStatus::Halt as i8) {                                    // | || [C.4] CMT_H     ||
            return Err(FixturesStatus::Halt);                                                                        // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        return Err(FixturesStatus::Rollback);                                                                        // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(FIXTURES_BATON_BIT)                                                                                         // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to DAR triage.         | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.unit_test | archetype=rust_test_suite | role=unit_test_suite               | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=test_harness | flight_card=true | readiness_probe=true | module_id=true            | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms every shared test sample and Stage-1 quick screen is ready for every suite.   : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `fixtures_flight_card()`, `is_fixtures_ready()`, `FIXTURES_SEALED`,    : || [C.5] INTERMED  ||
// ||   :   and `commit_fixtures_baton()` cleanly for `tests/common/mod.rs` with zero duplicated `#[test]` runs.        : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Option A fixture leaf (`0x04`, `E-AUDT-0031..0033`) bridging   : || [C.5] ENGINE    ||
// ||   :   Rung 1..5 Stage-1 Clean Water Filter screens directly into Tier-2 unit entry gates (`0x003E` union).        : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : All 5 Stage-1 screens clear 0x003E; 12B card & 0x04 baton commit cleanly.  : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Partial Stage-1 screens hold calmly without faking full baseline parity.   : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Screen drift isolates E-AUDT-0032 via DAR without eroding test assertions. : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken sample or self-audit E-AUDT-0033 locks fixture workbench closed.    : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Mark 9:5 (open:WEB) [C101.8[---++]]                                                      : || [C.5] 3RD_KEY   ||
// ||   :   "Peter answered Jesus, "Rabbi, it is good for us to be here. Let's make three tents: one for you, one for   : || [C.5] 3RD_TXT   ||
// ||   :    Moses, and one for Elijah.""                                                                               : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
