// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Tier-3 Core Integrated Suite (`0x0008`) | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, Tier-3 core pipeline chassis & seams.     | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Integrated-Test Identity ] - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omnicheck/tests/integrated/core/mod.rs                                                 | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.tests.integrated.core                                        | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Verification Floor - Tier-3 Integrated `rules -> core` Hygiene Pipeline (`0x0008`)       | || [M.2] LAYER     ||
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
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Pipeline Seams ([MIN/REQ]) ]-------------------------------- | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Track 7 Verification Floor (`integrated_tests` Stage-3 Core Hygiene Pipeline)           | || [M.4] SYSTEM    ||
// || | @role          Bridge `rules::RuleSet` Into `core::audit_common_hygiene_scoped` & Rollups Into Stage-3 `0x0008` | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Tier-3 Integrated Suite)                          | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(F * L) across scratch multi-file hygiene batches in `WholeFile` & `BlockUnit` scopes           | || [M.5] SCALE     ||
// || | @format        rust_vault_unit_test                                                                             | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 (file) | IDEAL=4 (4-sec suite) | MAX=16B CleanWaterFilterReceipt          | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests class:rust_metadata.unit_test schema_tier:standard                                  | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         tests_int_of: src/rules/ -> src/core.rs | mounted_by: tests/integrated/main.rs | uses: common    | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Gates Sec 1 on Stage-2 Clean Water Filter receipt before testing `RuleSet -> HygieneRulers`.  | || [M.6] INVAR 2   ||
// || |                3. Uses isolated `TempDirGuard` scratch batches with zero repo mutation & zero `#[test]` leaks.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Job 41:17                                                                                      : || [Z:-1] KJV (0)  ||
// ||   :   "They are joined one to another, they stick together, that they cannot be sundered."                        : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Hebrews 3:2                                                                                    : || [Z:-1] WEB (+1) ||
// ||   :   "who was faithful to him who appointed him, as also was Moses in all his house."                            : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C57.54[-+---]] (Job 41:17) | [C123.108[00---]] (Hebrews 3:2) dual-witness coordinates         : || [Z:-1] ANCHOR   ||
// ||   : @principle     RuleSet rulers and core hygiene stick together across WholeFile and BlockUnit without cycles   : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:f77920999873c698730aba1f:2e500158e6a597001e47c4ec6280b1ed1b31f41f5d1fa2da      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Confirms live disk rule limits flow cleanly into core file checks across whole files : || [M.8] HUMAN     ||
// ||   :     and single-block drafts while preserving honest Standard/Minimal/Outdated summaries.                      : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Loads live `validator/rules/` into `RuleSet`, bridges `&dyn HygieneRulers`     : || [M.8] INTERMED  ||
// ||   :     into `audit_common_hygiene_scoped`, checks `DIAG_CORE_*` faults, and emits Stage-3 baton `0x0008`.        : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Tier-3 Clean Water Filter suite proving cycle-free `rules -> core`    : || [M.8] ENGINE    ||
// ||   :     integration, `BlockSummary` quad-state rollup polarity, and `FILTER_TIER_SYSTEM` advancement readiness.   : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.unit_test | modules=10 | tags=24 | seal=V2 | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, integrated-suite ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.  : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Tier-3 Core Integrated Harness    | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Suite Doc | O.2 Imports | O.3 Pins | O.4 Card & Proof | O.5 Model | O.6 Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Tier-3 Core Pipeline Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.unit_test : Tier-3 pipeline bridging `rules::RuleSet` into `core` scoped hygiene.       | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Suite Rustdoc       : Multi-line `/*! ... */` header with `[T/I/E-TEST-0920..0923]`.       | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Crate Public Imports: Curated imports from `common`, `core`, `rules`, and `error`.         | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Vector & Rung Pins  : Rev 5, `0x0008` baton, 4 sections, 4 tests & 6 static asserts.       | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Status, Card & Proof: `IntCoreStatus`, 12B `IntCoreFlightCard` & 16B ProofSheet POD.       | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Suite Multi-Line Rustdoc Header | Z=0 THRESHOLD ]------------------------------------------------------+ || [O.1] SUITE_DOC ||
// || | DOC: WHAT - Documents the Tier-3 `tests/integrated/core/mod.rs` suite and its DAR codes via `/*! ... */`.       | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps cross-rung `rules -> core` hygiene suites self-describing for humans and DAR agents.          | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses Option A multi-line `/*! ... */` docstring window (`<= 100` cols, zero rail pollution).        | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Suite Documentation ([MIN/REQ]) ]------------------------------------------------ | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Tri-Audience Suite Header & Fault Codes ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Tier-3 integrated `rules::RuleSet` -> `core::audit_common_hygiene_scoped` pipeline suite.
 *
 * # Diagnostic & DAR Suite Codes
 * - `[T-TEST-0920 | Tryte5 246/0xF6 Proceed    | +1:PROCEED]`: All 4 core integration proofs ok.
 * - `[I-TEST-0920 | Tryte5 245/0xF5 Await      | 0:AWAIT   ]`: Optional probe resting cleanly.
 * - `[E-TEST-0921 | Tryte5 244/0xF4 Rollback   | -1:ROLLBACK]`: Scoped hygiene or rollup drift.
 * - `[E-TEST-0922 | Tryte5 251/0xFB TrapParity | -1:ROLLBACK]`: Proof Sheet or filter drift.
 * - `[E-TEST-0923 | Tryte5 243/0xF3 Halt       | NULL:HALT ]`: Suite self-audit or caliper halt.
 *
 * # Clean Water Filter Stage-3 Gate
 * Gates Sec 1 on `screen_stage2_core_baseline()` and emits a Stage-3 receipt (`0x0008`) feeding
 * Tier-4 system tests (`FILTER_TIER_SYSTEM`).
 */                                                                                                                  // | || [O.1] DOC_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-Dep Public Crate Import Firewall | Z=0 FIREWALL ]-------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits `std::fs`, `crate::common`, `omnicheck::core::*`, `omnicheck::rules::*` & `error::*`.        | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Bridges live `RuleSet` into `core` scoped hygiene over real `TempDirGuard` multi-file batches.      | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports confined strictly to `O.2.1` with zero leakage into Blocks 3, 4, or 5.       | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Workbench & `rules -> core` Public Bindings ([MIN/REQ]) ]------------------------------------------ | || [O.2.1] TARGET  ||
