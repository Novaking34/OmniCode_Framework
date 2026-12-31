// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Tier-3 Integrated Runner (`0x0FFE`)     | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, Tier-3 integrated runner chassis & seams. | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Integrated-Runner Identity ] - - - - - - - - - - - - - - -   | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omnicheck/tests/integrated/main.rs                                                     | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.tests.integrated                                             | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Verification Floor - Tier-3 Integrated Convergence Runner (`0x0FFE`)                     | || [M.2] LAYER     ||
// || | @archetype     rust_unit_test | verification_probe | std_only | zero_deps | zero_unsafe | tier_1_working        | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_unit_test ] | Option A 143+1 LF = 144 B | Rust 2024                        | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-21                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-29                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Runner Seams ([MIN/REQ]) ]---------------------------------- | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Track 7 Verification Floor (`integrated_tests` Stage-3 Convergence Runner)              | || [M.4] SYSTEM    ||
// || | @role          Mount 8 Integrated Domains & Converge All 8 Suites Into Stage-3 Baton `0x0FFE`                   | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Tier-3 Integrated Runner)                         | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(I) over 8 registered domains (`0x0002|..|0x0800 == 0x0FFE`, 88 coded links)                    | || [M.5] SCALE     ||
// || | @format        rust_vault_unit_test                                                                             | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x0002 (error) | IDEAL=0x0FFE (8 suites) | MAX=8 Domains                    | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests class:rust_metadata.unit_test schema_tier:standard                                  | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: integrated/{error,common,core,rules,scripture,fmt,cli,auditors} | uses: common               | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Converges Stage-3 receipts (`0x0FFE`, 88 links) and certifies Tier-4 advancement.             | || [M.6] INVAR 2   ||
// || |                3. Converges all 8 domains incl. Rung-9 `cli` (`0x0800`), `fmt` & 3-wing `auditors`.             | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Psalms 122:3                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "Jerusalem is builded as a city that is compact together:"                                                  : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web 1 Corinthians 3:14                                                                             : || [Z:-1] WEB (+1) ||
// ||   :   "If any man's work remains which he built on it, he will receive a reward."                                 : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C66.54[-+---]] (Psalms 122:3) | [C116.236[+++-+]] (1 Corinthians 3:14) dual-witness coords    : || [Z:-1] ANCHOR   ||
// ||   : @principle     Compact cross-module pipelines converge into Stage-3 baton 0x003E before live binary trials    : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:da77829824320b69dfdf5b7c:aaa0d01a65c782711e150a75e3dbfca4c189c56e3fed1ec4      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Runs every cross-module integration check from one clean entry point so cooperating  : || [M.8] HUMAN     ||
// ||   :     subsystems prove their teamwork before compiled CLI subprocesses run over the live repository.            : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Mounts `common`, `error`, `common_int`, `core`, `rules`, `scripture`, `fmt`,   : || [M.8] INTERMED  ||
// ||   :     `cli`, and `auditors`, converging Rung `1..9` & Wing-7A Stage-3 filter receipts into baton `0x0FFE`.      : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Tier-3 Clean Water Filter runner uniting Rungs `1..9` & Wing-7A       : || [M.8] ENGINE    ||
// ||   :     (`0x0002|..|0x0740|0x0800 == 0x0FFE`, `88` links) ahead of Tier-4 `system_tests`.                         : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.unit_test | modules=10 | tags=24 | seal=V2 | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, integrated-runner ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2. : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Tier-3 Integrated Runner Mounts   | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Imports | O.3 Pins | O.4 Status & PODs | O.5 Model | O.6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Integrated Runner Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.unit_test : Tier-3 integrated binary entrypoint converging 8 domain suites (`0x0FFE`).  | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Suite Rustdoc & Allow: Closed `/*! ... */` docs + `#![allow(dead_code)]`.                  | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Domain Mounts        : Mounts `common`, `error..scripture`, `fmt`, `cli`, and `auditors`.  | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Runner Pins & Mask   : Rev 5, tier `3`, `0x0FFE` Stage-3 baton, 88 links & 8 domains.      | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Status & Proof PODs  : `IntRunnerStatus`, 12B FlightCard & 16B ProofSheet.                 | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Runner Multi-Line Rustdoc & Dead-Code Allowance | Z=0 THRESHOLD ]--------------------------------------+ || [O.1] SUITE_DOC ||
// || | DOC: WHAT - Documents the Tier-3 Integrated Cargo test binary (`integrated_tests`) entrypoint.                  | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Unifies all 8 integrated domains and proves Stage-3 Clean Water Filter convergence (`0x0FFE`).      | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed `/*! ... */` multi-line docs + `#![allow(dead_code)]` cleanly inside `O.1.1`.                | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Documentation & Allow Latch ([MIN/REQ]) ]---------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Integrated Runner Header & Clean Water Filter Convergence ] - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Track 7 Tier-3 Integrated pipeline test binary entrypoint (`0x0FFE` Stage-3 convergence).
 *
 * # Clean Water Filter Stage 3
 * Converges Stage-3 receipts from `error` (`0x0002`), `common_int` (`0x0004`), `core` (`0x0008`),
 * `rules` (`0x0010`), `scripture` (`0x0020`), `fmt` (`0x0080`), 3-wing `auditors` (`0x0740`),
 * and `cli` (`0x0800`), advancing cleanly into Tier-4 `FILTER_TIER_SYSTEM`.
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
#![allow(dead_code, unused_imports)]                                                                               // ==| || [PIN] ALLOW_DC  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Shared Harness & Integrated Domain Module Mounts | Z=0 FIREWALL ]--------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Mounts `common` workbench plus all 8 Tier-3 integrated domain suites (`error..auditors`).           | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `tests/integrated/main.rs` as the single Cargo binary for Tier 3 (`integrated`).              | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit `#[path = ...]` & folder `mod` mounts confined strictly to `O.2.1`.                        | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Workbench & Eight Integrated Domain Mounts ([MIN/REQ]) ]------------------------------------------- | || [O.2.1] TARGET  ||
// || | - - [ Group O.2.1.a: Shared Workbench & Eight Converged Integrated Domain Suites ] - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
#[path = "../common/mod.rs"]                                                                                         // | || [O.2] P_COMMON  ||
mod common;                                                                                                          // | || [O.2] M_COMMON  ||
mod error;                                                                                                           // | || [O.2] M_ERROR   ||
#[path = "common/mod.rs"]                                                                                            // | || [O.2] P_CINT    ||
mod common_int;                                                                                                      // | || [O.2] M_CINT    ||
mod core;                                                                                                            // | || [O.2] M_CORE    ||
mod rules;                                                                                                           // | || [O.2] M_RULES   ||
mod scripture;                                                                                                       // | || [O.2] M_SCR     ||
mod fmt;                                                                                                             // | || [O.2] M_FMT     ||
mod cli;                                                                                                             // | || [O.2] M_CLI     ||
mod auditors;                                                                                                        // | || [O.2] M_AUD     ||
use crate::common::{                                                                                                 // | || [O.2] USE_C0    ||
    CleanWaterFilterReceipt, FILTER_TIER_INTEGRATED, FILTER_TIER_SYSTEM, assert_proof_released,                      // | || [O.2] USE_C1    ||
    can_advance_filter_stage, make_filter_receipt,                                                                   // | || [O.2] USE_C2    ||
};                                                                                                                   // | || [O.2] USE_CE    ||
use omnicheck::error::Tryte5Trunk;                                                                                 // ==| || [O.2] USE_T5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Tier-3 Runner Pins, Baton & Domain Roster | Z=0 PINS ]---------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, macro tier `3`, Stage-3 expected baton `0x0FFE`, 88 links & 8 domains.                 | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Proves all 8 upgraded integrated suites converge cleanly across Rungs 1..9 & Wing 7A.               | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Checked statically in Block 4 `A.1` const assertions before any runtime test executes.              | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Runner Revision, Stage-3 Baton & Domain Roster ([MIN/REQ]) ]--------------------------------------- | || [O.3.1] VECTORS ||
// || | - - [ Group O.3.1.a: Tier-3 Integrated Runner Constants ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/** Tier-3 integrated runner ABI revision pin (`Rev 5`). */                                                          // | || [O.3] DOC_REV   ||
pub const INT_RUNNER_REV: u32 = 5;                                                                                 // ==| || [PIN] REV=5     ||
/** Macro altitude tier identifier (`3` = Tier-3 Integrated Pipelines). */                                           // | || [O.3] DOC_TIER  ||
pub const SUITE_TIER: u8 = 3;                                                                                      // ==| || [PIN] TIER=3    ||
/**
 * Cumulative Stage-3 integrated baton (`0x0002|..|0x0740|0x0800 == 0x0FFE`).
 *
 * # Value & Invariants
 * Unites Rungs `1..5` (`0x003E`), Wing 7A `fmt` (`0x0080`), 3-wing `auditors` (`0x0740`),
 * and Rung 9 `cli` (`0x0800`).
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const INT_STAGE3_EXPECTED_BATON: u32 = 0x0FFE;                                                                 // ==| || [PIN] BTN=0FFE  ||
/**
 * Total coded links across Rung `1..5`, `fmt` (`8`), `auditors` (`32`), & `cli` (`12`) = `88`.
 *
 * # Value & Invariants
 * Verified against `int_runner_filter_receipt().error_code_links` in Block 4 `A.4` Sec 3.
 */                                                                                                                  // | || [O.3] DOC_LNK   ||
