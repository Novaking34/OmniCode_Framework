// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Tier-1 Functional: error/ (`0x01`)      | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, Tier-1 error functional probe & laws.     | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Unit-Test Identity ] - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omniscaffold/tests/functional/error/mod.rs                                             | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omniscaffold.tests.functional.error                                    | || [M.2] ID        ||
// || | @group         track7.validator.omniscaffold                                                                    | || [M.2] GROUP     ||
// || | @layer         Track 7 Verification Floor - Tier-1 Functional Probe (`src/error/`, `0x01`)                      | || [M.2] LAYER     ||
// || | @archetype     rust_unit_test | verification_probe | std_only | zero_deps | zero_unsafe | tier_1_working        | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_unit_test ] | Option A 143+1 LF = 144 B | Rust 2024                        | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-30                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-30                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Probe Seams ([MIN/REQ]) ]----------------------------------- | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Track 7 Verification Floor (`omniscaffold::error` Tier-1 Functional Suite)              | || [M.4] SYSTEM    ||
// || | @role          Screen `error/{codes,dar_ticket,log_msg,mod}` Surface Contracts & Release Stage-1 Bit `0x01`     | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Tier-1 Functional Probe)                          | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(1) 4-section functional screen across Tryte5 codes, DAR tickets & JSON logs                    | || [M.5] SCALE     ||
// || | @format        rust_vault_unit_test                                                                             | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 (leaf) | IDEAL=3 (error leaves) | MAX=0x01 Stage-1 Bit                    | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests class:rust_metadata.unit_test schema_tier:standard                                  | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: tests/functional/main.rs | tests: src/error/{codes,dar_ticket,log_msg,mod}.rs            | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Zero disk mutation; verifies Tryte5 trunks, `DarRepairTicket` & RFC-8259 JSON escaping.       | || [M.6] INVAR 2   ||
// || |                3. Emits `ScaffoldFilterReceipt` (`earned_baton = 0x01`) cleanly into `functional/main.rs`.      | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Job 9:20                                                                                       : || [Z:-1] KJV (0)  ||
// ||   :   "If I justify myself, mine own mouth shall condemn me: if I say, I am perfect, it shall also prove me       : || [Z:-1] KJV_TXT  ||
// ||   :    perverse."                                                                                                 : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Job 13:10                                                                                      : || [Z:-1] WEB (+1) ||
// ||   :   "He will surely reprove you if you secretly show partiality."                                               : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C53.192[+0-0-]] (Job 9:20) | [C54.41[-000+]] (Job 13:10) dual-witness coordinates             : || [Z:-1] ANCHOR   ||
// ||   : @principle     Impartial error-code checks prove every Tryte5 fault tag and DAR repair tier honestly          : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:d7b89cbdf6cd88f889913b2d:a4129cdf8ce226fa99eed29a635e4d6a3bd44b1b04baee8a      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Confirms every `omniscaffold` error prints a clear code, hint, and exit status.      : || [M.8] HUMAN     ||
// ||   :   For Intermediate Developers: Screens `error::{codes, dar_ticket, log_msg, mod}` in Stage 1 (`0x01`).        : || [M.8] INTERMED  ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-I/O Tier-1 Clean Water Filter probe over Rung-1 `omnicheck`      : || [M.8] ENGINE    ||
// ||   :     error batoning (`Tryte5Trunk`, `DarRepairTicket`, `StructuredLogRecord`).                                 : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.unit_test | modules=10 | tags=24 | seal=V2 | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, unit-test ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.         : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Tier-1 Functional: error/ Imports | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Imports | O.3 Pins | O.4 Status & PODs | O.5 Model | O.6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Functional-Error Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.unit_test : Tier-1 functional probe screening `omniscaffold::error` (`0x01`).           | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Suite Rustdoc & Allow: Closed `/*! ... */` docs + `#![allow(dead_code, unused_imports)]`.  | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Target Imports       : Imports `crate::common` receipt helpers & `omniscaffold::error::*`. | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Suite Pins & Bit     : Rev 5, tier `1`, Stage-1 bit `0x01` & `FUNC_ERROR_SEALED`.          | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Status & Proof PODs  : `FuncErrorStatus`, 12B FlightCard & 16B ProofSheet.                 | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Probe Multi-Line Rustdoc & Allow Latch | Z=0 THRESHOLD ]-----------------------------------------------+ || [O.1] SUITE_DOC ||
// || | DOC: WHAT - Documents the Tier-1 Functional surface suite covering `omniscaffold::error`.                       | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Catches broken Tryte5 codes, DAR tickets, or JSON log formatting before Tier-2 unit tests run.      | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed `/*! ... */` docs cleanly inside O.1.1.                                                      | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Documentation ([MIN/REQ]) ]------------------------------------------------------ | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Tier-1 Error Probe Header ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Tier-1 Functional surface probe for `omniscaffold::error` (`0x01` Stage-1 bit).
 *
 * Verifies Tryte5 sentinel codes (`243..=255`), `DarRepairTicket` tier escalation, and
 * `StructuredLogRecord` RFC-8259 JSON emission batoned from `omnicheck::error`.
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Target & Workbench Import Firewall | Z=0 FIREWALL ]----------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Imports `crate::common` receipt helpers and `omniscaffold::error::*` public surface only.           | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Tests strictly through `omniscaffold`'s public crate API with zero private coupling.                | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports confined to O.2.1.                                                           | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Workbench & `omniscaffold::error` Imports ([MIN/REQ]) ]-------------------------------------------- | || [O.2.1] TARGET  ||
// || | - - [ Group O.2.1.a: Error Domain Probe Bindings ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use crate::common::{FILTER_TIER_FUNCTIONAL, ScaffoldFilterReceipt, make_filter_receipt};                             // | || [O.2] USE_CM    ||
use omniscaffold::error::{                                                                                           // | || [O.2] USE_E0    ||
    DIAG_CLI_BAD_ARGS, DIAG_OK_PROCEED, DIAG_PATH_QUARANTINED, DIAG_TEXT_CRLF, DarRepairTier,                        // | || [O.2] USE_E1    ||
    ERROR_RUNG_BATON, ERROR_SEALED, ScaffoldError, T4Verdict, Tryte5Trunk,                                           // | || [O.2] USE_E2    ||
    build_scaffold_dar_ticket, build_scaffold_log_record, error_hub_proof_sheet,                                     // | || [O.2] USE_E2B   ||
    format_scaffold_error_json, format_scaffold_error_text,                                                          // | || [O.2] USE_E3    ||
};                                                                                                                 // ==| || [O.2] USE_EE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Suite Revision & Stage-1 Bit Pins | Z=0 PINS ]-----------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, tier `1`, Stage-1 domain bit `0x01`, link count `6` & O(1) seal.                       | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors `error` convergence inside `tests/functional/main.rs` (`0x3F`).                             | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Static constants verified in Block 4 `A.1`.                                                         | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Suite Revision & Stage-1 Bit Constants ([MIN/REQ]) ]----------------------------------------------- | || [O.3.1] VECTORS ||
// || | - - [ Group O.3.1.a: Tier-1 Error Probe Constants ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/** Tier-1 error probe ABI revision pin (`Rev 5`). */                                                                // | || [O.3] DOC_REV   ||
pub const FUNC_ERROR_REV: u32 = 5;                                                                                 // ==| || [PIN] REV=5     ||
/** Stage-1 domain baton bit assigned to `functional::error` (`0x01`). */                                            // | || [O.3] DOC_BIT   ||
pub const FUNC_ERROR_BIT: u32 = 0x01;                                                                              // ==| || [PIN] BIT=0x01  ||
/** Compile-time O(1) sealed flag for `functional::error` (`1`). */                                                  // | || [O.3] DOC_SL    ||
pub const FUNC_ERROR_SEALED: u32 = if ERROR_SEALED == 1 { 1 } else { 0 };                                          // ==| || [PIN] SEALED    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Status Enum, 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]-----------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `FuncErrorStatus`, 12B `FuncErrorFlightCard` & 16B `FuncErrorProofSheet`.                   | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Standardizes C-ABI proof telemetry across all Tier-1 functional domain suites.                      | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Exact `#[repr(C)]` 12B & 16B PODs pinned statically in Block 4 `A.1`.                               | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Probe Status & Proof PODs ([STD]) ]---------------------------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: `FuncErrorStatus`, `FuncErrorFlightCard` & `FuncErrorProofSheet` ] - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/** Quad-state T4 outcome for `functional::error` (`+1/0/-1/-2`). */                                                 // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum FuncErrorStatus { Proceed = 1, Await = 0, Rollback = -1, Halt = -2 }                                        // | || [O.4] ST_DEF    ||
/** Fixed 12-byte `#[repr(C)]` Flight Card for `functional::error`. */                                               // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct FuncErrorFlightCard {                                                                                     // | || [O.4] FC_DEF    ||
    /** Static assertions count (`5`). */ pub static_asserts: u32,                                                   // | || [POD] ASSERTS   ||
    /** Live tests count (`4`). */ pub unit_tests: u32,                                                              // | || [POD] TESTS     ||
    /** Macro CPI- clarity. */ pub macro_cpi: i8,                                                                    // | || [POD] MACRO     ||
    /** Micro -SI verdict. */ pub micro_si: i8,                                                                      // | || [POD] MICRO     ||
    /** Canonical sections (`4`). */ pub sections: u8,                                                               // | || [POD] SECS      ||
    /** Zero pad byte (`0`). */ pub reserved: u8,                                                                    // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/** Fixed 16-byte `#[repr(C)]` Proof Sheet for `functional::error`. */                                               // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct FuncErrorProofSheet {                                                                                     // | || [O.4] PS_DEF    ||
    /** Earned Stage-1 bit (`0x01` or `0`). */ pub earned_baton: u32,                                                // | || [POD] PS_BTN    ||
    /** Criteria mask (`0x000F`). */ pub criteria_mask: u16,                                                         // | || [POD] PS_MSK    ||
    /** Escalation code (`0` clean). */ pub escalation_code: u16,                                                    // | || [POD] PS_ESC    ||
    /** Sec 1 verdict. */ pub sec1_verify: i8, /** Sec 2 verdict. */ pub sec2_validate: i8,                          // | || [POD] PS_S12    ||
    /** Sec 3 verdict. */ pub sec3_triad: i8, /** Sec 4 verdict. */ pub sec4_emerge: i8,                             // | || [POD] PS_S34    ||
    /** Validity. */ pub validity: i8, /** Soundness. */ pub soundness: i8,                                          // | || [POD] PS_VS     ||
    /** Meet T4 verdict. */ pub t4_verdict: i8, /** Zero pad (`0`). */ pub reserved: u8,                             // | || [POD] PS_T4P    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Confirms error tags, hints, and exit codes work cleanly before deeper tests run.       : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Pins Stage-1 bit `0x01` and binds `omniscaffold::error` public surface cleanly.  : || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O Tier-1 probe certifying `omnicheck::error` type batoning.      : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.unit_test | zero_deps=true | zero_unsafe=true | repr_c=true                : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Stage-1 Functional Error Surface Probes   | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Sec 1..2 Probes | [B.2] Sec 3..4 Probes | [B.3] Receipt+Status | [B.4] Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.unit_test | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAV MAP ]------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Sec 1..2 Probes  : `probe_func_error_sec1` & `probe_func_error_sec2` surface.      | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Sec 3..4 Probes  : `probe_func_error_sec3` (text/JSON) & `sec4` (`0x0002` hub).    | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Receipt & Status : `functional_error_receipt` (`0x01`) & `eval_func_error_status`. | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate : Tier-1 Clean Water Filter `error/` screen + `@body_contract`.   | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Sec 1 Always-Pass & Sec 2 Error Classification Surface | Z=0 PROBES_12 ]----------------------+ || [B.1] PROBES_12 ||