// || | - - [ Group O.2.1.a: Stage-2 Gate, Guard, Live Rules & Core Scoped Hygiene Imports ] - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use std::fs;                                                                                                         // | || [O.2] USE_FS    ||
use crate::common::{                                                                                                 // | || [O.2] USE_W0    ||
    CleanWaterFilterReceipt, FILTER_TIER_INTEGRATED, FILTER_TIER_SYSTEM, TempDirGuard,                               // | || [O.2] USE_W1    ||
    assert_proof_released, assert_report_has_code, can_advance_filter_stage, make_filter_receipt,                    // | || [O.2] USE_W2    ||
    rules_dir, sample_clean_rust, sample_crlf_bytes, sample_non_ascii_bytes,                                         // | || [O.2] USE_W3    ||
    sample_out_of_order_blocks, screen_stage2_core_baseline,                                                         // | || [O.2] USE_W4    ||
};                                                                                                                   // | || [O.2] USE_WE    ||
use omnicheck::common::COMMON_SEALED;                                                                                // | || [O.2] USE_CM    ||
use omnicheck::core::{                                                                                               // | || [O.2] USE_K0    ||
    AuditScope, AuditTier, BodyTier, CORE_BATON_RUNG3, CORE_SEALED, CheckReport, ClosingTier,                        // | || [O.2] USE_K1    ||
    DIAG_CORE_CRLF_LINE_ENDING, DIAG_CORE_FIVE_BLOCK_ORDER, DIAG_CORE_LINE_OVER_MAX,                                 // | || [O.2] USE_K2    ||
    DIAG_CORE_NON_ASCII, MetadataTier, OpeningTier, T4Verdict,                                                       // | || [O.2] USE_K3    ||
    audit_common_hygiene_scoped, core_proof_sheet, core_self_audit,                                                  // | || [O.2] USE_K4    ||
};                                                                                                                   // | || [O.2] USE_KE    ||
use omnicheck::error::{ERROR_SEALED, Tryte5Trunk};                                                                   // | || [O.2] USE_ER    ||
use omnicheck::rules::{RULES_SEALED, load_ruleset_from_dir};                                                       // ==| || [O.2] USE_RL    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Suite Revision, Baton & Quota Pins | Z=0 PINS ]----------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, Stage-3 core baton `0x0008`, 6 coded links, 4 sections, 4 tests & 6 static asserts.    | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Tier-3 core integration constants aligned with `tests/integrated/main.rs` (`0x003E`).         | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified statically in Block 4 `A.1` before any runtime integration test executes.                  | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Baton & 4-Section Test Quotas ([MIN/REQ]) ]---------------------------------------------- | || [O.3.1] VECTORS ||
// || | - - [ Group O.3.1.a: Tier-3 Core Integrated Suite Constants ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/** Tier-3 `integrated::core` suite ABI revision pin (`Rev 5`). */                                                   // | || [O.3] DOC_REV   ||
pub const INT_CORE_REV: u32 = 5;                                                                                   // ==| || [PIN] REV=5     ||
/** Rung-3 baton bit certified by this Tier-3 integrated suite (`0x0008`). */                                        // | || [O.3] DOC_BTN   ||
pub const INT_CORE_BATON_BIT: u32 = CORE_BATON_RUNG3;                                                              // ==| || [PIN] BTN=0008  ||
/** Coded diagnostic links verified by this Stage-3 core pipeline (`6`). */                                          // | || [O.3] DOC_LNK   ||
pub const INT_CORE_DIAG_LINKS: u16 = 6;                                                                            // ==| || [PIN] LINKS=6   ||
/** Count of canonical ontological sections (`4`). */                                                                // | || [O.3] DOC_SEC   ||
pub const INT_CORE_SECTIONS: u8 = 4;                                                                               // ==| || [PIN] SECS=4    ||
/** Count of live `#[test]` functions hosted in Block 4 `A.4` (`4`). */                                              // | || [O.3] DOC_TST   ||
pub const INT_CORE_TEST_COUNT: u32 = 4;                                                                            // ==| || [PIN] TESTS=4   ||
/** Count of compile-time static calipers pinned in Block 4 `A.1` (`6`). */                                          // | || [O.3] DOC_SA    ||
pub const INT_CORE_STATIC_ASSERTS: u32 = 6;                                                                        // ==| || [PIN] ASSRT=6   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Quad-State Status, 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]-----------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `IntCoreStatus`, 12B `IntCoreFlightCard` & 16B `IntCoreProofSheet` PODs.                    | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Provides uniform stack-only C-ABI telemetry for Tier-3 core pipeline readiness.                     | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(i8)]` enum + `#[repr(C)]` zero-padding PODs pinned statically in Block 4 `A.1`.             | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Integrated Core Status Enum & Proof PODs ([STD]) ]------------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: IntCoreStatus, 12B Flight Card & 16B Proof Sheet ] - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/** Quad-state T4 outcome for the Tier-3 `integrated::core` verification suite (`+1/0/-1/-2`). */                    // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum IntCoreStatus {                                                                                             // | || [O.4] ST_DEF    ||
    /** All 4 core pipeline proofs and Stage-2 gate cleared (`+1:PROCEED`). */                                       // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Suite resting calmly at standby (`0:AWAIT`). */                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** Scoped hygiene oracle or filter receipt drifted (`-1:ROLLBACK`). */                                          // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Caliper or self-audit tripwire fired (`NULL:HALT`). */                                                       // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/** Fixed 12-byte `#[repr(C)]` zero-padding Tier-3 Core Integrated Flight Card POD. */                               // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct IntCoreFlightCard {                                                                                       // | || [O.4] FC_DEF    ||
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
/** Fixed 16-byte `#[repr(C)]` zero-padding Tier-3 Core Integrated Proof Sheet POD. */                               // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct IntCoreProofSheet {                                                                                       // | || [O.4] PS_DEF    ||
    /** Earned Tier-3 baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`). */                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold). */                               // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else suite DAR subcode (`922` or `923`). */                                                 // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 static calipers & Stage-2 gate verdict (`+1` or `-2`). */                                          // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 self-audit verdict (`+1` or `-2`). */                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 live core pipeline oracle verdict (`+1`, `0`, `-1`, or `-2`). */                                   // | || [O.4] PS_F6     ||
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
// ||   : For Everyday Builders: Prepares the scratch workspace bridge between live rule files and core checks.         : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Connects Stage-2 filter gates, `load_ruleset_from_dir`, `AuditScope`, and        : || [O.5] INTERMED  ||
// ||   :   `audit_common_hygiene_scoped` inside Block 2 ahead of Block 3 batch harness builders and oracles.           : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Tier-3 `rust_opening.unit_test` pinning Rung-3 (`0x0008`)      : || [O.5] ENGINE    ||
// ||   :   PODs (`12B`/`16B`) and Stage-3 `CleanWaterFilterReceipt` advancement invariants toward Tier-4 `system`.     : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.unit_test | zero_deps=true | zero_unsafe=true | repr_c=true                : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Rules-to-Core Scoped Batch Pipeline       | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Scoped Batch | [B.2] Fault Batch | [B.3] Filter Receipt | [B.4] WHY/Gate      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] rust_body.unit_test : `RuleSet -> HygieneRulers -> audit_common_hygiene_scoped` batch pipelines.      | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Scoped Batch     : `run_live_rules_core_batch` across `WholeFile` & `BlockUnit` scratch.     | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Fault Batch      : `run_core_fault_batch` triggering `E-CORE-1001/1002/1004/1008`.           | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Stage-3 Oracles  : `verify_stage2_core_filter_gate`, `int_core_filter_receipt` & eval.       | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY : Strict zero-`#[test]` Body boundary + `@body_contract`.                   | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Live RuleSet -> Scoped Core Hygiene Batch Runner | Z=0 PIPELINE ]-----------------------------+ || [B.1] PIPELINE  ||
// || | DOC: WHAT - Loads live `validator/rules/` into `RuleSet` and runs `audit_common_hygiene_scoped` on scratch.     | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Proves `rules::RuleSet` drives `core::HygieneRulers` cleanly across `WholeFile` & `BlockUnit`.      | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Writes clean 5-Block & single-block slice files into `TempDirGuard` and audits both with live rules.| || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Live-Rules WholeFile & BlockUnit Batch Runner ([MIN/REQ]) ]---------------------------------------- | || [B.1.1] PIPE_FN ||
// || | - - [ Group B.1.1.a: `RuleSet -> audit_common_hygiene_scoped` Scratch Pipeline ] - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Loads live `validator/rules/` and audits clean `WholeFile` + `BlockUnit` scratch artifacts.
 */                                                                                                                  // | || [B.1] DOC_BT    ||