pub const INT_STAGE3_EXPECTED_LINKS: u16 = 88;                                                                     // ==| || [PIN] LNK=88    ||
/** Registered domain modules mounted inside Tier-3 integrated testing (`8`). */                                     // | || [O.3] DOC_DOM   ||
pub const DOMAINS: [&str; 8] = [                                                                                     // | || [PIN] DOM_0     ||
    "error", "common", "core", "rules", "scripture", "fmt", "cli", "auditors",                                       // | || [PIN] DOM_1     ||
];                                                                                                                 // ==| || [PIN] DOMAINS   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Integrated Runner Status, 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]----------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `IntRunnerStatus`, 12B `IntRunnerFlightCard` & 16B `IntRunnerProofSheet` PODs.              | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees uniform C-ABI proof telemetry for the entire Tier-3 integrated binary.                   | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(i8)]` enum + `#[repr(C)]` zero-padding PODs pinned statically in Block 4 `A.1`.             | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Integrated Runner Status Enum & Proof PODs ([STD]) ]----------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: IntRunnerStatus, 12B Flight Card & 16B Proof Sheet ] - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/** Quad-state T4 outcome for the Tier-3 integrated runner convergence (`+1/0/-1/-2`). */                            // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum IntRunnerStatus {                                                                                           // | || [O.4] ST_DEF    ||
    /** All 8 upgraded integrated folders converged into `0x0FFE` (`+1:PROCEED`). */                                 // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Runner resting cleanly at standby (`0:AWAIT`). */                                                            // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** One or more Stage-3 integrated suites failed convergence (`-1:ROLLBACK`). */                                 // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Self-audit or compile-time seal invariant tripped (`NULL:HALT`). */                                          // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/** Fixed 12-byte `#[repr(C)]` zero-padding Tier-3 Integrated Runner Flight Card POD. */                             // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct IntRunnerFlightCard {                                                                                     // | || [O.4] FC_DEF    ||
    /** Count of static assertions pinned in Block 4 (`5`). */                                                       // | || [O.4] FC_F1     ||
    pub static_asserts: u32,                                                                                         // | || [POD] ASSERTS   ||
    /** Count of live `#[test]` cases hosted in Block 4 (`4`). */                                                    // | || [O.4] FC_F2     ||
    pub unit_tests: u32,                                                                                             // | || [POD] TESTS     ||
    /** Macro CPI- rail ground clarity (`+1` clear, `-2` trip). */                                                   // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /** Micro -SI rail runner verdict (`+1`, `0`, `-1`, `-2`). */                                                    // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /** Count of canonical sections (`4`). */                                                                        // | || [O.4] FC_F5     ||
    pub sections: u8,                                                                                                // | || [POD] SECS      ||
    /** Explicit zero alignment pad byte locking exact 12-byte ABI size. */                                          // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/** Fixed 16-byte `#[repr(C)]` zero-padding Tier-3 Integrated Runner Proof Sheet POD. */                             // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct IntRunnerProofSheet {                                                                                     // | || [O.4] PS_DEF    ||
    /** Earned Stage-3 baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`). */                             // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold). */                               // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else runner DAR subcode (`1` or `2`). */                                                    // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 static calipers verdict (`+1` or `-2`). */                                                         // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 self-audit verdict (`+1` or `-2`). */                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 live convergence receipt verdict (`+1`, `0`, `-1`, or `-2`). */                                    // | || [O.4] PS_F6     ||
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
// ||   : For Everyday Builders: Runs every Stage-3 integrated domain from one clean entry point before system tests.   : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Mounts 8 integrated domains (`error..scripture`, `fmt`, `cli`, `auditors`) &     : || [O.5] INTERMED  ||
// ||   :   locks `INT_STAGE3_EXPECTED_BATON = 0x0FFE` (`88` links) before Block 3 converges all 8 pipeline receipts.   : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Tier-3 Clean Water Filter convergence binary anchoring         : || [O.5] ENGINE    ||
// ||   :   Stage-3 (`0x0002|..|0x0740|0x0800 == 0x0FFE`) advancement into Tier-4 `system_tests`.                       : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.unit_test | zero_deps=true | zero_unsafe=true | repr_c=true                : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Stage-3 Clean Water Filter Convergence    | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Domains | [B.2] Baton Rollup | [B.3] Filter Receipt | [B.4] WHY/Gate         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] rust_body.unit_test : Stage-3 convergence oracle uniting 8 upgraded integrated suites (`0x0FFE`).     | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Domain Roster    : `int_runner_domain_count` & `int_runner_has_domain` lookup helpers.       | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Baton Rollup     : `int_runner_stage3_baton` converging all 8 Stage-3 suites (`0x0FFE`).     | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Filter Receipt   : `int_runner_filter_receipt` & `eval_int_runner_status` (`88` links).      | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY : Strict zero-`#[test]` Body boundary + `@body_contract`.                   | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Registered Integrated Domain Roster Helpers | Z=0 ROSTER ]------------------------------------+ || [B.1] ROSTER    ||
// || | DOC: WHAT - Exposes domain count (`8`) and membership queries over `DOMAINS`.                                   | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps all 8 registered Stage-3 integrated domains explicit inside `DOMAINS`.                        | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Pure stack queries over `DOMAINS: [&str; 8]` cleanly inside `B.1.1`.                                | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Domain Count & Membership Helpers ([MIN/REQ]) ]---------------------------------------------------- | || [B.1.1] NOM_FNS ||
// || | - - [ Group B.1.1.a: Registered Tier-3 Domain Queries ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Returns the count of Tier-3 integrated domains mounted by this runner (`8`).
 */                                                                                                                  // | || [B.1] DOC_DC    ||
