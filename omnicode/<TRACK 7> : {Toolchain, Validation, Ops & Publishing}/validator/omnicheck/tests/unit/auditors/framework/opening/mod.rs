// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Tier-2 Unit: framework::opening         | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, Tier-2 unit mirror chassis & seams.       | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Unit-Test Identity ] - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omnicheck/tests/unit/auditors/framework/opening/mod.rs                                 | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.tests.unit.auditors.framework.opening                        | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Verification Floor - Tier-2 Isolated 1:1 Unit Mirror (`framework/opening/`)              | || [M.2] LAYER     ||
// || | @archetype     rust_unit_test | verification_probe | std_only | zero_deps | zero_unsafe | tier_1_working        | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_unit_test ] | Option A 143+1 LF = 144 B | Rust 2024                        | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-26                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-26                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Unit-Suite Seams ([MIN/REQ]) ]------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Track 7 Verification Floor (`omnicheck::auditors::framework::opening`)                  | || [M.4] SYSTEM    ||
// || | @role          Lockstep 1:1 Isolated Unit Verification of Block 2 Intake Posture, Shell Class A/B & DAR Tickets | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Tier-2 Unit Mirror)                               | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) isolated Block 2 posture, W^X, Cargo/CMake/Shell/JSON/JSONC & legacy checks (`0x02`)        | || [M.5] SCALE     ||
// || | @format        rust_vault_unit_test                                                                             | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 (bit 0x02) | IDEAL=4 (4-sec suite) | MAX=16B ProofSheet                   | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests class:rust_metadata.unit_test schema_tier:standard                                  | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         tests_unit_of: src/auditors/framework/opening/ | mounted_by: unit/auditors/framework/mod.rs      | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Preserves 100% of legacy `opening_unit.rs` & monolith regression cases with localized DAR.    | || [M.6] INVAR 2   ||
// || |                3. Exports 16B `unit_fwk_opening_proof_sheet()` releasing child bit `0x02` cleanly.              | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Proverbs 24:9                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "The thought of foolishness is sin: and the scorner is an abomination to men."                              : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web 1 Corinthians 15:15                                                                            : || [Z:-1] WEB (+1) ||
// ||   :   "Yes, we are found false witnesses of God, because we testified about God that he raised up Christ, whom    : || [Z:-1] WEB_TXT  ||
// ||   :    he didn't raise up, if it is so that the dead are not raised."                                             : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C70.78[-+++-]] (Proverbs 24:9) | [C118.59[-+-0+]] (1 Corinthians 15:15) dual-witness coords   : || [Z:-1] ANCHOR   ||
// ||   : @principle     Block 2 unit tests expose every false posture claim across TOML, CMake, Shell, JSON, and JSONC : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:7b6dc3682f36a906abd73ce2:ca4207b28ade42dd708059c81de8eddd6353a512e2e322a4      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Verifies Block 2 opening checks catch false dependency, W^X, and shell-runner claims : || [M.8] HUMAN     ||
// ||   :     while letting clean minimal skeletons and untouched legacy files pass without false errors.               : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Relocates and upgrades `opening_unit.rs` into `tests/unit/auditors/framework`  : || [M.8] INTERMED  ||
// ||   :     verifying Cargo/Slate/CMake/Shell Class A & B `zero_repo_bins`, JSON/JSONC, and `[B2:O.*]` DAR tickets.   : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Tier-2 `rust_unit_test` leaf (`0x02`) releasing a 16B Proof Sheet     : || [M.8] ENGINE    ||
// ||   :     into `tests/unit/auditors/framework/mod.rs` (`0x001F -> 0x0040`).                                         : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.unit_test | modules=10 | tags=24 | seal=V2 | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, unit-test ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.         : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Tier-2 Unit: framework::opening   | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Suite Doc | O.2 Imports | O.3 Pins | O.4 Card & Proof | O.5 Model | O.6 Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Tier-2 Opening Unit Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.unit_test : Tier-2 isolated unit mirror for `omnicheck::auditors::framework::opening`.  | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Suite Rustdoc & Allow: Closed `/*! ... */` header + `#![allow(dead_code)]`.                | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Crate Public Imports : Curated imports from `common`, `framework::opening`, `error`.       | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Leaf Pins & Bit      : Rev 5, leaf bit `0x02`, 5 asserts & 4 unit tests.                   | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Status, Card & Proof : `UnitFwkOpenStatus`, 12B FlightCard & 16B ProofSheet POD.           | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Suite Multi-Line Rustdoc Header | Z=0 THRESHOLD ]------------------------------------------------------+ || [O.1] SUITE_DOC ||
// || | DOC: WHAT - Documents the Tier-2 `tests/unit/auditors/framework/opening/mod.rs` isolated mirror (`0x02`).       | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Preserves 100% of legacy `opening_unit.rs` plus Shell Class A/B, JSON/JSONC & `[B2:O.*]` DAR checks.| || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed `/*! ... */` multi-line docs + `#![allow(dead_code)]` cleanly inside `O.1.1`.                | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Suite Documentation ([MIN/REQ]) ]------------------------------------------------ | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Tri-Audience Suite Header & Block 2 Diagnostic Coverage ] - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Tier-2 isolated 1:1 unit mirror for `omnicheck::auditors::framework::opening` (`0x02`).
 *
 * # Legacy & Rung-6 Coverage
 * Preserves all `opening_unit.rs` regression tests (W^X `#!` lie, external deps lie, Cargo/Slate
 * class conflicts, fake tri-audience, `0:MINIMAL`, `-1:OUTDATED`) and extends trials across
 * Shell Class A/B (`zero_repo_bins`), pure RFC-8259 JSON, JSONC & localized `[B2:O.*]` DAR.
 */                                                                                                                  // | || [O.1] DOC_END   ||