pub fn run_live_rules_core_batch(dir: &TempDirGuard) -> CheckReport {                                                // | || [B.1] FN_BT     ||
    let mut rep = CheckReport::default();                                                                            // | || [B.1] BT_RP     ||
    let (rs, _) = load_ruleset_from_dir(&rules_dir(), &mut rep);                                                     // | || [B.1] BT_LD     ||
    let whole_p = dir.write("clean_whole.rs", sample_clean_rust().as_bytes());                                       // | || [B.1] BT_WH     ||
    let whole_raw = fs::read(&whole_p).unwrap_or_default();                                                          // | || [B.1] BT_WR     ||
    let _ = audit_common_hygiene_scoped(                                                                             // | || [B.1] BT_AW0    ||
        &whole_p, &whole_raw, true, &rs, AuditScope::WholeFile, &mut rep,                                            // | || [B.1] BT_AW1    ||
    );                                                                                                               // | || [B.1] BT_AW     ||
    let block_p = dir.write("clean_block2.rs", b"// BLOCK 2:\npub const PIN: u32 = 5;\n");                           // | || [B.1] BT_BK     ||
    let block_raw = fs::read(&block_p).unwrap_or_default();                                                          // | || [B.1] BT_BR     ||
    let scope_b2 = AuditScope::BlockUnit { present_mask: 0x02, is_template_schema: false };                          // | || [B.1] BT_SC     ||
    let _ = audit_common_hygiene_scoped(&block_p, &block_raw, true, &rs, scope_b2, &mut rep);                        // | || [B.1] BT_AB     ||
    rep                                                                                                              // | || [B.1] BT_RET    ||
}                                                                                                                    // | || [B.1] FN_BTE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Adversarial Multi-Fault Scratch Batch Runner | Z=0 FAULT_VECTORS ]--------------------------+ || [B.2] FAULTS    ||
// || | DOC: WHAT - Audits scratch files injecting non-ASCII, CRLF, unordered blocks, and over-100-col overflow lines.  | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms `DIAG_CORE_*` (`1001`, `1002`, `1004`, `1008`) fire together cleanly under live `RuleSet`. | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Writes 4 isolated fault files inside `TempDirGuard` and collects all coded issues in one report.    | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Multi-Fault Hygiene Batch Runner ([MIN/REQ]) ]----------------------------------------------------- | || [B.2.1] FAULT_FN||
// || | - - [ Group B.2.1.a: Non-ASCII, CRLF, Out-of-Order & Over-Width Scratch Traps ] - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * Runs live `RuleSet` hygiene over 4 hostile scratch files (`1001`, `1002`, `1004`, `1008`).
 */                                                                                                                  // | || [B.2] DOC_FB    ||