#[must_use]                                                                                                          // | || [B.1] MU_DC     ||
pub const fn int_runner_domain_count() -> usize {                                                                    // | || [B.1] FN_DC     ||
    DOMAINS.len()                                                                                                    // | || [B.1] DC_RET    ||
}                                                                                                                    // | || [B.1] FN_DCE    ||
/**
 * Returns `true` if `name` is present in the Tier-3 [`DOMAINS`] roster.
 */                                                                                                                  // | || [B.1] DOC_HD    ||
#[must_use]                                                                                                          // | || [B.1] MU_HD     ||
pub fn int_runner_has_domain(name: &str) -> bool {                                                                   // | || [B.1] FN_HD     ||
    DOMAINS.contains(&name)                                                                                          // | || [B.1] HD_RET    ||
}                                                                                                                    // | || [B.1] FN_HDE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Stage-3 Cumulative Folder Baton Rollup (`0x0FFE`) | Z=0 ROLLUP ]----------------------------+ || [B.2] ROLLUP    ||
// || | DOC: WHAT - Rolls `error`, `common_int`, `core`, `rules`, `scripture`, `fmt`, `auditors` & `cli` (`0x0FFE`).    | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures all 8 Rung-1..9 + Wing-7A integrated pipelines earn their baton and clear Tier 4.           | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Evaluates each suite receipt once and ORs `earned_baton` only when `can_advance_filter_stage` ok.   | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Eight-Suite Stage-3 Baton Aggregator ([MIN/REQ]) ]------------------------------------------------- | || [B.2.1] FAULT_FN||
// || | - - [ Group B.2.1.a: Clean Water Filter Stage-3 Baton Convergence ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * Converges all 8 Stage-3 integrated suite batons (`0x0FFE`).
 *
 * # Returns
 * Bitwise OR of all 8 converged Stage-3 pipeline receipts advancing toward `FILTER_TIER_SYSTEM`.
 */                                                                                                                  // | || [B.2] DOC_BT    ||
#[must_use]                                                                                                          // | || [B.2] MU_BT     ||
pub fn int_runner_stage3_baton() -> u32 {                                                                            // | || [B.2] FN_BT     ||
    let r_err = error::int_error_filter_receipt();                                                                   // | || [B.2] BT_ER     ||
    let r_com = common_int::int_common_filter_receipt();                                                             // | || [B.2] BT_CM     ||
    let r_cor = core::int_core_filter_receipt();                                                                     // | || [B.2] BT_CR     ||
    let r_rul = rules::int_rules_filter_receipt();                                                                   // | || [B.2] BT_RL     ||
    let r_scr = scripture::int_scripture_filter_receipt();                                                           // | || [B.2] BT_SC     ||
    let r_fmt = fmt::int_fmt_filter_receipt();                                                                       // | || [B.2] BT_FM     ||
    let r_aud = auditors::int_auditors_filter_receipt();                                                             // | || [B.2] BT_AU     ||
    let r_cli = cli::int_cli_filter_receipt();                                                                       // | || [B.2] BT_CL     ||
    let mut baton: u32 = 0;                                                                                          // | || [B.2] BT_0      ||
    if can_advance_filter_stage(&r_err, FILTER_TIER_SYSTEM) { baton |= r_err.earned_baton; }                         // | || [B.2] BT_1      ||
    if can_advance_filter_stage(&r_com, FILTER_TIER_SYSTEM) { baton |= r_com.earned_baton; }                         // | || [B.2] BT_2      ||
    if can_advance_filter_stage(&r_cor, FILTER_TIER_SYSTEM) { baton |= r_cor.earned_baton; }                         // | || [B.2] BT_3      ||
    if can_advance_filter_stage(&r_rul, FILTER_TIER_SYSTEM) { baton |= r_rul.earned_baton; }                         // | || [B.2] BT_4      ||
    if can_advance_filter_stage(&r_scr, FILTER_TIER_SYSTEM) { baton |= r_scr.earned_baton; }                         // | || [B.2] BT_5      ||
    if can_advance_filter_stage(&r_fmt, FILTER_TIER_SYSTEM) { baton |= r_fmt.earned_baton; }                         // | || [B.2] BT_6      ||
    if can_advance_filter_stage(&r_aud, FILTER_TIER_SYSTEM) { baton |= r_aud.earned_baton; }                         // | || [B.2] BT_7      ||
    if can_advance_filter_stage(&r_cli, FILTER_TIER_SYSTEM) { baton |= r_cli.earned_baton; }                         // | || [B.2] BT_8      ||
    baton                                                                                                          // ==| || [B.2] BT_RET    ||
}                                                                                                                    // | || [B.2] FN_BTE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Stage-3 Runner Filter Receipt & Status Evaluator | Z=0 ORACLE ]-------------------------------+ || [B.3] ORACLE    ||
// || | DOC: WHAT - Synthesizes 16B `int_runner_filter_receipt()` (`0x0FFE`, 88 links) & evaluates status.              | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Certifies that all 8 upgraded integrated pipelines are clean before Tier-4 system tests begin.      | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Sums 88 coded links across 8 suites and verifies `can_advance_filter_stage` toward Tier 4.          | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Stage-3 Runner Receipt Synthesizer & Status Selector ([MIN/REQ]) ]--------------------------------- | || [B.3.1] ORACLE_F||
// || | - - [ Group B.3.1.a: Clean Water Filter Stage-3 Receipt (`0x0FFE`) & Evaluator ] - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Converges all 8 upgraded Stage-3 integrated pipelines into one [`CleanWaterFilterReceipt`].
 *
 * # Returns
 * Stage-3 receipt (`tier_rank = 3`, `earned_baton = 0x0FFE`, `error_code_links = 88`).
 */                                                                                                                  // | || [B.3] DOC_FR    ||