// || | DOC: WHAT - Checks nominal `[I-SCAF-0001]` proceed & quarantine `[E-SCAF-0203]` halt surface contracts.         | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Catches coarse error-trunk or DAR-ticket breaks immediately in Stage-1 Clean Water screening.       | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Two zero-I/O probes returning `+1` on pass or `-1` on mismatch.                                     | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `probe_func_error_sec1` & `probe_func_error_sec2` ([MIN/REQ]) ]------------------------------------ | || [B.1.1] S1_S2   ||
// || | - - [ Group B.1.1.a: Error Surface Screening Probes ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/** Sec 1 functional screen: confirms `[I-SCAF-0001]`, `[E-SCAF-0701]` & Tryte5 trunk alignment. */                  // | || [B.1] DOC_S1    ||
#[must_use]                                                                                                          // | || [B.1] MU_S1     ||
pub fn probe_func_error_sec1() -> i8 {                                                                               // | || [B.1] FN_S1     ||
    let ok = DIAG_OK_PROCEED.t4_verdict() == T4Verdict::Proceed                                                      // | || [B.1] S1_C1     ||
        && DIAG_CLI_BAD_ARGS.t4_verdict() == T4Verdict::Rollback                                                     // | || [B.1] S1_C2     ||
        && DIAG_TEXT_CRLF.tryte5_trunk() == Tryte5Trunk::TrapParityCrc;                                              // | || [B.1] S1_C3     ||
    if ok { 1 } else { -1 }                                                                                        // ==| || [B.1] S1_RET    ||
}                                                                                                                    // | || [B.1] FN_S1E    ||
/** Sec 2 screen: confirms quarantined path error emits `exit 2` & `Tier3CovenantLocked`. */                         // | || [B.1] DOC_S2    ||
#[must_use]                                                                                                          // | || [B.1] MU_S2     ||
pub fn probe_func_error_sec2() -> i8 {                                                                               // | || [B.1] FN_S2     ||
    let err = ScaffoldError::new(DIAG_PATH_QUARANTINED, ".env blocked");                                             // | || [B.1] S2_ERR    ||
    let tkt = build_scaffold_dar_ticket(&err, None);                                                                 // | || [B.1] S2_TKT    ||
    if err.exit_code() == 2 && tkt.tier == DarRepairTier::Tier3CovenantLocked { 1 } else { -1 }                    // ==| || [B.1] S2_RET    ||
}                                                                                                                    // | || [B.1] FN_S2E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Sec 3 Text/JSON Formatting & Sec 4 Rung-1 Hub Baton | Z=0 PROBES_34 ]-----------------------+ || [B.2] PROBES_34 ||
// || | DOC: WHAT - Checks text/JSON error formatting, log lines, and Rung-1 `error_hub_proof_sheet` (`0x0002`).        | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms human/machine renderers and `error/` hub rollup stand ready at Stage 1.                    | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - `probe_func_error_sec3` + `probe_func_error_sec4` inside B.2.1.                                     | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `probe_func_error_sec3` & `probe_func_error_sec4` ([MIN/REQ]) ]------------------------------------ | || [B.2.1] S3_S4   ||
// || | - - [ Group B.2.1.a: Renderer & Rung-1 Baton Probes ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/** Sec 3 screen: checks text, JSON & structured log line outputs carry `[E-SCAF-0701]`. */                          // | || [B.2] DOC_S3    ||
#[must_use]                                                                                                          // | || [B.2] MU_S3     ||
pub fn probe_func_error_sec3() -> i8 {                                                                               // | || [B.2] FN_S3     ||
    let err = ScaffoldError::new(DIAG_CLI_BAD_ARGS, "missing profile");                                              // | || [B.2] S3_ERR    ||
    let txt = format_scaffold_error_text(&err);                                                                      // | || [B.2] S3_TXT    ||
    let js = format_scaffold_error_json(&err);                                                                       // | || [B.2] S3_JS     ||
    let rec = build_scaffold_log_record("func_error", &err);                                                         // | || [B.2] S3_REC    ||
    let ok = txt.contains("E-SCAF-0701") && js.contains("E-SCAF-0701")                                               // | || [B.2] S3_OK     ||
        && rec.target == "func_error" && rec.dar_ticket.is_some();                                                   // | || [B.2] S3_OK2    ||
    if ok { 1 } else { -1 }                                                                                        // ==| || [B.2] S3_RET    ||
}                                                                                                                    // | || [B.2] FN_S3E    ||
/** Sec 4 screen: checks `error_hub_proof_sheet()` earns `ERROR_RUNG_BATON` (`0x0002`). */                           // | || [B.2] DOC_S4    ||
#[must_use]                                                                                                          // | || [B.2] MU_S4     ||
pub fn probe_func_error_sec4() -> i8 {                                                                               // | || [B.2] FN_S4     ||
    let ps = error_hub_proof_sheet();                                                                                // | || [B.2] S4_PS     ||
    if FUNC_ERROR_SEALED == 1 && ps.earned_baton == ERROR_RUNG_BATON                                                 // | || [B.2] S4_RET0   ||
        && ps.t4_verdict == 1 { 1 } else { -1 }                                                                    // ==| || [B.2] S4_RET    ||
}                                                                                                                    // | || [B.2] FN_S4E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Stage-1 Error Receipt & Quad-State Classifier | Z=0 RECEIPT ]---------------------------------+ || [B.3] RECEIPT   ||
// || | DOC: WHAT - Synthesizes Stage-1 `functional_error_receipt` (`0x01`) and `eval_func_error_status`.               | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Feeds `tests/functional/main.rs` 6-domain convergence cleanly.                                      | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Calls Sec 1..4 probes once and emits 16B `ScaffoldFilterReceipt`.                                   | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `functional_error_receipt` & `eval_func_error_status` ([MIN/REQ]) ]-------------------------------- | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: Stage-1 Error Receipt Builder ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/** Emits Stage-1 `functional/error` 16B [`ScaffoldFilterReceipt`] (`earned_baton == 0x01`). */                      // | || [B.3] DOC_RC    ||
#[must_use]                                                                                                          // | || [B.3] MU_RC     ||
pub fn functional_error_receipt() -> ScaffoldFilterReceipt {                                                         // | || [B.3] FN_RC     ||
    make_filter_receipt(                                                                                             // | || [B.3] RC_0      ||
        FILTER_TIER_FUNCTIONAL, FUNC_ERROR_BIT, 0x0001, 4,                                                           // | || [B.3] RC_1      ||
        probe_func_error_sec1(), probe_func_error_sec2(),                                                            // | || [B.3] RC_2A     ||
        probe_func_error_sec3(), probe_func_error_sec4(),                                                            // | || [B.3] RC_2      ||
    )                                                                                                              // ==| || [B.3] RC_RET    ||
}                                                                                                                    // | || [B.3] FN_RCE    ||
/** Classifies Stage-1 `functional/error` T4 verdict into [`FuncErrorStatus`]. */                                    // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_func_error_status(t4: i8) -> FuncErrorStatus {                                                     // | || [B.3] FN_EV     ||
    if FUNC_ERROR_SEALED != 1 || t4 <= -2 { FuncErrorStatus::Halt }                                                  // | || [B.3] EV_H      ||
    else if t4 > 0 { FuncErrorStatus::Proceed }                                                                      // | || [B.3] EV_P      ||
    else if t4 == 0 { FuncErrorStatus::Await }                                                                       // | || [B.3] EV_A      ||
    else { FuncErrorStatus::Rollback }                                                                             // ==| || [B.3] EV_R      ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] CONTRACT  ||