pub fn run_core_fault_batch(dir: &TempDirGuard) -> CheckReport {                                                     // | || [B.2] FN_FB     ||
    let mut rep = CheckReport::default();                                                                            // | || [B.2] FB_RP     ||
    let (rs, _) = load_ruleset_from_dir(&rules_dir(), &mut rep);                                                     // | || [B.2] FB_LD     ||
    let f1 = dir.write("fault_ascii.rs", sample_non_ascii_bytes());                                                  // | || [B.2] FB_F1     ||
    let f2 = dir.write("fault_crlf.rs", sample_crlf_bytes());                                                        // | || [B.2] FB_F2     ||
    let f3 = dir.write("fault_order.rs", sample_out_of_order_blocks());                                              // | || [B.2] FB_F3     ||
    let long_src = format!(                                                                                          // | || [B.2] FB_L0     ||
        "// BLOCK 1:\n// BLOCK 2:\n// BLOCK 3:\nlet s = \"{}\";\n// BLOCK 4:\n// BLOCK 5:\n",                        // | || [B.2] FB_L1     ||
        "a".repeat(105)                                                                                              // | || [B.2] FB_L2     ||
    );                                                                                                               // | || [B.2] FB_LE     ||
    let f4 = dir.write("fault_width.rs", long_src.as_bytes());                                                       // | || [B.2] FB_F4     ||
    for p in [&f1, &f2, &f3, &f4] {                                                                                  // | || [B.2] FB_LP     ||
        let raw = fs::read(p).unwrap_or_default();                                                                   // | || [B.2] FB_RD     ||
        let _ = audit_common_hygiene_scoped(p, &raw, true, &rs, AuditScope::WholeFile, &mut rep);                    // | || [B.2] FB_AU     ||
    }                                                                                                                // | || [B.2] FB_LPE    ||
    rep                                                                                                              // | || [B.2] FB_RET    ||
}                                                                                                                    // | || [B.2] FN_FBE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Stage-2 Gate, Stage-3 Receipt & Status Oracle | Z=0 ORACLE ]----------------------------------+ || [B.3] ORACLE    ||
// || | DOC: WHAT - Verifies Stage-2 filter gate, emits Stage-3 `CleanWaterFilterReceipt` (`0x0008`) & evals status.    | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Connects Stage-2 (`unit`) cleanly into Stage-3 (`integrated`) and Stage-4 (`system`) progression.   | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Gates `s1` on `screen_stage2_core_baseline()` and returns `tier_rank = FILTER_TIER_INTEGRATED`.     | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Stage-2 Gate, Stage-3 Receipt Synthesizer & Oracle ([MIN/REQ]) ]----------------------------------- | || [B.3.1] ORACLE_F||
// || | - - [ Group B.3.1.a: Clean Water Filter Stage-3 Core Receipt (`0x0008`) ] - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/** Returns `true` when Stage-2 core screen cleanly clears advancement into Stage-3. */                              // | || [B.3] DOC_SG    ||
#[must_use]                                                                                                          // | || [B.3] MU_SG     ||
pub fn verify_stage2_core_filter_gate() -> bool {                                                                    // | || [B.3] FN_SG     ||
    let prev = screen_stage2_core_baseline();                                                                        // | || [B.3] SG_PR     ||
    can_advance_filter_stage(&prev, FILTER_TIER_INTEGRATED)                                                          // | || [B.3] SG_RET    ||
}                                                                                                                    // | || [B.3] FN_SGE    ||
/** Synthesizes the Stage-3 Clean Water Filter receipt for `integrated::core` (`0x0008`). */                         // | || [B.3] DOC_FR    ||
#[must_use]                                                                                                          // | || [B.3] MU_FR     ||
pub fn int_core_filter_receipt() -> CleanWaterFilterReceipt {                                                        // | || [B.3] FN_FR     ||
    let s1 = if verify_stage2_core_filter_gate() { 1 } else { -1 };                                                  // | || [B.3] FR_S1     ||
    let g = TempDirGuard::new("int_core_rcpt");                                                                      // | || [B.3] FR_G      ||
    let clean_rep = run_live_rules_core_batch(&g);                                                                   // | || [B.3] FR_CL     ||
    let fault_rep = run_core_fault_batch(&g);                                                                        // | || [B.3] FR_FL     ||
    let s2 = if fault_rep.has_diag_code(DIAG_CORE_NON_ASCII)                                                         // | || [B.3] FR_S2A    ||
        && fault_rep.has_diag_code(DIAG_CORE_CRLF_LINE_ENDING)                                                       // | || [B.3] FR_S2B    ||
        && fault_rep.has_diag_code(DIAG_CORE_FIVE_BLOCK_ORDER)                                                       // | || [B.3] FR_S2C    ||
        && fault_rep.has_diag_code(DIAG_CORE_LINE_OVER_MAX)                                                          // | || [B.3] FR_S2D    ||
    {                                                                                                                // | || [B.3] FR_S2E    ||
        1                                                                                                            // | || [B.3] FR_S2F    ||
    } else {                                                                                                         // | || [B.3] FR_S2G    ||
        -1                                                                                                           // | || [B.3] FR_S2H    ||
    };                                                                                                               // | || [B.3] FR_S2     ||
    let s3 = if clean_rep.verdict() == T4Verdict::Proceed { 1 } else { -1 };                                         // | || [B.3] FR_S3     ||
    let ps = core_proof_sheet(true);                                                                                 // | || [B.3] FR_PS     ||
    let s4 = if ps.earned_baton != 0 && ps.t4_verdict >= 0 { 1 } else { -1 };                                        // | || [B.3] FR_S4     ||
    make_filter_receipt(                                                                                             // | || [B.3] FR_M0     ||
        FILTER_TIER_INTEGRATED,                                                                                      // | || [B.3] FR_M1     ||
        0x0001,                                                                                                      // | || [B.3] FR_M2     ||
        INT_CORE_DIAG_LINKS,                                                                                         // | || [B.3] FR_M3     ||
        INT_CORE_BATON_BIT,                                                                                          // | || [B.3] FR_M4     ||
        s1,                                                                                                          // | || [B.3] FR_M5     ||
        s2,                                                                                                          // | || [B.3] FR_M6     ||
        s3,                                                                                                          // | || [B.3] FR_M7     ||
        s4,                                                                                                          // | || [B.3] FR_M8     ||
    )                                                                                                                // | || [B.3] FR_ME     ||
}                                                                                                                    // | || [B.3] FN_FRE    ||
/** Evaluates the Stage-3 core integration oracle into [`IntCoreStatus`]. */                                         // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub fn eval_int_core_oracle() -> IntCoreStatus {                                                                     // | || [B.3] FN_EV     ||
    let rcpt = int_core_filter_receipt();                                                                            // | || [B.3] EV_RC     ||
    if rcpt.tier_rank != FILTER_TIER_INTEGRATED {                                                                    // | || [B.3] EV_H      ||
        IntCoreStatus::Halt                                                                                          // | || [B.3] EV_HR     ||
    } else if can_advance_filter_stage(&rcpt, FILTER_TIER_SYSTEM) {                                                  // | || [B.3] EV_P      ||
        IntCoreStatus::Proceed                                                                                     // ==| || [B.3] EV_PR     ||
    } else {                                                                                                         // | || [B.3] EV_R      ||
        IntCoreStatus::Rollback                                                                                      // | || [B.3] EV_RR     ||
    }                                                                                                                // | || [B.3] EV_E      ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Runs live disk rule limits over clean and broken files in temp sandboxes first.        : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Keeps `RuleSet -> audit_common_hygiene_scoped` batch runners and Stage-3 receipt : || [B.4] INTERMED  ||