#[must_use]                                                                                                          // | || [B.3] MU_FR     ||
pub fn int_runner_filter_receipt() -> CleanWaterFilterReceipt {                                                      // | || [B.3] FN_FR     ||
    let r_err = error::int_error_filter_receipt();                                                                   // | || [B.3] FR_ER     ||
    let r_com = common_int::int_common_filter_receipt();                                                             // | || [B.3] FR_CM     ||
    let r_cor = core::int_core_filter_receipt();                                                                     // | || [B.3] FR_CR     ||
    let r_rul = rules::int_rules_filter_receipt();                                                                   // | || [B.3] FR_RL     ||
    let r_scr = scripture::int_scripture_filter_receipt();                                                           // | || [B.3] FR_SC     ||
    let r_fmt = fmt::int_fmt_filter_receipt();                                                                       // | || [B.3] FR_FM     ||
    let r_aud = auditors::int_auditors_filter_receipt();                                                             // | || [B.3] FR_AU     ||
    let r_cli = cli::int_cli_filter_receipt();                                                                       // | || [B.3] FR_CL     ||
    let mut baton: u32 = 0;                                                                                          // | || [B.3] FR_B0     ||
    if can_advance_filter_stage(&r_err, FILTER_TIER_SYSTEM) { baton |= r_err.earned_baton; }                         // | || [B.3] FR_B1     ||
    if can_advance_filter_stage(&r_com, FILTER_TIER_SYSTEM) { baton |= r_com.earned_baton; }                         // | || [B.3] FR_B2     ||
    if can_advance_filter_stage(&r_cor, FILTER_TIER_SYSTEM) { baton |= r_cor.earned_baton; }                         // | || [B.3] FR_B3     ||
    if can_advance_filter_stage(&r_rul, FILTER_TIER_SYSTEM) { baton |= r_rul.earned_baton; }                         // | || [B.3] FR_B4     ||
    if can_advance_filter_stage(&r_scr, FILTER_TIER_SYSTEM) { baton |= r_scr.earned_baton; }                         // | || [B.3] FR_B5     ||
    if can_advance_filter_stage(&r_fmt, FILTER_TIER_SYSTEM) { baton |= r_fmt.earned_baton; }                         // | || [B.3] FR_B6     ||
    if can_advance_filter_stage(&r_aud, FILTER_TIER_SYSTEM) { baton |= r_aud.earned_baton; }                         // | || [B.3] FR_B7     ||
    if can_advance_filter_stage(&r_cli, FILTER_TIER_SYSTEM) { baton |= r_cli.earned_baton; }                         // | || [B.3] FR_B8     ||
    let links = r_err.error_code_links                                                                               // | || [B.3] FR_L0     ||
        + r_com.error_code_links                                                                                     // | || [B.3] FR_L1     ||
        + r_cor.error_code_links                                                                                     // | || [B.3] FR_L2     ||
        + r_rul.error_code_links                                                                                     // | || [B.3] FR_L3     ||
        + r_scr.error_code_links                                                                                     // | || [B.3] FR_L4     ||
        + r_fmt.error_code_links                                                                                     // | || [B.3] FR_L5     ||
        + r_aud.error_code_links                                                                                     // | || [B.3] FR_L6     ||
        + r_cli.error_code_links;                                                                                    // | || [B.3] FR_L7     ||
    let s1 = if SUITE_TIER == 3 && int_runner_domain_count() == 8 { 1 } else { -1 };                                 // | || [B.3] FR_S1     ||
    let guards_ok = r_err.sec2_fail_guard > 0                                                                        // | || [B.3] FR_G0     ||
        && r_com.sec2_fail_guard > 0                                                                                 // | || [B.3] FR_G1     ||
        && r_cor.sec2_fail_guard > 0                                                                                 // | || [B.3] FR_G2     ||
        && r_rul.sec2_fail_guard > 0                                                                                 // | || [B.3] FR_G3     ||
        && r_scr.sec2_fail_guard > 0                                                                                 // | || [B.3] FR_G4     ||
        && r_fmt.sec2_fail_guard > 0                                                                                 // | || [B.3] FR_G5     ||
        && r_aud.sec2_fail_guard > 0                                                                                 // | || [B.3] FR_G6     ||
        && r_cli.sec2_fail_guard > 0;                                                                                // | || [B.3] FR_G7     ||
    let s2 = if guards_ok { 1 } else { -1 };                                                                         // | || [B.3] FR_S2     ||
    let s3 = if links == INT_STAGE3_EXPECTED_LINKS && baton == INT_STAGE3_EXPECTED_BATON {                           // | || [B.3] FR_S3A    ||
        1                                                                                                            // | || [B.3] FR_S3B    ||
    } else {                                                                                                         // | || [B.3] FR_S3C    ||
        -1                                                                                                           // | || [B.3] FR_S3D    ||
    };                                                                                                               // | || [B.3] FR_S3     ||
    let s4 = if common::is_common_ready() && baton == INT_STAGE3_EXPECTED_BATON { 1 } else { -1 };                   // | || [B.3] FR_S4     ||
    make_filter_receipt(                                                                                             // | || [B.3] FR_M0     ||
        FILTER_TIER_INTEGRATED,                                                                                      // | || [B.3] FR_M1     ||
        baton as u16,                                                                                                // | || [B.3] FR_M2     ||
        links,                                                                                                       // | || [B.3] FR_M3     ||
        INT_STAGE3_EXPECTED_BATON,                                                                                   // | || [B.3] FR_M4     ||
        s1,                                                                                                          // | || [B.3] FR_M5     ||
        s2,                                                                                                          // | || [B.3] FR_M6     ||
        s3,                                                                                                          // | || [B.3] FR_M7     ||
        s4,                                                                                                          // | || [B.3] FR_M8     ||
    )                                                                                                                // | || [B.3] FR_ME     ||
}                                                                                                                    // | || [B.3] FN_FRE    ||
/**
 * Classifies a Stage-3 runner [`CleanWaterFilterReceipt`] into [`IntRunnerStatus`].
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_int_runner_status(rcpt: &CleanWaterFilterReceipt) -> IntRunnerStatus {                             // | || [B.3] FN_EV     ||
    if rcpt.tier_rank != FILTER_TIER_INTEGRATED {                                                                    // | || [B.3] EV_H      ||
        IntRunnerStatus::Halt                                                                                        // | || [B.3] EV_HR     ||
    } else if rcpt.t4_verdict == 1 && rcpt.earned_baton == INT_STAGE3_EXPECTED_BATON {                               // | || [B.3] EV_P      ||
        IntRunnerStatus::Proceed                                                                                   // ==| || [B.3] EV_PR     ||
    } else if rcpt.t4_verdict == 0 {                                                                                 // | || [B.3] EV_A      ||
        IntRunnerStatus::Await                                                                                       // | || [B.3] EV_AR     ||
    } else {                                                                                                         // | || [B.3] EV_R      ||
        IntRunnerStatus::Rollback                                                                                    // | || [B.3] EV_RR     ||
    }                                                                                                                // | || [B.3] EV_E      ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Gathers all Stage-3 integrated pipeline results into one clear Stage-3 check.          : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Rolls all 8 pipelines (`error..auditors` + `cli`) into `0x0FFE` (`88` links)     : || [B.4] INTERMED  ||
// ||   :   strictly inside Block 3 so Block 4 owns every `#[test]` cleanly (`no_leak=true`).                           : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Tier-3 Clean Water Filter convergence binary oracle uniting Rungs 1..9  : || [B.4] ENGINE    ||
// ||   :   + Wing-7A suites and certifying `can_advance_filter_stage(..., FILTER_TIER_SYSTEM)` before Tier-4 trials.   : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.unit_test | archetype=verification_probe | subsystems=3 | zero_deps=true       : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri                                                : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTRACT++||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Integrated Runner Bench | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Integrated Runner 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]-----------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.unit_test : Stage-3 runner bench, Signal Triad, 4 `#[test]`s & 16B Proof Sheet.            | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 5 compile-time calipers pinning Rev 5, `0x0FFE`, child seals & PODs.         | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `integrated_runner_self_audit` cascading `common` + all 8 integrated suites. | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `int_runner_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP`.            | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Int Tests   : 4 live `#[test]` functions certifying `0x0FFE` Stage-3 convergence.          | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `int_runner_proof_sheet` (16B POD, 1x eval, baton `0x0FFE`).      | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`archetype=rust_unit_suite`).          | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED (`0x0FFE`) | 0:AWAIT | -1:ROLLBACK (folder failure) | NULL:HALT (caliper/audit).       | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (5 Compile-Time Calipers) | Z=0 CALIBERS ]----------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 5 compile-time assertions for Rev 5, tier `3`, `0x0FFE`, 8 suite seals & 12B/16B PODs.        | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Fails compilation immediately if any converged Stage-3 pipeline or POD size ever drifts.            | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluated by `rustc` at zero runtime cost using `std::mem::size_of` cleanly inside `A.1.1`.         | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Seal, Baton & POD Layout Calipers ([MIN/REQ]) ]--------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Five Compile-Time Tier-3 Integrated Runner Invariants ] - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(                                                                                               // | || [A.1] REV_0     ||
    INT_RUNNER_REV == 5                                                                                              // | || [A.1] REV_1     ||
        && SUITE_TIER == 3                                                                                           // | || [A.1] REV_2     ||
        && INT_STAGE3_EXPECTED_BATON == 0x0FFE                                                                       // | || [A.1] REV_3     ||
        && DOMAINS.len() == 8                                                                                        // | || [A.1] REV_4     ||
);                                                                                                                 // ==| || [A.1] REV_PIN   ||
const _: () = assert!(                                                                                               // | || [A.1] SLD_0     ||
    common::TEST_COMMON_SEALED == 1                                                                                  // | || [A.1] SLD_1     ||
        && error::INT_ERROR_SEALED == 1                                                                              // | || [A.1] SLD_2     ||
        && common_int::INT_COMMON_SEALED == 1                                                                        // | || [A.1] SLD_3     ||
        && core::INT_CORE_SEALED == 1                                                                                // | || [A.1] SLD_4     ||
        && rules::INT_RULES_SEALED == 1                                                                              // | || [A.1] SLD_5     ||
        && scripture::INT_SCRIPTURE_SEALED == 1                                                                      // | || [A.1] SLD_6     ||
        && fmt::INT_FMT_SEALED == 1                                                                                  // | || [A.1] SLD_7     ||
        && auditors::INT_AUDITORS_SEALED == 1                                                                        // | || [A.1] SLD_8     ||
        && cli::INT_CLI_SEALED == 1                                                                                  // | || [A.1] SLD_9     ||
);                                                                                                                 // ==| || [A.1] SEAL_PIN  ||
const _: () = assert!(std::mem::size_of::<IntRunnerFlightCard>() == 12);                                           // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(std::mem::size_of::<IntRunnerProofSheet>() == 16);                                           // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (IntRunnerStatus::Proceed as i8) == 1                                                                            // | || [A.1] T4_POS0   ||
        && (IntRunnerStatus::Await as i8) == 0                                                                       // | || [A.1] T4_POS1   ||
        && (IntRunnerStatus::Rollback as i8) == -1                                                                   // | || [A.1] T4_NEG0   ||
        && (IntRunnerStatus::Halt as i8) == -2                                                                       // | || [A.1] T4_NEG1   ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Cascading Runner Self-Audit) | Z=0 RUNTIME PROBE ]------------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `integrated_runner_self_audit` cascading `common` + all 8 Stage-3 pipeline self-audits.        | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guards against silent Stage-3 breakage before Tier-4 system tests advance cleanly.                  | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive cascade consumed 1x by `int_runner_proof_sheet` and Block 4 `#[test]` cases.        | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Integrated Runner Self-Audit Probe ([MIN/REQ]) ]--------------------------------------------------- | || [A.2.1] PROBE   ||
// || | - - [ Group A.2.1.a: Workbench & Eight-Folder Self-Audit Cascade ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Cascades non-destructive self-audits across `common` and all 8 upgraded integrated pipelines.
 *
 * # Returns
 * `Ok(())` when `common` and all 8 Stage-3 integrated pipelines pass self-audit.
 *
 * # Errors
 * Returns a static diagnostic string if the workbench or any converged pipeline self-audit fails.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn integrated_runner_self_audit() -> Result<(), &'static str> {                                                  // | || [A.2] SELF      ||
    if SUITE_TIER != 3 || INTEGRATED_SUITE_ID.is_empty() || DOMAINS.len() != 8 {                                     // | || [A.2] SA_PIN    ||
        return Err("[E-AUDT-0031] integrated runner invariants drifted");                                            // | || [A.2] SA_E0     ||
    }                                                                                                                // | || [A.2] SA_PINE   ||
    common::common_self_audit()?;                                                                                    // | || [A.2] SA_CMN    ||
    error::int_error_self_audit()?;                                                                                  // | || [A.2] SA_ERR    ||
    common_int::int_common_self_audit()?;                                                                            // | || [A.2] SA_CF     ||
    core::int_core_self_audit()?;                                                                                    // | || [A.2] SA_CR     ||
    rules::int_rules_self_audit()?;                                                                                  // | || [A.2] SA_RL     ||
    scripture::int_scripture_self_audit()?;                                                                          // | || [A.2] SA_SC     ||
    fmt::int_fmt_self_audit()?;                                                                                      // | || [A.2] SA_FMT    ||
    auditors::int_auditors_self_audit()?;                                                                            // | || [A.2] SA_AUD    ||
    cli::int_cli_self_audit()?;                                                                                      // | || [A.2] SA_CLI    ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `int_runner_triad_gate` (`Catch`/`Throw`/`Tripwire`) + 4-Signal Quad & `DAR_MAP`.              | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) when any converged pipeline trips before reporting Stage-3 readiness.         | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `integrated_runner_self_audit()` then evaluates `int_runner_filter_receipt()` cleanly.        | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Runner Signal Triad Gate & DAR Coordinates ([STD]) ]----------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the Stage-3 integrated runner Signal Triad gate returning [`IntRunnerStatus`].
 *
 * # Returns
 * [`IntRunnerStatus::Halt`] on self-audit error, else the evaluated Stage-3 runner status.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] TG_MU     ||
pub fn int_runner_triad_gate() -> IntRunnerStatus {                                                                  // | || [A.3] TRIAD_FN  ||
    if integrated_runner_self_audit().is_err() {                                                                     // | || [A.3] GATE_WIRE ||
        return IntRunnerStatus::Halt;                                                                                // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    let rcpt = int_runner_filter_receipt();                                                                          // | || [A.3] RC        ||
    eval_int_runner_status(&rcpt)                                                                                  // ==| || [A.3] EVAL_RET  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Integrated Runner Signal Semantics                  | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_0x0FFE@R20 | A.2=eight_pipes@R10 | A.3=triad_gate@R15 | A.4=four_sec_tests@R5                | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Live Four-Section Integrated Runner Tests | Z=0 INT_TESTS ]-----------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Executes 4 canonical Stage-3 `#[test]` cases certifying 8 domains, `0x0FFE` baton & Tier-4 gate.    | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Proves the Clean Water Filter Stage-3 binary converges cleanly before Tier-4 system binaries run.   | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Executed via `cargo test --test integrated_tests` with zero `#[test]` leakage outside Block 4.      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Stage-3 Integrated Runner Test Cases ([STD]) ]---------------------------------------- | || [A.4.1] UNIT_FNS||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[test]                                                                                                              // | || [A.4] T1_ATTR   ||
fn test_int_runner_sec1_always_pass_tier() {                                                                         // | || [A.4] SEC1_PASS ||
    assert_eq!(SUITE_TIER, 3);                                                                                       // | || [A.4] T1_TR     ||
    assert_eq!(int_runner_domain_count(), 8);                                                                        // | || [A.4] T1_CT     ||
    for dom in DOMAINS {                                                                                             // | || [A.4] T1_L0     ||
        assert!(int_runner_has_domain(dom), "missing domain: {dom}");                                                // | || [A.4] T1_L1     ||
    }                                                                                                                // | || [A.4] T1_LE     ||
    assert_eq!(int_runner_stage3_baton(), INT_STAGE3_EXPECTED_BATON);                                                // | || [A.4] T1_BT     ||
}                                                                                                                    // | || [A.4] T1_END    ||
#[test]                                                                                                              // | || [A.4] T2_ATTR   ||
fn test_int_runner_sec2_never_fail_tier_bounds() {                                                                   // | || [A.4] SEC2_FAIL ||
    assert_ne!(SUITE_TIER, 2);                                                                                       // | || [A.4] T2_T2     ||
    assert_ne!(SUITE_TIER, 4);                                                                                       // | || [A.4] T2_T4     ||
    assert!(!int_runner_has_domain("nonexistent"));                                                                  // | || [A.4] T2_DM     ||
    let bad = make_filter_receipt(FILTER_TIER_INTEGRATED, 0, 0, 0, 1, -1, 1, 1);                                     // | || [A.4] T2_BD     ||
    assert_eq!(eval_int_runner_status(&bad), IntRunnerStatus::Rollback);                                             // | || [A.4] T2_RB     ||
    assert!(!can_advance_filter_stage(&bad, FILTER_TIER_SYSTEM));                                                    // | || [A.4] T2_ADV    ||
}                                                                                                                    // | || [A.4] T2_END    ||
#[test]                                                                                                              // | || [A.4] T3_ATTR   ||
fn test_int_runner_sec3_invariants_id() {                                                                            // | || [A.4] SEC3_INV  ||
    let rcpt = int_runner_filter_receipt();                                                                          // | || [A.4] T3_RC     ||
    assert!(can_advance_filter_stage(&rcpt, FILTER_TIER_SYSTEM));                                                    // | || [A.4] T3_ADV    ||
    assert_eq!(rcpt.earned_baton, INT_STAGE3_EXPECTED_BATON);                                                        // | || [A.4] T3_BT     ||
    assert_eq!(rcpt.error_code_links, INT_STAGE3_EXPECTED_LINKS);                                                    // | || [A.4] T3_LK     ||
    assert_eq!(INTEGRATED_SUITE_ID, "omnicode.track7.validator.omnicheck.tests.integrated");                         // | || [A.4] T3_ID     ||
}                                                                                                                    // | || [A.4] T3_END    ||
#[test]                                                                                                              // | || [A.4] T4_ATTR   ||
fn test_int_runner_sec4_emergence_readiness() {                                                                      // | || [A.4] SEC4_EMER ||
    let ps = int_runner_proof_sheet();                                                                               // | || [A.4] T4_PS     ||
    let card = int_runner_flight_card();                                                                             // | || [A.4] T4_FC     ||
    assert!(integrated_runner_self_audit().is_ok());                                                                 // | || [A.4] T4_SA     ||
    assert!(common::is_common_ready());                                                                              // | || [A.4] T4_CM     ||
    assert_proof_released(ps.earned_baton, ps.validity, ps.t4_verdict, "int_runner_proof");                          // | || [A.4] T4_PR     ||
    assert_eq!(ps.criteria_mask, 0x000F);                                                                            // | || [A.4] T4_MSK    ||
    assert_eq!(int_runner_triad_gate(), IntRunnerStatus::Proceed);                                                   // | || [A.4] T4_TG     ||
    assert_eq!(project_int_runner_double_rail(&card), "CLEAR:PROCEED");                                              // | || [A.4] T4_DR     ||
    assert_eq!(commit_int_runner_verdict(&card), Ok(INT_STAGE3_EXPECTED_BATON));                                     // | || [A.4] T4_CB     ||
    assert!(is_integrated_runner_ready() && integrated_runner_status() == "READY");                                  // | || [A.4] T4_RDY    ||
}                                                                                                                    // | || [A.4] T4_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Stage-3 Runner Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `IntRunnerProofSheet` evaluating Sec 1..Sec 4 once (`1x`) + `0x0FFE` relay.         | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Hands Block 5 one verified Stage-3 POD without repeating all 8 pipeline receipts per query.         | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `C.1` (`int_runner_flight_card`) & `C.4` (`commit_int_runner_verdict`).      | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Integrated Runner Proof Sheet Synthesizer ([STD]) ]---------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `int_runner_proof_sheet` & Baton Interlock ] - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates Stage-3 integrated runner criteria once (`1x`) into [`IntRunnerProofSheet`].
 *
 * # Returns
 * Fixed 16-byte `#[repr(C)]` [`IntRunnerProofSheet`] carrying `0x0FFE` in its upper 16 bits.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn int_runner_proof_sheet() -> IntRunnerProofSheet {                                                             // | || [A.5] FN_PS     ||
    let sec1: i8 = if INT_RUNNER_REV == 5                                                                            // | || [A.5] PS_S1A    ||
        && common::TEST_COMMON_SEALED == 1                                                                           // | || [A.5] PS_S1B    ||
        && error::INT_ERROR_SEALED == 1                                                                              // | || [A.5] PS_S1C    ||
        && common_int::INT_COMMON_SEALED == 1                                                                        // | || [A.5] PS_S1D    ||
        && core::INT_CORE_SEALED == 1                                                                                // | || [A.5] PS_S1E    ||
        && rules::INT_RULES_SEALED == 1                                                                              // | || [A.5] PS_S1F    ||
        && scripture::INT_SCRIPTURE_SEALED == 1                                                                      // | || [A.5] PS_S1F2   ||
        && fmt::INT_FMT_SEALED == 1                                                                                  // | || [A.5] PS_S1F3   ||
        && auditors::INT_AUDITORS_SEALED == 1                                                                        // | || [A.5] PS_S1F4   ||
        && cli::INT_CLI_SEALED == 1                                                                                  // | || [A.5] PS_S1F5   ||
    {                                                                                                                // | || [A.5] PS_S1G    ||
        1                                                                                                            // | || [A.5] PS_S1H    ||
    } else {                                                                                                         // | || [A.5] PS_S1I    ||
        -2                                                                                                           // | || [A.5] PS_S1J    ||
    };                                                                                                               // | || [A.5] PS_S1     ||
    let sec2: i8 = if integrated_runner_self_audit().is_ok() { 1 } else { -2 };                                      // | || [A.5] PS_S2     ||
    let rcpt = int_runner_filter_receipt();                                                                          // | || [A.5] PS_RC     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 {                                                                         // | || [A.5] PS_S3A    ||
        eval_int_runner_status(&rcpt) as i8                                                                          // | || [A.5] PS_S3B    ||
    } else {                                                                                                         // | || [A.5] PS_S3C    ||
        IntRunnerStatus::Halt as i8                                                                                  // | || [A.5] PS_S3D    ||
    };                                                                                                               // | || [A.5] PS_S3E    ||
    let sec4: i8 = if sec1 > 0 && sec2 > 0 && sec3 >= 0 && INT_RUNNER_SEALED == 1 {                                  // | || [A.5] PS_S4A    ||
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
        2                                                                                                            // | || [A.5] PS_E3     ||
    } else {                                                                                                         // | || [A.5] PS_E4     ||
        1                                                                                                            // | || [A.5] PS_E5     ||
    };                                                                                                               // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (INT_STAGE3_EXPECTED_BATON << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                            // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    IntRunnerProofSheet {                                                                                            // | || [A.5] PS_LIT    ||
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
// ||   : For Everyday Builders: Confirms every Stage-3 integrated pipeline passes before system binaries run.          : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pins 5 static calipers, `integrated_runner_self_audit`, Signal Triad, 4 tests    : || [A.6] INTERMED  ||
// ||   :   & executable `int_runner_proof_sheet` inside Block 4 certifying `0x0FFE` Stage-3 convergence.               : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Tier-3 Clean Water Filter convergence runner (`0x0FFE`, 88 links)       : || [A.6] ENGINE    ||
// ||   :   uniting Rungs `1..9` + Wing-7A pipelines into `can_advance_filter_stage(..., FILTER_TIER_SYSTEM)`.          : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Runner Readiness: `int_runner_flight_card`, `is_integrated_runner_ready` & status.  | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors  : Live Double-Rail & Tryte5 projectors + 4 safe-stop exits.         | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Runner Seal     : `INTEGRATED_SUITE_ID`, `INT_RUNNER_SEALED` & Block 4 A.5 ref.     | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate     : `can_commit_int_runner`, `commit_int_runner_verdict` & contract.  | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd  : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Runner Flight Card & Readiness Port (`main()` [OMITTED]) | Z=0 EXEC ]--------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Populates 12B `IntRunnerFlightCard` & publishes `is_integrated_runner_ready` & status port.         | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Stage-3 binary readiness telemetry O(1) while Cargo drives Block 4 `#[test]` execution.       | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Block 4 `int_runner_proof_sheet()` once (`1x`) without repeating domain pipelines.        | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Runner Flight Card & Readiness Handshake ([MIN/REQ]) ]--------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Rollup & Status Port ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * Populates a 12-byte stack [`IntRunnerFlightCard`] from [`int_runner_proof_sheet`] (`1x`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn int_runner_flight_card() -> IntRunnerFlightCard {                                                             // | || [C.1] FN_FC     ||
    let ps = int_runner_proof_sheet();                                                                               // | || [C.1] FC_PS     ||
    IntRunnerFlightCard {                                                                                            // | || [C.1] FC_LIT    ||
        static_asserts: 5,                                                                                           // | || [C.1] FC_SA     ||
        unit_tests: 4,                                                                                               // | || [C.1] FC_UT     ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        sections: 4,                                                                                                 // | || [C.1] FC_SEC    ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when the Tier-3 integrated runner earns its `0x0FFE` Stage-3 baton.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_integrated_runner_ready() -> bool {                                                                        // | || [C.1] FN_RDY    ||
    int_runner_proof_sheet().earned_baton != 0                                                                       // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for Tier-3 integrated suite health diagnostics.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn integrated_runner_status() -> &'static str {                                                                  // | || [C.1] FN_STS    ||
    if is_integrated_runner_ready() { "READY" } else { "UNAVAILABLE" }                                               // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || | NOTE (Test Harness): Custom `fn main()` is intentionally [OMITTED]; `cargo test` drives Block 4 `#[test]`s.     | || [C.1] OMIT_NOTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Live Double-Rail DAR Projectors | Z=0 PROJECT ]--------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `IntRunnerFlightCard` onto 4 safe-stop T4 exits, Double-Rail labels & Tryte5 octets.       | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Stage-3 pipeline convergence faults legible before Tier-4 system binaries execute.            | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors reverse-walk `Closing <-- Audit <-- Pipeline` onto `CLEAR/THROW/TRIP`.             | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live Projectors ([MIN/REQ]) ]----------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Reverse-Walk Rails & Projection Functions ] - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( All 8 upgraded pipelines converge into Stage-3 `0x0FFE`, 88 links -> Tier-4 open )  | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Integrated runner resting calmly at Tryte5 245 pending review )                     | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Any Stage-3 pipeline failure -> Closing <-- Audit localization back to pipeline )   | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken caliper or self-audit halts runner closed at Tryte5 243 )                    | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects an [`IntRunnerFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` label.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_int_runner_double_rail(card: &IntRunnerFlightCard) -> &'static str {                            // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (IntRunnerStatus::Halt as i8) {                                       // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (IntRunnerStatus::Rollback as i8) {                                                   // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (IntRunnerStatus::Await as i8) {                                                      // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects an [`IntRunnerFlightCard`] onto its Tryte5 sentinel octet (`243..=246`).
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_int_runner_tryte5(card: &IntRunnerFlightCard) -> u8 {                                           // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= (IntRunnerStatus::Halt as i8) {                                       // | || [C.2] PT5_H     ||
        omnicheck::error::Tryte5Trunk::Halt.as_u8()                                                                  // | || [C.2] PT5_HR    ||
    } else if card.micro_si == (IntRunnerStatus::Rollback as i8) {                                                   // | || [C.2] PT5_R     ||
        omnicheck::error::Tryte5Trunk::Rollback.as_u8()                                                              // | || [C.2] PT5_RR    ||
    } else if card.micro_si == (IntRunnerStatus::Await as i8) {                                                      // | || [C.2] PT5_A     ||
        omnicheck::error::Tryte5Trunk::Await.as_u8()                                                                 // | || [C.2] PT5_AR    ||
    } else {                                                                                                         // | || [C.2] PT5_P     ||
        omnicheck::error::Tryte5Trunk::Proceed.as_u8()                                                             // ==| || [C.2] PT5_PR    ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Runner Identity Seal & Earned Baton | Z=0 RECORD ]----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `INTEGRATED_SUITE_ID` matching Block 1 `@id` & `INT_RUNNER_SEALED` baton (`1`).           | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors the Tier-3 integrated Cargo binary identity across 4-Tier verification reports.             | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Runner Identity Constant & Baton Pin ([MIN/REQ]) ]------------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Runner ID & Seal Baton ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/** Canonical dot-separated identity matching Block 1 `@id` for `tests.integrated`. */                               // | || [C.3] DOC_ID    ||