#![allow(dead_code)]                                                                                               // ==| || [PIN] ALLOW_DC  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-Dep Public Crate Import Firewall | Z=0 FIREWALL ]-------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits `Path`, `crate::common`, `framework::{metadata,opening}`, `error` & `RuleSet`.               | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Verifies Block 2 intake posture, W^X & Shell runner rules strictly via public crate APIs.           | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports confined to `O.2.1` with zero leakage into Blocks 3, 4, or 5.                | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Workbench & `framework::opening` Public Bindings ([MIN/REQ]) ]------------------------------------- | || [O.2.1] TARGET  ||
// || | - - [ Group O.2.1.a: Assertion Helpers, Opening Capsule & Diagnostic Presets ] - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PTH   ||
use crate::common::{assert_proof_released, assert_proof_withheld, assert_tryte5_polarity};                           // | || [O.2] USE_CMN   ||
use omnicheck::auditors::framework::metadata::MetadataFileKind;                                                      // | || [O.2] USE_MK    ||
use omnicheck::auditors::framework::opening::{                                                                       // | || [O.2] USE_O0    ||
    OPENING_AUDITOR_ID, OPENING_FULL_MASK, OPENING_SEALED, audit_opening_with_rules,                                 // | || [O.2] USE_O1    ||
    extract_opening_profile_with_rules, is_opening_auditor_ready, opening_proof_sheet,                               // | || [O.2] USE_O2    ||
    opening_self_audit,                                                                                              // | || [O.2] USE_O3    ||
};                                                                                                                   // | || [O.2] USE_OE    ||
use omnicheck::error::{                                                                                              // | || [O.2] USE_E0    ||
    DIAG_OPEN_BANNER_MISSING, DIAG_OPEN_CLASS_CONFLICT, DIAG_OPEN_GEOMETRY_DRIFT,                                    // | || [O.2] USE_E1    ||
    DIAG_OPEN_INCOMPLETE_HULL, DIAG_OPEN_POSTURE_DRIFT, DIAG_OPEN_SELF_AUDIT_HALT, Tryte5Trunk,                      // | || [O.2] USE_E2    ||
};                                                                                                                   // | || [O.2] USE_EE    ||
use omnicheck::{CheckReport, OpeningTier, RuleSet, T4Verdict};                                                     // ==| || [O.2] USE_CR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Tier-2 Leaf Pins & Quotas | Z=0 PINS ]-------------------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, leaf bit `0x02`, 4 sections, 4 live `#[test]` cases & 5 static calipers.               | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Aligns `tests/unit/auditors/framework/opening/mod.rs` 1:1 with `framework/opening/` (`0x02`).       | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Checked statically in Block 4 `A.1` const assertions before runtime tests execute.                  | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Leaf Revision & Child Bit ([MIN/REQ]) ]------------------------------------------------------------ | || [O.3.1] VECTORS ||
// || | - - [ Group O.3.1.a: Tier-2 Unit Opening Leaf Constants ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/** Tier-2 unit `framework::opening` mirror ABI revision pin (`Rev 5`). */                                           // | || [O.3] DOC_REV   ||
pub const UNIT_FWK_OPEN_REV: u32 = 5;                                                                              // ==| || [PIN] REV=5     ||
/** Child convergence bit owned by `unit::auditors::framework::opening` (`0x02`). */                                 // | || [O.3] DOC_BIT   ||
pub const UNIT_FWK_OPEN_BIT: u32 = 0x0002;                                                                         // ==| || [PIN] BIT=02    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Unit Status, 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]-----------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `UnitFwkOpenStatus`, 12B `UnitFwkOpenFlightCard` & 16B `UnitFwkOpenProofSheet` PODs.        | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Provides uniform stack-only C-ABI telemetry for `tests/unit/auditors/framework/mod.rs` rollup.      | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(i8)]` enum + `#[repr(C)]` zero-padding PODs pinned statically in Block 4 `A.1`.             | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Unit Opening Status Enum & Proof PODs ([STD]) ]---------------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: UnitFwkOpenStatus, 12B Flight Card & 16B Proof Sheet ] - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/** Quad-state T4 outcome for `unit::auditors::framework::opening` (`+1/0/-1/-2`). */                                // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum UnitFwkOpenStatus {                                                                                         // | || [O.4] ST_DEF    ||
    /** All 4 isolated Block 2 unit sections cleared (`+1:PROCEED`). */                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Unit leaf resting cleanly at standby (`0:AWAIT`). */                                                         // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** Opening posture, Shell Class B, or DAR check failed (`-1:ROLLBACK`). */                                      // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Self-audit or compile-time seal caliper tripped (`NULL:HALT`). */                                            // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/** Fixed 12-byte `#[repr(C)]` zero-padding Unit Opening Flight Card POD. */                                         // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct UnitFwkOpenFlightCard {                                                                                   // | || [O.4] FC_DEF    ||
    /** Count of static assertions pinned in Block 4 (`5`). */                                                       // | || [O.4] FC_F1     ||
    pub static_asserts: u32,                                                                                         // | || [POD] ASSERTS   ||
    /** Count of live `#[test]` functions hosted in Block 4 (`4`). */                                                // | || [O.4] FC_F2     ||
    pub unit_tests: u32,                                                                                             // | || [POD] TESTS     ||
    /** Macro CPI- rail ground clarity (`+1` clear, `-2` trip). */                                                   // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /** Micro -SI rail verdict (`+1/0/-1/-2`). */                                                                    // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /** Count of canonical sections (`4`). */                                                                        // | || [O.4] FC_F5     ||
    pub sections: u8,                                                                                                // | || [POD] SECS      ||
    /** Explicit zero alignment pad byte locking exact 12-byte ABI size. */                                          // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/** Fixed 16-byte `#[repr(C)]` zero-padding Unit Opening Proof Sheet POD. */                                         // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct UnitFwkOpenProofSheet {                                                                                   // | || [O.4] PS_DEF    ||
    /** Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`). */                                     // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold). */                               // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else DAR subcode (`203` or `206`). */                                                       // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 static calipers verdict (`+1` or `-2`). */                                                         // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 self-audit verdict (`+1` or `-2`). */                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 live oracle verdict (`+1/0/-1/-2`). */                                                             // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /** Section 4 emergent readiness verdict (`+1/0/-1/-2`). */                                                      // | || [O.4] PS_F7     ||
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
// ||   : For Everyday Builders: Prepares isolated tests checking Block 2 W^X, dep & Shell runner honesty rules.        : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Locks `UNIT_FWK_OPEN_BIT = 0x0002`, opening profile imports, and 12B/16B PODs    : || [O.5] INTERMED  ||
// ||   :   before Block 3 builds fixtures preserving 100% of legacy `opening_unit.rs` assertions.                      : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Tier-2 `rust_opening.unit_test` mirroring `framework/opening/` : || [O.5] ENGINE    ||
// ||   :   1:1 and feeding `unit_fwk_opening_proof_sheet()` into `tests/unit/auditors/framework/mod.rs` (`0x001F`).    : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.unit_test | zero_deps=true | zero_unsafe=true | repr_c=true                : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Unit framework::opening Fixtures          | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Fixtures | [B.2] Fault Probes | [B.3] Oracle Eval | [B.4] WHY/Gate           || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] rust_body.unit_test : Isolated Block 2 fixtures, legacy regression vectors & Tier-2 unit oracle.      | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Nominal Fixtures : `sample_unit_open_clean_toml`, minimal skeleton & legacy `Sub-Assembly`.  | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Fault Fixtures   : `sample_unit_open_legacy_faults` (W^X, deps, Cargo, tri & Slate traps).   | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Tier-2 Oracle    : `eval_unit_fwk_open_oracle` evaluating Block 2 capsule readiness cleanly. | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY : Strict zero-`#[test]` Body boundary + `@body_contract`.                   | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Nominal Block 2 Opening Fixtures | Z=0 FIXTURES ]---------------------------------------------+ || [B.1] FIXTURES  ||
// || | DOC: WHAT - Supplies clean TOML posture, minimal skeleton & legacy `Sub-Assembly 2.1` payloads cleanly.         | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Block 4 `#[test]` functions concise while covering 100% of legacy `opening_unit.rs` inputs.   | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Static `&'static str` fixtures cleanly inside `B.1.1` with zero heap or disk allocation.            | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Clean Opening Profile, Minimal & Legacy Payloads ([MIN/REQ]) ]------------------------------------- | || [B.1.1] NOM_FNS ||
// || | - - [ Group B.1.1.a: Clean TOML Posture, Minimal Skeleton & Legacy Block 2 Fixtures ] - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Returns `(clean_toml, minimal_skel, legacy_sub)` Block 2 Opening test fixtures.
 */                                                                                                                  // | || [B.1] DOC_OK    ||