// ||   : For Everyday Builders: Quickly screens error messages, exit codes & DAR tiers at the front door.              : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Covers `error/{codes,dar_ticket,log_msg,mod}` and Rung-1 `0x0002` baton.         : || [B.4] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Tier-1 `rust_body.unit_test` releasing Stage-1 domain bit `0x01`.       : || [B.4] ENGINE    ||
// ||   : @body_contract class=rust_body.unit_test | archetype=verification_probe | subsystems=3 | zero_deps=true       : || [B.4] CONTR_1   ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri                                                : || [B.4] CONTR_2   ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Stage-1 Error Surface QA | [Z:+1] AUDIT  || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Calipers | [A.2] Self-Audit | [A.3] Triad | [A.4] 4 Tests | [A.5] Proof | [A.6]  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX (class=rust_audit.unit_test | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ATRIUM ]-------------+ || [MIN/REQ] A.0   ||
// || | - [A.1..A.3] Static calipers (5 asserts), `func_error_self_audit` & triad gate.                                 | || [A.0] STEP_1    ||
// || | - [A.4..A.6] 4 live `#[test]` surface probes, 16B `func_error_proof_sheet` (`0x01`) & `@audit_contract`.        | || [A.0] STEP_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 VERIFY ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks Rev 5, Stage-1 bit `0x01`, `ERROR_RUNG_BATON == 0x0002` & 12B/16B POD layouts.                | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents compile-time drift between `src/error/` and Stage-1 `functional/error/`.                   | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Five `const _: () = assert!(...)` assertions verified before runtime.                               | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Five Static Func-Error Calipers ([MIN/REQ]) ]------------------------------------------------------ | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Const Calipers & `func_error_static_proof` ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(FUNC_ERROR_REV == 5 && FUNC_ERROR_SEALED == 1);                                                // | || [A.1] CAL_REV   ||
const _: () = assert!(FUNC_ERROR_BIT == 0x01);                                                                       // | || [A.1] CAL_BIT   ||
const _: () = assert!(ERROR_RUNG_BATON == 0x0002);                                                                   // | || [A.1] CAL_RNG   ||
const _: () = assert!(std::mem::size_of::<FuncErrorFlightCard>() == 12);                                             // | || [A.1] CAL_FC    ||
const _: () = assert!(std::mem::size_of::<FuncErrorProofSheet>() == 16);                                             // | || [A.1] CAL_PS    ||
/** Certifies Stage-1 `functional/error` compile-time invariants cleanly. */                                         // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn func_error_static_proof() -> bool {                                                                     // | || [A.1] FN_SP     ||
    FUNC_ERROR_REV == 5 && FUNC_ERROR_SEALED == 1                                                                    // | || [A.1] SP_RET0   ||
        && FUNC_ERROR_BIT == 0x01 && ERROR_RUNG_BATON == 0x0002                                                    // ==| || [A.1] SP_RET    ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Runtime Self-Audit) | Z=0 VALIDATE ]--------------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies `functional_error_receipt()` earns exact `0x01` baton cleanly.                             | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Stage-1 error surface screening holds before converging into `0x3F`.                       | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - `func_error_self_audit` evaluates `functional_error_receipt()`.                                     | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Runtime Func-Error Self-Audit ([MIN/REQ]) ]-------------------------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `func_error_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/** Runs Stage-1 `functional/error` self-audit confirming receipt earns `0x01`. */                                   // | || [A.2] DOC_SA    ||