pub const INTEGRATED_SUITE_ID: &str = "omnicode.track7.validator.omnicheck.tests.integrated";                        // | || [C.3] SEAL_ID   ||
/** Earned compile-time verification baton certifying Tier-3 integrated runner closure (`1`). */                     // | || [C.3] DOC_SLD   ||
pub const INT_RUNNER_SEALED: u32 = 1;                                                                              // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Runner Commit Gate & @closing_contract | Z=0 COMMIT ]----------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in `const fn` (`can_commit_int_runner` & `commit_int_runner_verdict`).          | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases cumulative Stage-3 baton `0x0FFE` ONLY when all 4 sections clear with zero padding drift.  | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_int_runner` checks 12B POD pins; `commit_int_runner_verdict` emits `Ok(0x0FFE)`.        | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Stage-3 Baton Emitter ([STD]) ]--------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On Predicate & Atomic Stage-3 Runner Gate ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release Stage-3 `0x0FFE`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_int_runner(card: &IntRunnerFlightCard) -> bool {                                             // | || [C.4] FN_CAN    ||
    INT_RUNNER_SEALED == 1                                                                                           // | || [C.4] CAN_SLD   ||
        && !INTEGRATED_SUITE_ID.is_empty()                                                                           // | || [C.4] CAN_ID    ||
        && card.static_asserts == 5                                                                                  // | || [C.4] CAN_SA    ||
        && card.unit_tests == 4                                                                                      // | || [C.4] CAN_UT    ||
        && card.sections == 4                                                                                        // | || [C.4] CAN_SEC   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (IntRunnerStatus::Await as i8)                                                           // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_int_runner`] before releasing Stage-3 baton `0x0FFE`.
 *
 * # Errors
 * Returns `Err("E-AUDT-0031")` on halt or `Err("E-AUDT-0021")` on rollback.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_int_runner_verdict(                                                                              // | || [C.4] FN_CMT0   ||
    card: &IntRunnerFlightCard,                                                                                      // | || [C.4] FN_CMT1   ||
) -> Result<u32, &'static str> {                                                                                     // | || [C.4] FN_CMT    ||
    if !can_commit_int_runner(card) {                                                                                // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (IntRunnerStatus::Halt as i8) {                                   // | || [C.4] CMT_H     ||
            return Err("E-AUDT-0031");                                                                               // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        return Err("E-AUDT-0021");                                                                                   // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(INT_STAGE3_EXPECTED_BATON)                                                                                  // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to DAR triage.         | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.unit_test | archetype=rust_test_suite | role=unit_test_suite               | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=test_harness | flight_card=true | readiness_probe=true | module_id=true            | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms all Stage-3 integrated pipelines pass before live CLI binary tests run.       : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Feeds 12B `IntRunnerFlightCard` from Block 4 `A.5` (`1x`), projects              : || [C.5] INTERMED  ||
// ||   :   Double-Rail/Tryte5 & releases cumulative Stage-3 baton `0x0FFE` (`88` coded links) toward `system_tests`.   : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Tier-3 Clean Water Filter convergence binary closing Rungs 1..9 + 7A    : || [C.5] ENGINE    ||
// ||   :   cross-module pipelines with ALGO-02 V2 3rd key witness ahead of Tier-4 end-to-end subprocess trials.        : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : All 8 pipelines converge (`0x0FFE`, 88 links); Tier-4 system gate open.    : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Integrated runner pauses calmly at Tryte5 245 without mutating assertions. : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Pipeline convergence fault routes cleanly back to failing Stage-3 domain.  : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken caliper or self-audit halts runner closed at Tryte5 243.            : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Luke 20:44 (open:WEB) [C106.73[-++-0]]                                                   : || [C.5] 3RD_KEY   ||
// ||   :   ""David therefore calls him Lord, so how is he his son?""                                                   : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