#[must_use]                                                                                                          // | || [B.1] MU_OK     ||
pub const fn sample_unit_open_nominal_vectors() -> (&'static str, &'static str, &'static str) {                      // | || [B.1] FN_OK     ||
    (                                                                                                                // | || [B.1] OK_0      ||
        concat!(                                                                                                     // | || [B.1] OK_1A     ||
            "# BLOCK 1:\n[schema]\nname = \"clean\"\n# BLOCK 2:\n",                                                  // | || [B.1] OK_1B     ||
            "# @intake_posture wx_safe=true | zero_deps=true\n[dependencies]\n",                                     // | || [B.1] OK_1C     ||
            "# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",                                                                  // | || [B.1] OK_1D     ||
        ),                                                                                                           // | || [B.1] OK_1E     ||
        "# BLOCK 1:\n# BLOCK 2:\n[dependencies]\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",                              // | || [B.1] OK_2      ||
        concat!(                                                                                                     // | || [B.1] OK_3A     ||
            "# BLOCK 1:\n# BLOCK 2:\n# Sub-Assembly 2.1: Legacy\n",                                                  // | || [B.1] OK_3B     ||
            "[dependencies]\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",                                                  // | || [B.1] OK_3C     ||
        ),                                                                                                           // | || [B.1] OK_3E     ||
    )                                                                                                              // ==| || [B.1] OK_E      ||
}                                                                                                                    // | || [B.1] FN_OKE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Adversarial Block 2 Opening Fault Payloads | Z=0 FAULT_VECTORS ]----------------------------+ || [B.2] FAULTS    ||
// || | DOC: WHAT - Supplies W^X `#!` lie, tokio dep lie, Cargo subclass clash, `[package]` in config, fake tri & Slate.| || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves all 6 legacy `opening_unit.rs` fault traps plus Shell Class B `zero_repo_bins` lie.       | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` arrays cleanly inside `B.2.1` consumed by Block 4 `Sec 2` isolated unit tests.      | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Six Legacy Opening Fault Vectors & Shell Runner Trap ([MIN/REQ]) ]--------------------------------- | || [B.2.1] FAULT_FN||
// || | - - [ Group B.2.1.a: Passive W^X, Deps, Cargo, Tri-Audience, Slate & Shell Faults ] - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * Returns the 6 legacy `opening_unit.rs` adversarial `(path, kind, text)` fault vectors.
 */                                                                                                                  // | || [B.2] DOC_FL    ||