// ||   :   synthesis cleanly in Block 3 so Block 4 owns every `#[test]` attribute (`no_leak=true`).                    : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Tier-3 `rust_body.unit_test` proving cycle-free `rules -> core`: || [B.4] ENGINE    ||
// ||   :   execution across `WholeFile` & `BlockUnit` scopes and `FILTER_TIER_SYSTEM` advancement (`0x0008`).          : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.unit_test | archetype=verification_probe | subsystems=3 | zero_deps=true       : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri                                                : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTRACT++||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Core Integration Bench  | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Core Integration 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.unit_test : Stage-3 `rules -> core` bench, Signal Triad, 4 `#[test]`s & 16B Proof Sheet.   | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 compile-time calipers pinning Rev 5, `0x0008`, seals & 12B/16B PODs.       | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `int_core_self_audit` verifying Rung-3 `core_self_audit` & Stage-2 gate.     | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `int_core_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP`.              | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Int Tests   : 4 live `#[test]` functions proving live rules, fault codes & tier rollups.   | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable 1x `int_core_proof_sheet` (16B POD, earned baton `0x0008`).       | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`archetype=rust_unit_suite`).          | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED (`0x0008`) | 0:AWAIT | -1:ROLLBACK (`E-TEST-0921/0922`) | NULL:HALT (`E-TEST-0923`).   | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (6 Compile-Time Calipers) | Z=0 CALIBERS ]----------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 6 compile-time calipers for Rev 5, `0x0008`, Rung 1..4 seals & 12B/16B POD sizes.             | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Fails compilation immediately if lower-rung seals or suite POD sizes ever drift.                    | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluated at zero runtime cost by `rustc` before any Stage-3 `#[test]` executes.                    | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Seal, Baton & POD Calipers ([MIN/REQ]) ]---------------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Compile-Time Tier-3 Core Integration Invariants ] - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(                                                                                               // | || [A.1] REV_0     ||
    INT_CORE_REV == 5 && INT_CORE_BATON_BIT == 0x0008                                                                // | || [A.1] REV_1     ||
        && INT_CORE_SECTIONS == 4 && INT_CORE_TEST_COUNT == 4                                                        // | || [A.1] REV_2     ||
);                                                                                                                 // ==| || [A.1] REV_PIN   ||
const _: () = assert!(                                                                                               // | || [A.1] SLD_0     ||
    ERROR_SEALED == 1 && COMMON_SEALED == 1 && CORE_SEALED == 1 && RULES_SEALED == 1                                 // | || [A.1] SLD_1     ||
);                                                                                                                 // ==| || [A.1] SLD_PIN   ||
const _: () = assert!(INT_CORE_STATIC_ASSERTS == 6 && INT_CORE_DIAG_LINKS == 6);                                   // ==| || [A.1] LNK_PIN   ||
const _: () = assert!(std::mem::size_of::<IntCoreFlightCard>() == 12);                                             // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(std::mem::size_of::<IntCoreProofSheet>() == 16);                                             // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (IntCoreStatus::Proceed as i8) == 1 && (IntCoreStatus::Await as i8) == 0                                         // | || [A.1] T4_POS    ||
        && (IntCoreStatus::Rollback as i8) == -1 && (IntCoreStatus::Halt as i8) == -2                                // | || [A.1] T4_NEG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Suite Self-Audit) | Z=0 RUNTIME PROBE ]-------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `int_core_self_audit` verifying Rung-3 `core_self_audit` & Stage-2 Clean Water Filter gate.    | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guards against running Stage-3 hygiene batches over a broken Stage-2 unit screen.                   | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive check consumed 1x by `int_core_proof_sheet` and Block 4 `#[test]` verification.     | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Suite Self-Audit & Stage-2 Gate Probe ([MIN/REQ]) ]------------------------------------------------ | || [A.2.1] PROBE   ||