#[must_use]                                                                                                          // | || [A.2] MU_SA     ||
pub fn func_error_self_audit() -> bool {                                                                             // | || [A.2] FN_SA     ||
    let r = functional_error_receipt();                                                                              // | || [A.2] SA_R      ||
    func_error_static_proof() && r.earned_baton == FUNC_ERROR_BIT && r.t4_verdict == 1                             // ==| || [A.2] SA_RET    ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate | Z=0 TRIAD ]------------------------------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Grades `functional/error` verdict into quad-state T4 weight (`+1/0/-1/-2`).                         | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Feeds Block 4 `A.5` `func_error_proof_sheet` cleanly.                                               | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - `const fn func_error_triad_gate`.                                                                   | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `func_error_triad_gate` ([MIN/REQ]) ]-------------------------------------------------------------- | || [A.3.1] GATE    ||
// || | - - [ Group A.3.1.a: `func_error_triad_gate` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/** Grades Stage-1 `functional/error` T4 verdict (`+1/0/-1/-2`). */                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub const fn func_error_triad_gate(t4: i8) -> i8 { eval_func_error_status(t4) as i8 }                              // ==| || [A.3] FN_TG     ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=pins@R20 | A.2=self_audit@R10 | A.3=triad_gate@R15 | A.4=four_sec_tests@R5                       | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Always Pass/Never Fail/Assertions/Emergence Tests | Z=0 UNIT ]--------------------+ || [A.4] UNIT      ||
// || | DOC: WHAT - Executes 4 live `#[test]` probes verifying Sec 1..4 of `omniscaffold::error` surface.               | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Screens Tryte5 trunks, DAR tickets, formatters & Rung-1 hub baton under `cargo test`.               | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Four `#[test]` functions covering Sec 1..4 + `func_error_proof_sheet`.                              | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Func-Error Tests ([STD]) ]------------------------------------------------------------ | || [A.4.1] TESTS   ||
// || | - - [ Group A.4.1.a: Sec 1..4 Func-Error `#[test]` Cases ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[test]                                                                                                              // | || [A.4] T1_AT     ||
fn sec1_always_pass_error_trunks_and_codes() { assert_eq!(probe_func_error_sec1(), 1); }                             // | || [A.4] T1_FN     ||
#[test]                                                                                                              // | || [A.4] T2_AT     ||
fn sec2_never_fail_quarantine_dar_ticket_exits_2() { assert_eq!(probe_func_error_sec2(), 1); }                       // | || [A.4] T2_FN     ||
#[test]                                                                                                              // | || [A.4] T3_AT     ||
fn sec3_limits_text_json_and_log_formatters() { assert_eq!(probe_func_error_sec3(), 1); }                            // | || [A.4] T3_FN     ||
#[test]                                                                                                              // | || [A.4] T4_AT     ||
fn sec4_emerge_error_hub_baton_and_proof_sheet() {                                                                   // | || [A.4] T4_FN     ||
    assert_eq!(probe_func_error_sec4(), 1);                                                                          // | || [A.4] T4_A1     ||
    let sheet = func_error_proof_sheet();                                                                            // | || [A.4] T4_SH     ||
    assert_eq!(sheet.earned_baton, FUNC_ERROR_BIT);                                                                  // | || [A.4] T4_A2     ||
    assert!(func_error_self_audit());                                                                                // | || [A.4] T4_A3     ||
}                                                                                                                    // | || [A.4] T4_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16B Func-Error Proof Sheet Synthesizer | Z=0 PROOF ]--------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16-byte `FuncErrorProofSheet` certifying Stage-1 `functional/error` (`0x01`).           | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 5 Flight Card & commit gate cleanly.                                                  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `functional_error_receipt()` once and packs 16B POD.                                      | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: `func_error_proof_sheet` ([MIN/REQ]) ]------------------------------------------------------------- | || [A.5.1] SYNTH   ||
// || | - - [ Group A.5.1.a: `func_error_proof_sheet` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
/** Synthesizes [`FuncErrorProofSheet`] certifying `functional/error` (`0x01`). */                                   // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn func_error_proof_sheet() -> FuncErrorProofSheet {                                                             // | || [A.5] FN_PS     ||
    let s1 = if func_error_static_proof() { 1 } else { -2 };                                                         // | || [A.5] PS_S1     ||
    let r = functional_error_receipt();                                                                              // | || [A.5] PS_R      ||
    let s2 = r.sec2_validate;                                                                                        // | || [A.5] PS_S2     ||
    let s3 = func_error_triad_gate(r.t4_verdict);                                                                    // | || [A.5] PS_S3     ||
    let s4 = r.sec4_emerge;                                                                                          // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let ok = s1 > 0 && t4 > 0;                                                                                       // | || [A.5] PS_OK     ||
    FuncErrorProofSheet {                                                                                            // | || [A.5] PS_LIT    ||
        earned_baton: if ok { FUNC_ERROR_BIT } else { 0 },                                                           // | || [A.5] PS_BTN    ||
        criteria_mask: if ok { 0x000F } else { 0 },                                                                  // | || [A.5] PS_MSK    ||
        escalation_code: if ok { 0 } else { 111 },                                                                   // | || [A.5] PS_ESC    ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_SECS   ||
        validity: if s1 > 0 && s2 > 0 { 1 } else { -2 }, soundness: s3, t4_verdict: t4, reserved: 0,                 // | || [A.5] PS_TAIL   ||
    }                                                                                                              // ==| || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms error diagnostics & DAR exit codes behave cleanly at Stage 1.                 : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Synthesizes 16B `FuncErrorProofSheet` releasing Stage-1 bit `0x01`.              : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Tier-1 `rust_audit.unit_test` over `src/error/`.               : || [A.6] ENGINE    ||
// ||   : @audit_contract class=rust_audit.unit_test | archetype=rust_unit_suite | domain=tests | subsystems=3          : || [A.6] CONTR_1   ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=5 | self_audit=true             : || [A.6] CONTR_2   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Flight Card     : `func_error_flight_card`, `is_func_error_ready` & status.         | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors  : `project_func_error_rail_label`, `project_func_error_tryte5`.     | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Suite Seal      : `FUNC_ERROR_MODULE_ID`, `FUNC_ERROR_CLOSING_SEALED`.              | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate     : `can_commit_func_error`, `commit_func_error_baton`.               | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd  : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card & Readiness Probe | Z=0 EXEC ]-------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Synthesizes 12B `FuncErrorFlightCard` from Block 4 `func_error_proof_sheet` once (`1x`).            | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Certifies Stage-1 `functional/error` (`0x01`) cleanly for `tests/functional/main.rs`.               | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `func_error_flight_card`, `is_func_error_ready` & `func_error_status`.                              | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Stage-1 Error Flight Card & Readiness ([MIN/REQ]) ]------------------------------------------------ | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: `func_error_flight_card`, `is_func_error_ready` & `func_error_status` ] - - - - - - - - -  | || [GRP] C.1.1.a   ||
/** Populates a 12-byte [`FuncErrorFlightCard`] from `func_error_proof_sheet` (`1x`). */                             // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn func_error_flight_card() -> FuncErrorFlightCard {                                                             // | || [C.1] FN_FC     ||
    let ps = func_error_proof_sheet();                                                                               // | || [C.1] FC_PS     ||
    FuncErrorFlightCard {                                                                                            // | || [C.1] FC_LIT    ||
        static_asserts: 5, unit_tests: 4, macro_cpi: ps.sec2_validate, micro_si: ps.t4_verdict,                      // | || [C.1] FC_MID    ||
        sections: 4, reserved: 0,                                                                                    // | || [C.1] FC_END    ||
    }                                                                                                              // ==| || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/** Returns `true` when Stage-1 `functional/error` earns `0x01` cleanly. */                                          // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_func_error_ready() -> bool { func_error_proof_sheet().earned_baton == FUNC_ERROR_BIT }                   // ==| || [C.1] FN_RDY    ||
/** Returns `"READY"` or `"UNAVAILABLE"` for Stage-1 error diagnostics. */                                           // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn func_error_status() -> &'static str {                                                                         // | || [C.1] FN_STS0   ||
    if is_func_error_ready() { "READY" } else { "UNAVAILABLE" }                                                    // ==| || [C.1] FN_STS    ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `FuncErrorFlightCard` onto Double-Rail labels and Tryte5 sentinel octets.                  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe-stop Halt precedence keeps broken error trunks from entering Stage-1 convergence.              | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - `const fn` projectors `project_func_error_rail_label` & `project_func_error_tryte5`.                | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Quad-State Exits & Tryte5 Projectors ([MIN/REQ]) ]------------------------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: `project_func_error_rail_label` & `project_func_error_tryte5` ] - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Stage-1 error surface verified; domain bit `0x01` earned )                          | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Error suite resting cleanly at standby )                                            | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Closing <-- Audit <-- Body: surface error probe mismatch caught cleanly )           | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Static ABI caliper or Rung-1 seal mismatch tripped )                                | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/** Projects [`FuncErrorFlightCard`] onto its Double-Rail posture label. */                                          // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_func_error_rail_label(card: &FuncErrorFlightCard) -> &'static str {                             // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= -2 || card.micro_si <= -2 { "TRIP:HALT" }                                                   // | || [C.2] PRL_H     ||
    else if card.micro_si < 0 { "THROW:ROLLBACK" }                                                                   // | || [C.2] PRL_R     ||
    else if card.micro_si == 0 { "CLEAR:AWAIT" }                                                                     // | || [C.2] PRL_A     ||
    else { "CLEAR:PROCEED" }                                                                                       // ==| || [C.2] PRL_P     ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/** Projects [`FuncErrorFlightCard`] onto its Tryte5 verdict byte (`243..=246`). */                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_func_error_tryte5(card: &FuncErrorFlightCard) -> u8 {                                           // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= -2 || card.micro_si <= -2 { 243 }                                                           // | || [C.2] PT5_H     ||
    else if card.micro_si < 0 { 244 }                                                                                // | || [C.2] PT5_R     ||
    else if card.micro_si == 0 { 245 }                                                                               // | || [C.2] PT5_A     ||
    else { 246 }                                                                                                   // ==| || [C.2] PT5_P     ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Immutable Suite Seal & Ledger Anchor | Z=0 RECORD ]-------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Locks canonical module ID & closing seal constant for `tests/functional/error/mod.rs`.              | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors Stage-1 error domain identity cleanly.                                                      | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Static constants aligned to Block 1 `@id` and `FUNC_ERROR_SEALED`.                                  | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Suite Seal & Anchor ([STD]) ]---------------------------------------------------------------------- | || [C.3.1] SEAL    ||
// || | - - [ Group C.3.1.a: `FUNC_ERROR_MODULE_ID` & `FUNC_ERROR_CLOSING_SEALED` ] - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/** Canonical OmniCode module identifier for `tests/functional/error/mod.rs`. */                                     // | || [C.3] DOC_ID    ||
pub const FUNC_ERROR_MODULE_ID: &str =                                                                               // | || [C.3] SEAL_ID0  ||
    "omnicode.track7.validator.omniscaffold.tests.functional.error";                                                 // | || [C.3] SEAL_ID   ||
/** Compile-time closing seal bit (`1`). */                                                                          // | || [C.3] DOC_SL    ||
pub const FUNC_ERROR_CLOSING_SEALED: u32 = FUNC_ERROR_SEALED;                                                      // ==| || [C.3] SEALED    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Guarded Baton Pass-On Gate & Closing Contract | Z=0 COMMIT ]----------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces guarded Stage-1 bit `0x01` commit and pins `@closing_contract`.                            | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Prevents Stage-1 error bit release unless all 4 probes pass cleanly.                                | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `const fn can_commit_func_error` + `commit_func_error_baton`.                                       | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Guarded Commit & Baton Pass-On ([STD]) ]----------------------------------------------------------- | || [C.4.1] GATE    ||
// || | - - [ Group C.4.1.a: `can_commit_func_error` & `commit_func_error_baton` ] - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/** Returns `true` strictly when [`FuncErrorFlightCard`] clears (`+1:PROCEED`). */                                   // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_func_error(card: &FuncErrorFlightCard) -> bool {                                             // | || [C.4] FN_CAN    ||
    FUNC_ERROR_CLOSING_SEALED == 1 && card.macro_cpi > 0 && card.micro_si > 0                                      // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/** Commits `Ok(0x01)` on clean Stage-1 error proof, else `Err(micro_si)`. */                                        // | || [C.4] DOC_CMT   ||
pub const fn commit_func_error_baton(card: &FuncErrorFlightCard) -> Result<u32, i8> {                                // | || [C.4] FN_CMT    ||
    if can_commit_func_error(card) { Ok(FUNC_ERROR_BIT) } else { Err(card.micro_si) }                              // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | @closing_contract class=rust_closing.unit_test | archetype=rust_test_suite | role=unit_test_suite               | || [C.4] CONTR_1   ||
// || | @closing_contract+ lifecycle=test_harness | flight_card=true | readiness_probe=true | module_id=true            | || [C.4] CONTR_2   ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, Four Voices & ALGO-02 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms error diagnostics & DAR exit codes stay honest from Stage 1 onward.           : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Releases Stage-1 bit `0x01` cleanly into `tests/functional/main.rs`.             : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Tier-1 `functional/error` reconciled on Job 9:20 / Job 13:10.           : || [C.5] ENGINE    ||
// ||   :   [witness_proceed] CLEAR:PROCEED - Stage-1 error surface & Rung-1 `0x0002` verified (`0x01`).                : || [C.5] W_PROCEED ||
// ||   :   [witness_await]   CLEAR:AWAIT   - Stage-1 error probe resting cleanly at standby.                           : || [C.5] W_AWAIT   ||
// ||   :   [witness_rollback] THROW:ROLLBACK - Error trunk, DAR ticket, or formatter surface mismatch caught.          : || [C.5] W_ROLL    ||
// ||   :   [witness_halt]    TRIP:HALT     - Static ABI caliper or Rung-1 seal mismatch halted fail-closed.            : || [C.5] W_HALT    ||
// ||   :   @scripture_third_key Romans 15:14 (open:WEB) [C116.137[0+--+]]                                              : || [C.5] 3RD_KEY   ||
// ||   :   "I myself am also persuaded about you, my brothers, that you yourselves are full of goodness, filled        : || [C.5] 3RD_TXT   ||
// ||   :   with all knowledge, able also to admonish others."                                                          : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+