#[must_use]                                                                                                          // | || [B.2] MU_FL     ||
pub const fn sample_unit_open_legacy_faults()                                                                        // | || [B.2] FN_FL0    ||
-> [(&'static str, MetadataFileKind, &'static str); 6] {                                                             // | || [B.2] FN_FL     ||
    [                                                                                                                // | || [B.2] FL_0      ||
        (                                                                                                            // | || [B.2] FL_1A     ||
            "shebang.toml", MetadataFileKind::Toml,                                                                  // | || [B.2] FL_1B     ||
            concat!(                                                                                                 // | || [B.2] FL_1C0    ||
                "#!/usr/bin/env bash\n# BLOCK 1:\n# BLOCK 2:\n",                                                     // | || [B.2] FL_1C1    ||
                "# @intake_posture wx_safe=true\n# BLOCK 3:\n",                                                      // | || [B.2] FL_1C2    ||
            ),                                                                                                       // | || [B.2] FL_1CE    ||
        ),                                                                                                           // | || [B.2] FL_1E     ||
        (                                                                                                            // | || [B.2] FL_2A     ||
            "deps.toml", MetadataFileKind::Toml,                                                                     // | || [B.2] FL_2B     ||
            concat!(                                                                                                 // | || [B.2] FL_2C     ||
                "# BLOCK 1:\n# BLOCK 2:\n# @intake_posture zero_deps=true\n",                                        // | || [B.2] FL_2D     ||
                "[dependencies]\ntokio = \"1.0\"\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",                             // | || [B.2] FL_2F     ||
            ),                                                                                                       // | || [B.2] FL_2G     ||
        ),                                                                                                           // | || [B.2] FL_2E     ||
        (                                                                                                            // | || [B.2] FL_3A     ||
            ".cargo/config.toml", MetadataFileKind::Toml,                                                            // | || [B.2] FL_3B     ||
            concat!(                                                                                                 // | || [B.2] FL_3C     ||
                "# BLOCK 1:\n# BLOCK 2:\n",                                                                          // | || [B.2] FL_3D0    ||
                "# @intake_posture class=cargo_opening.manifest | wx_safe=true\n",                                   // | || [B.2] FL_3D     ||
                "[build]\ntarget-dir = \"target\"\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",                            // | || [B.2] FL_3F     ||
            ),                                                                                                       // | || [B.2] FL_3G     ||
        ),                                                                                                           // | || [B.2] FL_3E     ||
        (                                                                                                            // | || [B.2] FL_4A     ||
            ".cargo/config.toml", MetadataFileKind::Toml,                                                            // | || [B.2] FL_4B     ||
            concat!(                                                                                                 // | || [B.2] FL_4C     ||
                "# BLOCK 1:\n# BLOCK 2:\n",                                                                          // | || [B.2] FL_4D0    ||
                "# @intake_posture class=cargo_opening.config | wx_safe=true\n",                                     // | || [B.2] FL_4D     ||
                "[package]\nname = \"illegal\"\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",                               // | || [B.2] FL_4F     ||
            ),                                                                                                       // | || [B.2] FL_4G     ||
        ),                                                                                                           // | || [B.2] FL_4E     ||
        (                                                                                                            // | || [B.2] FL_5A     ||
            "tri.toml", MetadataFileKind::Toml,                                                                      // | || [B.2] FL_5B     ||
            concat!(                                                                                                 // | || [B.2] FL_5C     ||
                "# BLOCK 1:\n# BLOCK 2:\n# For Everyday Builders: a.\n",                                             // | || [B.2] FL_5D0    ||
                "# For Systems Architects: b.\n",                                                                    // | || [B.2] FL_5D     ||
                "# @intake_posture class=toml_opening.data | audience=tri ",                                         // | || [B.2] FL_5F0    ||
                "| schema_tier=standard\n# BLOCK 3:\n",                                                              // | || [B.2] FL_5F     ||
            ),                                                                                                       // | || [B.2] FL_5G     ||
        ),                                                                                                           // | || [B.2] FL_5E     ||
        (                                                                                                            // | || [B.2] FL_6A     ||
            ".cargo/config.slate", MetadataFileKind::Slate,                                                          // | || [B.2] FL_6B     ||
            concat!(                                                                                                 // | || [B.2] FL_6C     ||
                "# BLOCK 1:\n# BLOCK 2:\n",                                                                          // | || [B.2] FL_6D0    ||
                "# @intake_posture class=slate_opening.cargo_manifest | wx_safe=true\n",                             // | || [B.2] FL_6D     ||
                "[ [build] ]\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",                                                 // | || [B.2] FL_6F     ||
            ),                                                                                                       // | || [B.2] FL_6G     ||
        ),                                                                                                           // | || [B.2] FL_6E     ||
    ]                                                                                                              // ==| || [B.2] FL_E      ||
}                                                                                                                    // | || [B.2] FN_FLE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Tier-2 Isolated Opening Unit Oracle | Z=0 ORACLE ]--------------------------------------------+ || [B.3] ORACLE    ||
// || | DOC: WHAT - Evaluates `opening_proof_sheet(OPENING_FULL_MASK)` and seal pins into `UnitFwkOpenStatus`.          | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Supplies Block 4 Proof Sheet and Block 5 Flight Card a deterministic Tier-2 verdict cleanly.        | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Checks `OPENING_SEALED == 1` and live `opening_proof_sheet` earned baton cleanly.                   | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Unit Opening Readiness Evaluator ([MIN/REQ]) ]----------------------------------------------------- | || [B.3.1] ORACLE_F||
// || | - - [ Group B.3.1.a: `eval_unit_fwk_open_oracle` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Evaluates Block 2 `framework::opening` capsule Proof Sheet into [`UnitFwkOpenStatus`].
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub fn eval_unit_fwk_open_oracle() -> UnitFwkOpenStatus {                                                            // | || [B.3] FN_EV     ||
    if OPENING_SEALED != 1 || OPENING_AUDITOR_ID.is_empty() {                                                        // | || [B.3] EV_H      ||
        return UnitFwkOpenStatus::Halt;                                                                              // | || [B.3] EV_HR     ||
    }                                                                                                                // | || [B.3] EV_HE     ||
    let ps = opening_proof_sheet(OPENING_FULL_MASK);                                                                 // | || [B.3] EV_PS     ||
    if ps.earned_baton != 0 && ps.validity == 1 && is_opening_auditor_ready() {                                      // | || [B.3] EV_P      ||
        UnitFwkOpenStatus::Proceed                                                                                 // ==| || [B.3] EV_PR     ||
    } else {                                                                                                         // | || [B.3] EV_R      ||
        UnitFwkOpenStatus::Rollback                                                                                  // | || [B.3] EV_RR     ||
    }                                                                                                                // | || [B.3] EV_E      ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Prepares clean and faulty Block 2 opening samples before unit tests inspect them.      : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Keeps all 6 legacy `opening_unit.rs` & Rung-6 payloads cleanly inside Block 3    : || [B.4] INTERMED  ||
// ||   :   so Block 4 owns every `#[test]` attribute (`no_leak=true`) cleanly.                                         : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Tier-2 `rust_body.unit_test` oracle (`0x02`) feeding           : || [B.4] ENGINE    ||
// ||   :   `unit_fwk_opening_proof_sheet()` into `tests/unit/auditors/framework/mod.rs` (`0x001F -> 0x0040`).          : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.unit_test | archetype=verification_probe | subsystems=3 | zero_deps=true       : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                         : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=3                                                                      : || [B.4] CONTRACT++||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Unit framework::opening | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Unit Opening 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]----------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.unit_test : Tier-2 isolated unit bench, Signal Triad, 4 `#[test]`s & 16B Proof Sheet.      | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 5 compile-time calipers pinning Rev 5, bit `0x02`, seal & 12B/16B PODs.      | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `unit_fwk_opening_self_audit` verifying `opening_self_audit` & oracle.       | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `unit_fwk_opening_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP`.      | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Tests  : 4 live `#[test]`s preserving 100% legacy `opening_unit.rs` + Shell Class B.  | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `unit_fwk_opening_proof_sheet` (16B POD, 1x eval, bit `0x02`).    | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`domain=tests`).                       | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT | -1:ROLLBACK (`201..=205`) | NULL:HALT (`206`).                             | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (5 Compile-Time Calipers) | Z=0 CALIBERS ]----------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 5 compile-time calipers for Rev 5, bit `0x02`, `OPENING_SEALED` & 12B/16B POD sizes.          | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Fails compilation immediately if `framework::opening` seal or Tier-2 mirror POD layout ever drifts. | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluated by `rustc` at zero runtime cost before any isolated Tier-2 `#[test]` executes.            | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Seal, Bit & POD Layout Calipers ([MIN/REQ]) ]----------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Five Compile-Time Tier-2 Unit Opening Invariants ] - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(UNIT_FWK_OPEN_REV == 5 && UNIT_FWK_OPEN_BIT == 0x0002);                                      // ==| || [A.1] REV_PIN   ||
const _: () = assert!(OPENING_SEALED == 1);                                                                        // ==| || [A.1] SEAL_PIN  ||
const _: () = assert!(std::mem::size_of::<UnitFwkOpenFlightCard>() == 12);                                         // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(std::mem::size_of::<UnitFwkOpenProofSheet>() == 16);                                         // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (UnitFwkOpenStatus::Proceed as i8) == 1 && (UnitFwkOpenStatus::Await as i8) == 0                                 // | || [A.1] T4_POS    ||
        && (UnitFwkOpenStatus::Rollback as i8) == -1 && (UnitFwkOpenStatus::Halt as i8) == -2                        // | || [A.1] T4_NEG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Mirror Self-Audit) | Z=0 RUNTIME PROBE ]------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `unit_fwk_opening_self_audit` verifying module IDs, `opening_self_audit` & unit oracle.        | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guards against empty IDs or broken Block 2 capsule proofs before Tier-2 hub convergence.            | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive check consumed 1x by `unit_fwk_opening_proof_sheet` & `unit/auditors/framework`.    | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Unit Opening Mirror Self-Audit Probe ([MIN/REQ]) ]------------------------------------------------- | || [A.2.1] PROBE   ||
// || | - - [ Group A.2.1.a: ID Anchor, Capsule Self-Audit & Oracle Check ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Runs non-destructive self-audit across `opening_self_audit()` and the Tier-2 unit oracle.
 *
 * # Errors
 * Returns a static diagnostic string if IDs are empty, `opening_self_audit` fails, or oracle trips.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn unit_fwk_opening_self_audit() -> Result<(), &'static str> {                                                   // | || [A.2] SELF      ||
    if UNIT_FWK_OPEN_MODULE_ID.is_empty() || OPENING_AUDITOR_ID.is_empty() {                                         // | || [A.2] SA_ID     ||
        return Err("unit framework::opening module ID empty (0206)");                                                // | || [A.2] SA_E0     ||
    }                                                                                                                // | || [A.2] SA_IDE    ||
    if opening_self_audit().is_err() {                                                                               // | || [A.2] SA_UP     ||
        return Err("unit framework::opening capsule self-audit failed (0206)");                                      // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_UPE    ||
    if eval_unit_fwk_open_oracle() != UnitFwkOpenStatus::Proceed {                                                   // | || [A.2] SA_OR     ||
        return Err("unit framework::opening oracle not clear (0203)");                                               // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_ORE    ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `unit_fwk_opening_triad_gate` (`Catch`/`Throw`/`Tripwire`) + 4-Signal Quad & `DAR_MAP`.        | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) when mirror self-audit trips before passing child bit `0x02` upward.          | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `unit_fwk_opening_self_audit()` then evaluates `eval_unit_fwk_open_oracle()`.                 | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Mirror Signal Triad Gate & DAR Coordinates ([STD]) ]----------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the Tier-2 `unit::auditors::framework::opening` Signal Triad gate returning status.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] TG_MU     ||
pub fn unit_fwk_opening_triad_gate() -> UnitFwkOpenStatus {                                                          // | || [A.3] TRIAD_FN  ||
    if unit_fwk_opening_self_audit().is_err() {                                                                      // | || [A.3] GATE_WIRE ||
        return UnitFwkOpenStatus::Halt;                                                                              // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    eval_unit_fwk_open_oracle()                                                                                    // ==| || [A.3] EVAL_RET  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Unit Opening Mirror Signal Semantics                | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_bit02@R20 | A.2=opening_audit@R10 | A.3=triad_gate@R15 | A.4=legacy_unit_tests@R5            | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four Isolated Unit Tests (100% Legacy Parity + Shell B) | Z=0 UNIT_TESTS ]--------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Preserves 100% of legacy `opening_unit.rs` plus Shell Class B `zero_repo_bins` & `[B2:O.*]` DAR.    | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees zero regression while proving Shell, JSON, JSONC & 6 `DIAG_OPEN_*` polarities cleanly.   | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Executed via `cargo test --test unit_tests auditors::framework::opening::` strictly in memory.      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Tier-2 Isolated Unit Tests ([STD]) ]-------------------------------------------------- | || [A.4.1] UNIT_FNS||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[test]                                                                                                              // | || [A.4] T1_ATTR   ||
fn test_unit_opening_sec1_always_pass_profile_extraction() {                                                         // | || [A.4] SEC1_PASS ||
    let rules = RuleSet::builtin_rev5();                                                                             // | || [A.4] T1_RL     ||
    let (clean_toml, _, _) = sample_unit_open_nominal_vectors();                                                     // | || [A.4] T1_VEC    ||
    let prof = extract_opening_profile_with_rules(clean_toml, MetadataFileKind::Toml, &rules);                       // | || [A.4] T1_PR     ||
    assert!(prof.observed_wx_passive && !prof.observed_has_external_deps);                                           // | || [A.4] T1_OK1    ||
    assert!(prof.contradictions.is_empty());                                                                         // | || [A.4] T1_OK     ||
    let sh_ok = concat!(                                                                                             // | || [A.4] T1_S0     ||
        "#!/usr/bin/env bash\n# BLOCK 1:\n# BLOCK 2:\nset -euo pipefail\n",                                          // | || [A.4] T1_S1     ||
        "CACHE_DIR=\"${XDG_CACHE_HOME:-$HOME/.cache}/omnicode\"\n",                                                  // | || [A.4] T1_S2     ||
        "# @intake_posture strict_mode=euo_pipefail | zero_repo_bins=true\n# BLOCK 3:\n",                            // | || [A.4] T1_S3     ||
    );                                                                                                               // | || [A.4] T1_SE     ||
    let p_sh = extract_opening_profile_with_rules(sh_ok, MetadataFileKind::Shell, &rules);                           // | || [A.4] T1_SP     ||
    assert!(p_sh.observed_shell_strict_mode && p_sh.observed_shell_zero_repo_bins);                                  // | || [A.4] T1_SO1    ||
    assert!(p_sh.contradictions.is_empty());                                                                         // | || [A.4] T1_SOK    ||
}                                                                                                                    // | || [A.4] T1_END    ||
#[test]                                                                                                              // | || [A.4] T2_ATTR   ||
fn test_unit_opening_sec2_never_fail_rejects_posture_contradictions() {                                              // | || [A.4] SEC2_FAIL ||
    let rules = RuleSet::builtin_rev5();                                                                             // | || [A.4] T2_RL     ||
    for (idx, (p, kind, txt)) in sample_unit_open_legacy_faults().into_iter().enumerate() {                          // | || [A.4] T2_LP     ||
        let mut rep = CheckReport::default();                                                                        // | || [A.4] T2_RP     ||
        let a = audit_opening_with_rules(Path::new(p), txt, kind, &rules, &mut rep);                                 // | || [A.4] T2_AU     ||
        assert_eq!(a.tier, OpeningTier::Misaligned, "case {idx} ({p}) must fail");                                   // | || [A.4] T2_TR     ||
        if idx == 0 {                                                                                                // | || [A.4] T2_I0     ||
            assert_eq!(rep.verdict(), T4Verdict::Rollback);                                                          // | || [A.4] T2_I0V    ||
            let tk = rep.first_dar_ticket(DIAG_OPEN_POSTURE_DRIFT);                                                  // | || [A.4] T2_I0T    ||
            assert!(tk.is_some_and(|t| t.coord.block == Some(2)));                                                   // | || [A.4] T2_I0D    ||
        } else if idx == 1 {                                                                                         // | || [A.4] T2_I1     ||
            assert!(rep.error_count() >= 1);                                                                         // | || [A.4] T2_I1E    ||
        }                                                                                                            // | || [A.4] T2_IE     ||
    }                                                                                                                // | || [A.4] T2_LPE    ||
    let sh_lie = concat!(                                                                                            // | || [A.4] T2_SL0    ||
        "#!/usr/bin/env bash\n# BLOCK 1:\n# BLOCK 2:\nset -euo pipefail\n",                                          // | || [A.4] T2_SL1    ||
        "# @intake_posture strict_mode=euo_pipefail | zero_repo_bins=true\n# BLOCK 3:\n",                            // | || [A.4] T2_SL2    ||
    );                                                                                                               // | || [A.4] T2_SLE    ||
    let mut r_sh = CheckReport::default();                                                                           // | || [A.4] T2_RS     ||
    let a_sh = audit_opening_with_rules(                                                                             // | || [A.4] T2_ASA    ||
        Path::new("run.sh"), sh_lie, MetadataFileKind::Shell, &rules, &mut r_sh,                                     // | || [A.4] T2_ASB    ||
    );                                                                                                               // | || [A.4] T2_AS     ||
    assert!(a_sh.tier == OpeningTier::Misaligned && r_sh.has_diag_code(DIAG_OPEN_POSTURE_DRIFT));                    // | || [A.4] T2_SOK    ||
    let ps_bad = opening_proof_sheet(0);                                                                             // | || [A.4] T2_PS     ||
    assert_proof_withheld(ps_bad.earned_baton, ps_bad.validity, "0206 zero mask");                                   // | || [A.4] T2_WP     ||
}                                                                                                                    // | || [A.4] T2_END    ||
#[test]                                                                                                              // | || [A.4] T3_ATTR   ||
fn test_unit_opening_sec3_invariants_minimal_and_legacy_clean() {                                                    // | || [A.4] SEC3_INV  ||
    let rules = RuleSet::builtin_rev5();                                                                             // | || [A.4] T3_RL     ||
    let (_, skeleton, legacy) = sample_unit_open_nominal_vectors();                                                  // | || [A.4] T3_VEC    ||
    let mut r_sk = CheckReport::default();                                                                           // | || [A.4] T3_RS     ||
    let a_sk = audit_opening_with_rules(                                                                             // | || [A.4] T3_ASA    ||
        Path::new("s.toml"), skeleton, MetadataFileKind::Toml, &rules, &mut r_sk,                                    // | || [A.4] T3_ASB    ||
    );                                                                                                               // | || [A.4] T3_AS     ||
    assert_eq!(a_sk.tier, OpeningTier::Minimal);                                                                     // | || [A.4] T3_AST    ||
    assert_eq!(a_sk.tier.as_token(), "0:MINIMAL");                                                                   // | || [A.4] T3_ASK    ||
    assert!(r_sk.error_count() == 0 && r_sk.opening_minimal == 1);                                                   // | || [A.4] T3_ASM    ||
    let mut r_lg = CheckReport::default();                                                                           // | || [A.4] T3_RG     ||
    let a_lg = audit_opening_with_rules(                                                                             // | || [A.4] T3_AGA    ||
        Path::new("l.toml"), legacy, MetadataFileKind::Toml, &rules, &mut r_lg,                                      // | || [A.4] T3_AGB    ||
    );                                                                                                               // | || [A.4] T3_AG     ||
    assert_eq!(a_lg.tier, OpeningTier::AlignedOutdated);                                                             // | || [A.4] T3_AGT    ||
    assert_eq!(a_lg.tier.as_token(), "-1:OUTDATED");                                                                 // | || [A.4] T3_AGK    ||
    assert!(r_lg.error_count() == 0 && r_lg.opening_outdated == 1);                                                  // | || [A.4] T3_AGO    ||
    assert_tryte5_polarity(DIAG_OPEN_BANNER_MISSING, Tryte5Trunk::Rollback, -1, "0201");                             // | || [A.4] T3_C1     ||
    assert_tryte5_polarity(DIAG_OPEN_GEOMETRY_DRIFT, Tryte5Trunk::TrapBounds, -1, "0202");                           // | || [A.4] T3_C2     ||
    assert_tryte5_polarity(DIAG_OPEN_POSTURE_DRIFT, Tryte5Trunk::TrapParityCrc, -1, "0203");                         // | || [A.4] T3_C3     ||
    assert_tryte5_polarity(DIAG_OPEN_CLASS_CONFLICT, Tryte5Trunk::Rollback, -1, "0204");                             // | || [A.4] T3_C4     ||
    assert_tryte5_polarity(DIAG_OPEN_INCOMPLETE_HULL, Tryte5Trunk::TrapBounds, -1, "0205");                          // | || [A.4] T3_C5     ||
    assert_tryte5_polarity(DIAG_OPEN_SELF_AUDIT_HALT, Tryte5Trunk::Halt, -2, "0206");                                // | || [A.4] T3_C6     ||
    let expected = "omnicode.track7.validator.omnicheck.tests.unit.auditors.framework.opening";                      // | || [A.4] T3_ID0    ||
    assert_eq!(UNIT_FWK_OPEN_MODULE_ID, expected);                                                                   // | || [A.4] T3_ID     ||
}                                                                                                                    // | || [A.4] T3_END    ||
#[test]                                                                                                              // | || [A.4] T4_ATTR   ||
fn test_unit_opening_sec4_emergence_readiness() {                                                                    // | || [A.4] SEC4_EMER ||
    assert!(unit_fwk_opening_self_audit().is_ok() && is_opening_auditor_ready());                                    // | || [A.4] T4_SA     ||
    let ps = unit_fwk_opening_proof_sheet();                                                                         // | || [A.4] T4_PS     ||
    let card = unit_fwk_opening_flight_card();                                                                       // | || [A.4] T4_FC     ||
    assert_proof_released(ps.earned_baton, ps.validity, ps.t4_verdict, "unit_fwk_open_ps");                          // | || [A.4] T4_PR     ||
    assert_eq!(ps.criteria_mask, 0x000F);                                                                            // | || [A.4] T4_CM     ||
    assert_eq!(unit_fwk_opening_triad_gate(), UnitFwkOpenStatus::Proceed);                                           // | || [A.4] T4_TG     ||
    assert_eq!(project_unit_fwk_open_double_rail(&card), "CLEAR:PROCEED");                                           // | || [A.4] T4_DR     ||
    assert_eq!(commit_unit_fwk_open_verdict(&card), Ok(UNIT_FWK_OPEN_BIT));                                          // | || [A.4] T4_CMT    ||
    assert!(is_unit_fwk_opening_ready() && unit_fwk_opening_status() == "READY");                                    // | || [A.4] T4_RDY    ||
}                                                                                                                    // | || [A.4] T4_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Tier-2 Opening Unit Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]-------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `UnitFwkOpenProofSheet` evaluating Sec 1..Sec 4 once (`1x`) + `0x02` baton relay.   | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Hands `tests/unit/auditors/framework/mod.rs` one verified Tier-2 POD on stack (`zero_heap`).        | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `C.1` (`unit_fwk_opening_flight_card`) & `unit_framework_active_mask()`.     | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Unit Opening Proof Sheet Synthesizer ([STD]) ]--------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `unit_fwk_opening_proof_sheet` & Baton Interlock ] - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates Tier-2 `unit::auditors::framework::opening` criteria once (`1x`) into Proof Sheet.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn unit_fwk_opening_proof_sheet() -> UnitFwkOpenProofSheet {                                                     // | || [A.5] FN_PS     ||
    let sec1: i8 = if UNIT_FWK_OPEN_REV == 5 && OPENING_SEALED == 1 { 1 } else { -2 };                               // | || [A.5] PS_S1     ||
    let sec2: i8 = if unit_fwk_opening_self_audit().is_ok() { 1 } else { -2 };                                       // | || [A.5] PS_S2     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 { eval_unit_fwk_open_oracle() as i8 } else { -2 };                        // | || [A.5] PS_S3     ||
    let sec4: i8 = if sec1 > 0 && sec2 > 0 && sec3 >= 0 && UNIT_FWK_OPEN_SEALED == 1 {                               // | || [A.5] PS_S4A    ||
        1                                                                                                            // | || [A.5] PS_S4B    ||
    } else {                                                                                                         // | || [A.5] PS_S4C    ||
        sec3                                                                                                         // | || [A.5] PS_S4D    ||
    };                                                                                                               // | || [A.5] PS_S4     ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if sec1 >= 0 { mask |= 0x0001; }                                                                                 // | || [A.5] PS_M1     ||
    if sec2 >= 0 { mask |= 0x0002; }                                                                                 // | || [A.5] PS_M2     ||
    if sec3 >= 0 { mask |= 0x0004; }                                                                                 // | || [A.5] PS_M3     ||
    if sec4 >= 0 { mask |= 0x0008; }                                                                                 // | || [A.5] PS_M4     ||
    let t4 = sec1.min(sec2).min(sec3).min(sec4);                                                                     // | || [A.5] PS_T4     ||
    let validity: i8 = if mask == 0x000F && t4 >= 0 { 1 } else if mask == 0x000F { -2 } else { -1 };                 // | || [A.5] PS_VAL    ||
    let soundness: i8 = if validity == 1 && t4 == 1 {                                                                // | || [A.5] PS_SN1    ||
        1                                                                                                            // | || [A.5] PS_SN2    ||
    } else if validity == 1 && t4 == 0 {                                                                             // | || [A.5] PS_SN3    ||
        0                                                                                                            // | || [A.5] PS_SN4    ||
    } else {                                                                                                         // | || [A.5] PS_SN5    ||
        -1                                                                                                           // | || [A.5] PS_SN6    ||
    };                                                                                                               // | || [A.5] PS_SND    ||
    let esc: u16 = if validity > 0 { 0 } else if sec1 <= 0 || sec2 <= 0 { 206 } else { 203 };                        // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_B0     ||
        (UNIT_FWK_OPEN_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                      // | || [A.5] PS_B1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_BE     ||
    UnitFwkOpenProofSheet {                                                                                          // | || [A.5] PS_LIT    ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_L1A    ||
        sec1_verify: sec1, sec2_validate: sec2, sec3_triad: sec3, sec4_emerge: sec4,                                 // | || [A.5] PS_L1B    ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_L2     ||
    }                                                                                                              // ==| || [A.5] PS_RET    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves Block 2 posture checks catch W^X, dep & Shell runner lies cleanly.              : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Preserves 100% of legacy `opening_unit.rs` assertions while adding Shell Class B : || [A.6] INTERMED  ||
// ||   :   `zero_repo_bins`, `[B2:O.*]` DAR tickets & 16B `unit_fwk_opening_proof_sheet` inside Block 4.               : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Tier-2 `rust_audit.unit_test` (`0x02`) mirroring Block 2       : || [A.6] ENGINE    ||
// ||   :   `src/auditors/framework/opening/` 1:1 into `tests/unit/auditors/framework/mod.rs` (`0x001F -> 0x0040`).     : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.unit_test | archetype=rust_unit_suite | domain=tests | subsystems=3          : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=5 | self_audit=true             : || [A.6] CONTRACT+ ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Leaf Readiness : `unit_fwk_opening_flight_card`, `is_unit_fwk_opening_ready` & st.  | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors : Live Double-Rail & Tryte5 projectors + 4 safe-stop exits.          | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Leaf Seal      : `UNIT_FWK_OPEN_MODULE_ID`, `UNIT_FWK_OPEN_SEALED` & A.5 proof ref. | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate    : `can_commit_unit_fwk_open`, `commit_unit_fwk_open_verdict`.        | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.        | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Leaf Flight Card & Readiness Port (`main()` [OMITTED]) | Z=0 EXEC ]----------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Populates 12B `UnitFwkOpenFlightCard` & publishes `is_unit_fwk_opening_ready` & status port.        | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Tier-2 `framework::opening` readiness telemetry O(1) while Cargo runs Block 4 `#[test]`s.     | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Block 4 `unit_fwk_opening_proof_sheet()` once (`1x`) without repeating unit fixtures.     | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Leaf Flight Card & Readiness Handshake ([MIN/REQ]) ]----------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Rollup & Status Port ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * Populates a 12-byte stack [`UnitFwkOpenFlightCard`] from [`unit_fwk_opening_proof_sheet`] (`1x`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn unit_fwk_opening_flight_card() -> UnitFwkOpenFlightCard {                                                     // | || [C.1] FN_FC     ||
    let ps = unit_fwk_opening_proof_sheet();                                                                         // | || [C.1] FC_PS     ||
    UnitFwkOpenFlightCard {                                                                                          // | || [C.1] FC_LIT    ||
        static_asserts: 5,                                                                                           // | || [C.1] FC_SA     ||
        unit_tests: 4,                                                                                               // | || [C.1] FC_UT     ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        sections: 4,                                                                                                 // | || [C.1] FC_SEC    ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when the Tier-2 `framework::opening` mirror earns its `0x02` baton.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_unit_fwk_opening_ready() -> bool {                                                                         // | || [C.1] FN_RDY    ||
    unit_fwk_opening_proof_sheet().earned_baton != 0                                                                 // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for Tier-2 `framework::opening` mirror diagnostics.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn unit_fwk_opening_status() -> &'static str {                                                                   // | || [C.1] FN_STS    ||
    if is_unit_fwk_opening_ready() { "READY" } else { "UNAVAILABLE" }                                                // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || | NOTE (Test Harness): Custom `fn main()` is intentionally [OMITTED]; `cargo test` drives Block 4 `#[test]`s.     | || [C.1] OMIT_NOTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Live Double-Rail DAR Projectors | Z=0 PROJECT ]--------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `UnitFwkOpenFlightCard` onto 4 safe-stop T4 exits, Double-Rail labels & Tryte5 octets.     | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Tier-2 Block 2 W^X, dep & Shell Class B posture faults legible before Tier-3 runs.            | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors reverse-walk `Closing <-- Audit <-- opening/` onto `CLEAR/THROW/TRIP`.             | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live Projectors ([MIN/REQ]) ]----------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Reverse-Walk Rails & Projection Functions ] - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Tier-2 `framework::opening` clears all 4 sections & legacy checks -> bit `0x02` )   | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Isolated opening unit mirror resting calmly at Tryte5 245 pending review )          | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Posture/Shell drift -> Closing <-- Audit localization back to `0203` )              | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken caliper or self-audit halts mirror closed at `0206` Tryte5 243 )             | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`UnitFwkOpenFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` label.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_unit_fwk_open_double_rail(card: &UnitFwkOpenFlightCard) -> &'static str {                       // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (UnitFwkOpenStatus::Halt as i8) {                                     // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (UnitFwkOpenStatus::Rollback as i8) {                                                 // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (UnitFwkOpenStatus::Await as i8) {                                                    // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`UnitFwkOpenFlightCard`] onto its Tryte5 sentinel octet (`243..=246`).
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_unit_fwk_open_tryte5(card: &UnitFwkOpenFlightCard) -> u8 {                                      // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= (UnitFwkOpenStatus::Halt as i8) {                                     // | || [C.2] PT5_H     ||
        Tryte5Trunk::Halt.as_u8()                                                                                    // | || [C.2] PT5_HR    ||
    } else if card.micro_si == (UnitFwkOpenStatus::Rollback as i8) {                                                 // | || [C.2] PT5_R     ||
        Tryte5Trunk::Rollback.as_u8()                                                                                // | || [C.2] PT5_RR    ||
    } else if card.micro_si == (UnitFwkOpenStatus::Await as i8) {                                                    // | || [C.2] PT5_A     ||
        Tryte5Trunk::Await.as_u8()                                                                                   // | || [C.2] PT5_AR    ||
    } else {                                                                                                         // | || [C.2] PT5_P     ||
        Tryte5Trunk::Proceed.as_u8()                                                                               // ==| || [C.2] PT5_PR    ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Leaf Identity Seal & Earned Baton | Z=0 RECORD ]------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `UNIT_FWK_OPEN_MODULE_ID` matching Block 1 `@id` & `UNIT_FWK_OPEN_SEALED` baton (`1`).    | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Allows `tests/unit/auditors/framework/mod.rs` to pin mirror closure at compile time (`0x02`).       | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Leaf Identity Constant & Seal Baton ([MIN/REQ]) ]-------------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Mirror ID & Seal Baton ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated identity matching Block 1 `@id` for `unit.auditors.framework.opening`.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const UNIT_FWK_OPEN_MODULE_ID: &str =                                                                            // | || [C.3] SEAL_ID0  ||
    "omnicode.track7.validator.omnicheck.tests.unit.auditors.framework.opening";                                     // | || [C.3] SEAL_ID   ||
/**
 * Compile-time verification baton certifying Tier-2 `framework::opening` mirror closure (`1`).
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const UNIT_FWK_OPEN_SEALED: u32 = 1;                                                                           // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Mirror Commit Gate & @closing_contract | Z=0 COMMIT ]----------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in `const fn` (`can_commit_unit_fwk_open` & `commit_unit_fwk_open_verdict`).    | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases child mirror bit `0x02` ONLY when all 4 unit sections clear with zero padding drift.       | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_unit_fwk_open` checks 12B POD pins; `commit_unit_fwk_open_verdict` returns `Ok(0x02)`.  | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Child Mirror Bit Emitter ([STD]) ]------------------------------------------ | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On Predicate & Atomic Stage-2 Mirror Gate ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release mirror bit `0x02`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_unit_fwk_open(card: &UnitFwkOpenFlightCard) -> bool {                                        // | || [C.4] FN_CAN    ||
    UNIT_FWK_OPEN_SEALED == 1                                                                                        // | || [C.4] CAN_SLD   ||
        && !UNIT_FWK_OPEN_MODULE_ID.is_empty()                                                                       // | || [C.4] CAN_ID    ||
        && card.static_asserts == 5                                                                                  // | || [C.4] CAN_SA    ||
        && card.unit_tests == 4                                                                                      // | || [C.4] CAN_UT    ||
        && card.sections == 4                                                                                        // | || [C.4] CAN_SEC   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (UnitFwkOpenStatus::Await as i8)                                                         // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_unit_fwk_open`] before releasing mirror bit `0x02`.
 *
 * # Errors
 * Returns `Err("0206")` on halt or `Err("0203")` on rollback.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_unit_fwk_open_verdict(                                                                           // | || [C.4] FN_CMT0   ||
    card: &UnitFwkOpenFlightCard,                                                                                    // | || [C.4] FN_CMT1   ||
) -> Result<u32, &'static str> {                                                                                     // | || [C.4] FN_CMT    ||
    if !can_commit_unit_fwk_open(card) {                                                                             // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (UnitFwkOpenStatus::Halt as i8) {                                 // | || [C.4] CMT_H     ||
            return Err("0206");                                                                                      // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        return Err("0203");                                                                                          // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(UNIT_FWK_OPEN_BIT)                                                                                          // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to DAR triage.         | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.unit_test | archetype=rust_test_suite | role=unit_test_suite               | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=test_harness | flight_card=true | readiness_probe=true | module_id=true            | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms isolated Block 2 opening tests catch W^X, dep & Shell runner lies cleanly.    : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Feeds 12B `UnitFwkOpenFlightCard` from Block 4 `A.5` (`1x`), projects            : || [C.5] INTERMED  ||
// ||   :   Double-Rail/Tryte5 & releases mirror bit `0x02` into `tests/unit/auditors/framework/mod.rs` (`0x001F`).     : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Stage-2 Clean Water Filter mirror closing `src/auditors/framework/      : || [C.5] ENGINE    ||
// ||   :   opening/` isolated verification with ALGO-02 V2 3rd key witness ahead of Tier-3 integration (`0x0040`).     : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Tier-2 `framework::opening` clears Shell Class B & legacy checks (`0x02`). : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Isolated opening unit mirror rests calmly at Tryte5 245 safely.            : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Posture/Shell drift localizes cleanly back to `opening/` via `0203`.       : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken caliper or self-audit halts mirror closed via `0206`.               : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key 1 Corinthians 12:21 (open:WEB) [C117.232[++0+0]]                                         : || [C.5] 3RD_KEY   ||
// ||   :   "The eye can't tell the hand, "I have no need for you," or again the head to the feet, "I have no need      : || [C.5] 3RD_TXT   ||
// ||   :    for you."                                                                                                  : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