// || | - - [ Group A.2.1.a: Upstream Self-Audit & Stage-2 Gate Check ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Executes non-destructive Tier-3 suite self-audit across Rung-3 `core` and Stage-2 filter gate.
 *
 * # Errors
 * Returns `Err("[E-TEST-0923] ...")` if upstream self-audit fails, or `Err("[E-TEST-0922] ...")`
 * if the Stage-2 Clean Water Filter gate declines advancement.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn int_core_self_audit() -> Result<(), &'static str> {                                                           // | || [A.2] SELF      ||
    if core_self_audit().is_err() {                                                                                  // | || [A.2] SA_UP     ||
        return Err("[E-TEST-0923] integrated::core self-audit failed: src/core self-audit failed");                  // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_UPE    ||
    if !verify_stage2_core_filter_gate() {                                                                           // | || [A.2] SA_SG     ||
        return Err("[E-TEST-0922] integrated::core failed: Stage-2 core filter gate declined");                      // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_SGE    ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `int_core_triad_gate` (`Catch`/`Throw`/`Tripwire`) + 4-Signal Quad & `DAR_MAP`.                | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) when suite self-audit trips before reporting Stage-3 readiness upward.        | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `int_core_self_audit()` first, then returns `eval_int_core_oracle()`.                     | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Suite Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------ | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the Tier-3 `integrated::core` Signal Triad gate returning [`IntCoreStatus`].
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] TG_MU     ||
pub fn int_core_triad_gate() -> IntCoreStatus {                                                                      // | || [A.3] TRIAD_FN  ||
    if int_core_self_audit().is_err() {                                                                              // | || [A.3] GATE_WIRE ||
        return IntCoreStatus::Halt;                                                                                  // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    eval_int_core_oracle()                                                                                         // ==| || [A.3] EVAL_RET  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Integrated Core Signal Semantics                    | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_0x0008@R20 | A.2=stage2_gate@R10 | A.3=triad_gate@R15 | A.4=four_sec_tests@R5                | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Live Four-Section Integrated Core Tests | Z=0 INT_TESTS ]-------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Executes 4 canonical Stage-3 `#[test]` cases proving `RuleSet -> core` scoped batches & tiers.      | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Proves live rules drive `WholeFile`/`BlockUnit` hygiene and quad-state tier rollups accurately.     | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Executed via `cargo test --test integrated_tests core::` with zero test leaks outside Block 4.      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Integrated Core Test Functions ([STD]) ]---------------------------------------------- | || [A.4.1] UNIT_FNS||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[test]                                                                                                              // | || [A.4] T1_ATTR   ||
fn test_int_core_sec1_always_pass_live_rules_scoped_batch() {                                                        // | || [A.4] SEC1_PASS ||
    assert!(verify_stage2_core_filter_gate());                                                                       // | || [A.4] T1_SG     ||
    let g = TempDirGuard::new("int_core_clean");                                                                     // | || [A.4] T1_G      ||
    let rep = run_live_rules_core_batch(&g);                                                                         // | || [A.4] T1_RP     ||
    assert_eq!(rep.error_count(), 0);                                                                                // | || [A.4] T1_EC     ||
    assert_eq!(rep.verdict(), T4Verdict::Proceed);                                                                   // | || [A.4] T1_VR     ||
}                                                                                                                    // | || [A.4] T1_END    ||
#[test]                                                                                                              // | || [A.4] T2_ATTR   ||
fn test_int_core_sec2_never_fail_multi_fault_codes() {                                                               // | || [A.4] SEC2_FAIL ||
    let g = TempDirGuard::new("int_core_faults");                                                                    // | || [A.4] T2_G      ||
    let rep = run_core_fault_batch(&g);                                                                              // | || [A.4] T2_RP     ||
    assert_eq!(rep.verdict(), T4Verdict::Rollback);                                                                  // | || [A.4] T2_VR     ||
    assert_report_has_code(&rep, DIAG_CORE_NON_ASCII, "int_core_1001");                                              // | || [A.4] T2_C1     ||
    assert_report_has_code(&rep, DIAG_CORE_CRLF_LINE_ENDING, "int_core_1002");                                       // | || [A.4] T2_C2     ||
    assert_report_has_code(&rep, DIAG_CORE_FIVE_BLOCK_ORDER, "int_core_1004");                                       // | || [A.4] T2_C4     ||
    assert_report_has_code(&rep, DIAG_CORE_LINE_OVER_MAX, "int_core_1008");                                          // | || [A.4] T2_C8     ||
}                                                                                                                    // | || [A.4] T2_END    ||
#[test]                                                                                                              // | || [A.4] T3_ATTR   ||
fn test_int_core_sec3_invariants_quad_state_tier_rollups() {                                                         // | || [A.4] SEC3_INV  ||
    let mut rep = CheckReport::default();                                                                            // | || [A.4] T3_RP     ||
    rep.record_metadata_tier(MetadataTier::Standard);                                                                // | || [A.4] T3_M      ||
    rep.record_opening_tier(OpeningTier::Minimal);                                                                   // | || [A.4] T3_O      ||
    rep.record_body_tier(BodyTier::AlignedOutdated);                                                                 // | || [A.4] T3_B      ||
    rep.record_audit_tier(AuditTier::AlignedOutdated);                                                               // | || [A.4] T3_A      ||
    rep.record_closing_tier(ClosingTier::Standard);                                                                  // | || [A.4] T3_C      ||
    assert_eq!(rep.metadata_standard, 1);                                                                            // | || [A.4] T3_MC     ||
    assert_eq!(rep.opening_minimal, 1);                                                                              // | || [A.4] T3_OC     ||
    assert_eq!(rep.body_outdated, 1);                                                                                // | || [A.4] T3_BC     ||
    assert_eq!(rep.audit_outdated, 1);                                                                               // | || [A.4] T3_AC     ||
    assert_eq!(rep.closing_standard, 1);                                                                             // | || [A.4] T3_CC     ||
    assert_eq!(rep.verdict(), T4Verdict::Proceed);                                                                   // | || [A.4] T3_VR     ||
    assert_eq!(INT_CORE_MODULE_ID, "omnicode.track7.validator.omnicheck.tests.integrated.core");                     // | || [A.4] T3_ID     ||
}                                                                                                                    // | || [A.4] T3_END    ||
#[test]                                                                                                              // | || [A.4] T4_ATTR   ||
fn test_int_core_sec4_emergence_receipt_proof_and_readiness() {                                                      // | || [A.4] SEC4_EMER ||
    let rcpt = int_core_filter_receipt();                                                                            // | || [A.4] T4_RC     ||
    assert_eq!(rcpt.tier_rank, FILTER_TIER_INTEGRATED);                                                              // | || [A.4] T4_TR     ||
    assert_eq!(rcpt.earned_baton, INT_CORE_BATON_BIT);                                                               // | || [A.4] T4_BT     ||
    assert!(can_advance_filter_stage(&rcpt, FILTER_TIER_SYSTEM));                                                    // | || [A.4] T4_ADV    ||
    let ps = int_core_proof_sheet();                                                                                 // | || [A.4] T4_PS     ||
    let card = int_core_flight_card();                                                                               // | || [A.4] T4_FC     ||
    assert_proof_released(ps.earned_baton, ps.validity, ps.t4_verdict, "int_core_proof");                            // | || [A.4] T4_PR     ||
    assert_eq!(int_core_triad_gate(), IntCoreStatus::Proceed);                                                       // | || [A.4] T4_TG     ||
    assert_eq!(project_int_core_double_rail(&card), "CLEAR:PROCEED");                                                // | || [A.4] T4_DR     ||
    assert_eq!(commit_int_core_verdict(&card), Ok(INT_CORE_BATON_BIT));                                              // | || [A.4] T4_CM     ||
    assert!(is_int_core_ready() && int_core_status() == "READY");                                                    // | || [A.4] T4_RDY    ||
}                                                                                                                    // | || [A.4] T4_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Tier-3 Core Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `IntCoreProofSheet` evaluating Sec 1..Sec 4 once (`1x`) + `0x0008` relay.           | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Hands Block 5 one verified Stage-3 POD without repeating upstream core batch checks per query.      | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `C.1` (`int_core_flight_card`) & `C.4` (`commit_int_core_verdict`).          | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Integrated Core Proof Sheet Synthesizer ([STD]) ]------------------------------------ | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `int_core_proof_sheet` & Baton Interlock ] - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates Tier-3 `integrated::core` criteria once (`1x`) into [`IntCoreProofSheet`].
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn int_core_proof_sheet() -> IntCoreProofSheet {                                                                 // | || [A.5] FN_PS     ||
    let sec1: i8 = if INT_CORE_REV == 5 && ERROR_SEALED == 1 && COMMON_SEALED == 1                                   // | || [A.5] PS_S1A    ||
        && CORE_SEALED == 1 && RULES_SEALED == 1 && verify_stage2_core_filter_gate()                                 // | || [A.5] PS_S1B    ||
    {                                                                                                                // | || [A.5] PS_S1C    ||
        1                                                                                                            // | || [A.5] PS_S1D    ||
    } else {                                                                                                         // | || [A.5] PS_S1E    ||
        -2                                                                                                           // | || [A.5] PS_S1F    ||
    };                                                                                                               // | || [A.5] PS_S1     ||
    let sec2: i8 = if int_core_self_audit().is_ok() { 1 } else { -2 };                                               // | || [A.5] PS_S2     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 {                                                                         // | || [A.5] PS_S3A    ||
        eval_int_core_oracle() as i8                                                                                 // | || [A.5] PS_S3B    ||
    } else {                                                                                                         // | || [A.5] PS_S3C    ||
        IntCoreStatus::Halt as i8                                                                                    // | || [A.5] PS_S3D    ||
    };                                                                                                               // | || [A.5] PS_S3E    ||
    let sec4: i8 = if sec1 > 0 && sec2 > 0 && sec3 >= 0 && INT_CORE_SEALED == 1 { 1 } else { sec3 };                 // | || [A.5] PS_S4     ||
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
        923                                                                                                          // | || [A.5] PS_E3     ||
    } else {                                                                                                         // | || [A.5] PS_E4     ||
        922                                                                                                          // | || [A.5] PS_E5     ||
    };                                                                                                               // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (INT_CORE_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                   // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    IntCoreProofSheet {                                                                                              // | || [A.5] PS_LIT    ||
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
// ||   : For Everyday Builders: Confirms live disk rule limits flow cleanly into core file hygiene and tier summaries. : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pins 6 static calipers, `int_core_self_audit`, Signal Triad, 4 `#[test]` cases   : || [A.6] INTERMED  ||
// ||   :   & executable `int_core_proof_sheet` inside Block 4 certifying Stage-3 core integration (`0x0008`).          : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Tier-3 `rust_unit_suite` proving `RuleSet -> HygieneRulers`    : || [A.6] ENGINE    ||
// ||   :   execution, `DIAG_CORE_*` batches, quad-state rollups, and Stage-4 `FILTER_TIER_SYSTEM` handoff readiness.   : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Suite Readiness : `int_core_flight_card`, `is_int_core_ready` & status port.        | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors  : Live Double-Rail & Tryte5 projectors + 4 safe-stop exits.         | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Suite Seal      : `INT_CORE_MODULE_ID`, `INT_CORE_SEALED` & Block 4 A.5 ref.        | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate     : `can_commit_int_core`, `commit_int_core_verdict` & contract.      | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd  : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Suite Flight Card & Readiness Port (`main()` [OMITTED]) | Z=0 EXEC ]---------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Populates 12B `IntCoreFlightCard` & publishes `is_int_core_ready` & `int_core_status`.              | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives `tests/integrated/main.rs` one O(1) readiness port for Stage-3 core integration (`0x0008`).   | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Block 4 `int_core_proof_sheet()` once (`1x`) without repeating live rule batches.         | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Suite Flight Card & Readiness Handshake ([MIN/REQ]) ]---------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Rollup & Status Port ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * Populates a 12-byte stack [`IntCoreFlightCard`] from [`int_core_proof_sheet`] (`1x`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn int_core_flight_card() -> IntCoreFlightCard {                                                                 // | || [C.1] FN_FC     ||
    let ps = int_core_proof_sheet();                                                                                 // | || [C.1] FC_PS     ||
    IntCoreFlightCard {                                                                                              // | || [C.1] FC_LIT    ||
        static_asserts: INT_CORE_STATIC_ASSERTS,                                                                     // | || [C.1] FC_SA     ||
        unit_tests: INT_CORE_TEST_COUNT,                                                                             // | || [C.1] FC_UT     ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        sections: INT_CORE_SECTIONS,                                                                                 // | || [C.1] FC_SEC    ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `integrated::core` earns its Stage-3 baton (`0x0008`).
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_int_core_ready() -> bool {                                                                                 // | || [C.1] FN_RDY    ||
    int_core_proof_sheet().earned_baton != 0                                                                         // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for Tier-3 core integration diagnostics.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn int_core_status() -> &'static str {                                                                           // | || [C.1] FN_STS    ||
    if is_int_core_ready() { "READY" } else { "UNAVAILABLE" }                                                        // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || | NOTE (Test Harness): Custom `fn main()` is intentionally [OMITTED]; `cargo test` drives Block 4 `#[test]`s.     | || [C.1] OMIT_NOTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Live Double-Rail DAR Projectors | Z=0 PROJECT ]--------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `IntCoreFlightCard` onto 4 safe-stop T4 exits, Double-Rail labels & Tryte5 octets.         | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `rules -> core` hygiene pipeline faults legible before Tier-4 binary tests execute.           | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors reverse-walk `Closing <-- Audit <-- Rung 3/4` onto `CLEAR/THROW/TRIP`.             | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live Projectors ([MIN/REQ]) ]----------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Reverse-Walk Rails & Projection Functions ] - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Stage-3 `rules -> core` pipeline earns baton `0x0008`, 6 links -> Tier-4 open )     | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Integrated core suite resting calmly at Tryte5 245 pending review )                 | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Hygiene or rule-binding drift -> `E-TEST-0921/0922` back to failing seam )          | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken caliper or upstream self-audit halts closed at `E-TEST-0923` Tryte5 243 )    | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects an [`IntCoreFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` label.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_int_core_double_rail(card: &IntCoreFlightCard) -> &'static str {                                // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (IntCoreStatus::Halt as i8) {                                         // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (IntCoreStatus::Rollback as i8) {                                                     // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (IntCoreStatus::Await as i8) {                                                        // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects an [`IntCoreFlightCard`] onto its Tryte5 sentinel octet (`243..=246`).
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_int_core_tryte5(card: &IntCoreFlightCard) -> u8 {                                               // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= (IntCoreStatus::Halt as i8) {                                         // | || [C.2] PT5_H     ||
        Tryte5Trunk::Halt.as_u8()                                                                                    // | || [C.2] PT5_HR    ||
    } else if card.micro_si == (IntCoreStatus::Rollback as i8) {                                                     // | || [C.2] PT5_R     ||
        Tryte5Trunk::Rollback.as_u8()                                                                                // | || [C.2] PT5_RR    ||
    } else if card.micro_si == (IntCoreStatus::Await as i8) {                                                        // | || [C.2] PT5_A     ||
        Tryte5Trunk::Await.as_u8()                                                                                   // | || [C.2] PT5_AR    ||
    } else {                                                                                                         // | || [C.2] PT5_P     ||
        Tryte5Trunk::Proceed.as_u8()                                                                               // ==| || [C.2] PT5_PR    ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Suite Identity Seal & Earned Baton | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `INT_CORE_MODULE_ID` matching Block 1 `@id` and `INT_CORE_SEALED` baton (`1`).            | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Lets `tests/integrated/main.rs` anchor Rung-3 Stage-3 integration at compile time (`0x0008`).       | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Suite Identity Constant & Baton Pin ([MIN/REQ]) ]-------------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Suite ID & Seal Baton ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/** Canonical dot-separated identity matching Block 1 `@id` for `tests.integrated.core`. */                          // | || [C.3] DOC_ID    ||
pub const INT_CORE_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.tests.integrated.core";                    // | || [C.3] SEAL_ID   ||
/** Earned compile-time verification baton certifying Tier-3 core integration closure (`1`). */                      // | || [C.3] DOC_SLD   ||
pub const INT_CORE_SEALED: u32 = 1;                                                                                // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Suite Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in `const fn` (`can_commit_int_core` & `commit_int_core_verdict`).              | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases Rung-3 Stage-3 baton `0x0008` ONLY when all 4 sections clear with zero padding drift.      | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_int_core` checks 12B POD pins; `commit_int_core_verdict` emits `Ok(0x0008)`.            | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Stage-3 Baton Emitter ([STD]) ]--------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On Predicate & Atomic Stage-3 Core Gate ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release Stage-3 `0x0008`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_int_core(card: &IntCoreFlightCard) -> bool {                                                 // | || [C.4] FN_CAN    ||
    INT_CORE_SEALED == 1                                                                                             // | || [C.4] CAN_SLD   ||
        && !INT_CORE_MODULE_ID.is_empty()                                                                            // | || [C.4] CAN_ID    ||
        && card.static_asserts == INT_CORE_STATIC_ASSERTS                                                            // | || [C.4] CAN_SA    ||
        && card.unit_tests == INT_CORE_TEST_COUNT                                                                    // | || [C.4] CAN_UT    ||
        && card.sections == INT_CORE_SECTIONS                                                                        // | || [C.4] CAN_SEC   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (IntCoreStatus::Await as i8)                                                             // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_int_core`] before releasing Stage-3 baton `0x0008`.
 *
 * # Errors
 * Returns `Err("E-TEST-0923")` on halt or `Err("E-TEST-0921")` on rollback.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_int_core_verdict(                                                                                // | || [C.4] FN_CMT0   ||
    card: &IntCoreFlightCard,                                                                                        // | || [C.4] FN_CMT1   ||
) -> Result<u32, &'static str> {                                                                                     // | || [C.4] FN_CMT    ||
    if !can_commit_int_core(card) {                                                                                  // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (IntCoreStatus::Halt as i8) {                                     // | || [C.4] CMT_H     ||
            return Err("E-TEST-0923");                                                                               // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        return Err("E-TEST-0921");                                                                                   // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(INT_CORE_BATON_BIT)                                                                                         // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to DAR triage.         | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.unit_test | archetype=rust_test_suite | role=unit_test_suite               | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=test_harness | flight_card=true | readiness_probe=true | module_id=true            | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms live disk rules and core file hygiene checks cooperate without drift.         : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Feeds 12B `IntCoreFlightCard` from Block 4 `A.5` (`1x`), projects                : || [C.5] INTERMED  ||
// ||   :   Double-Rail/Tryte5 & releases Stage-3 baton `0x0008` (`6` coded links) cleanly toward `system_tests`.       : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Tier-3 Clean Water Filter core pipeline closing `RuleSet -> core`       : || [C.5] ENGINE    ||
// ||   :   scoped hygiene and quad-state tier rollups with ALGO-02 V2 3rd key witness ahead of Tier-4 binary trials.   : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Stage-3 `rules -> core` pipeline earns `0x0008` (`6` links); Tier-4 open.  : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Integrated core suite pauses calmly at Tryte5 245 without mutating disks.  : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Hygiene or rule-binding drift routes back via `E-TEST-0921/0922`.          : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken caliper or upstream self-audit halts closed via `E-TEST-0923`.      : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Lamentations 3:42 (open:WEB) [C83.231[++0+-]]                                            : || [C.5] 3RD_KEY   ||
// ||   :   "We have transgressed and have rebelled; you have not pardoned."                                            : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
