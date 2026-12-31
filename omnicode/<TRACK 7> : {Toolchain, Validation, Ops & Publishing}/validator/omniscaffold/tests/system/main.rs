// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Tier-4 Scaffold System Runner (`0x01`)  | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, Tier-4 system runner chassis & laws.      | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Unit-Test Runner Identity ] - - - - - - - - - - - - - - - -  | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omniscaffold/tests/system/main.rs                                                      | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omniscaffold.tests.system                                              | || [M.2] ID        ||
// || | @group         track7.validator.omniscaffold                                                                    | || [M.2] GROUP     ||
// || | @layer         Track 7 Verification Floor - Tier-4 Live Compiled Binary System Runner (`0x01`)                  | || [M.2] LAYER     ||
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
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Runner Seams ([MIN/REQ]) ]---------------------------------- | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Track 7 Verification Floor (`omniscaffold` `system` Stage-4 Runner)                     | || [M.4] SYSTEM    ||
// || | @role          Execute Live Compiled `omniscaffold` + `omniscaffold_tool` Subprocess End-to-End Suites (`0x01`) | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Tier-4 System Runner)                             | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(B) live OS subprocess proofs over both compiled binaries (`CARGO_BIN_EXE_omniscaffold*`)       | || [M.5] SCALE     ||
// || | @format        rust_vault_unit_test                                                                             | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 (bin) | IDEAL=2 (binaries) | MAX=0x01 Stage-4 Baton                       | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests class:rust_metadata.unit_test schema_tier:standard                                  | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: system/cli | uses: tests/common | spawns: omniscaffold & omniscaffold_tool binaries          | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Proves real OS exit statuses (`0`, `1`, `2`) across both `omniscaffold` & companion tool.     | || [M.6] INVAR 2   ||
// || |                3. Executes cleanly via `cargo test --test system` with zero leftover workspace files.           | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Hebrews 11:29                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "By faith they passed through the Red sea as by dry land: which the Egyptians assaying to do were drowned." : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Acts 9:26                                                                                      : || [Z:-1] WEB (+1) ||
// ||   :   "When Saul had come to Jerusalem, he tried to join himself to the disciples..."                             : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C124.69[-+0+-]] (Hebrews 11:29) | [C112.26[--+++]] (Acts 9:26) dual-witness coordinates       : || [Z:-1] ANCHOR   ||
// ||   : @principle     Stage-4 live binary trials prove the whole compiled stamper walks dry ground end-to-end        : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:88bacb759ec3ce8b73b55597:896c320009cf87c13fa69781aa62b6a20441488706089d80      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Runs the actual built `omniscaffold` programs just like you run them in terminal.    : || [M.8] HUMAN     ||
// ||   :   For Intermediate Developers: Mounts `system::cli` proving live OS stdout, stderr, and exit statuses `0/1/2`.: || [M.8] INTERMED  ||
// ||   :   For Senior Engineers & CPI-SI Agents: Tier-4 Clean Water Filter capstone completing `functional -> unit ->` : || [M.8] ENGINE    ||
// ||   :     `integrated -> system` across `omniscaffold` and `omniscaffold_tool`.                                     : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.unit_test | modules=10 | tags=24 | seal=V2 | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, unit-test ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.         : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Tier-4 Live Binary System Mounts  | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Imports | O.3 Pins | O.4 Status & PODs | O.5 Model | O.6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & System Runner Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.unit_test : Tier-4 live binary system runner converging `system/cli` (`0x01`).          | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Suite Rustdoc & Allow: Closed `/*! ... */` docs + `#![allow(dead_code, unused_imports)]`.  | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Suite Mounts         : Mounts `common` workbench + `cli` (`0x01`) cleanly.                 | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Runner Pins & Mask   : Rev 5, tier `4`, Stage-4 baton `0x01`, `2` compiled binaries.       | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Status & Proof PODs  : `SysRunnerStatus`, 12B FlightCard & 16B ProofSheet.                 | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Runner Multi-Line Rustdoc & Dead-Code Allowance | Z=0 THRESHOLD ]--------------------------------------+ || [O.1] SUITE_DOC ||
// || | DOC: WHAT - Documents the Tier-4 System Cargo test binary (`system`) entrypoint.                                | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Proves both compiled binaries (`omniscaffold` & `omniscaffold_tool`) execute cleanly as subprocess. | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed `/*! ... */` docs + `#![allow(dead_code, unused_imports)]` inside O.1.1.                     | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Documentation & Allow Latch ([MIN/REQ]) ]---------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Tier-4 System Runner Header ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Track 7 `omniscaffold` Tier-4 Live Subprocess System test binary entrypoint (`0x01`).
 *
 * Converges 16-byte [`common::ScaffoldFilterReceipt`] from `system::cli`, spawning the real
 * compiled `omniscaffold` and `omniscaffold_tool` executables via `CARGO_BIN_EXE_*`.
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
#![allow(dead_code, unused_imports)]                                                                               // ==| || [PIN] ALLOW_DC  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Shared Harness & Live Binary System Mount | Z=0 FIREWALL ]---------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Mounts `common` workbench plus the Tier-4 live binary system suite (`cli`).                         | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `tests/system/main.rs` as the single Cargo integration binary for Tier 4 (`system`).          | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit `#[path = ...]` & folder `mod` mounts confined strictly to O.2.1.                          | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Workbench & Live Binary Mounts ([MIN/REQ]) ]------------------------------------------------------- | || [O.2.1] TARGET  ||
// || | - - [ Group O.2.1.a: Shared Workbench & System CLI Suite ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
#[path = "../common/mod.rs"]                                                                                         // | || [O.2] P_COMMON  ||
mod common;                                                                                                          // | || [O.2] M_COMMON  ||
mod cli;                                                                                                             // | || [O.2] M_CLI     ||
use crate::common::{                                                                                                 // | || [O.2] USE_C0    ||
    FILTER_TIER_SYSTEM, ScaffoldFilterReceipt, can_advance_filter_stage, make_filter_receipt,                        // | || [O.2] USE_C1    ||
};                                                                                                                   // | || [O.2] USE_CE    ||
use omniscaffold::error::Tryte5Trunk;                                                                              // ==| || [O.2] USE_T5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Tier-4 Runner Pins, Baton & Binary Roster | Z=0 PINS ]---------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, macro tier `4`, Stage-4 expected baton `0x01` & 2 compiled executables.                | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Completes the 4-stage Clean Water Filter (`functional -> unit -> integrated -> system`).            | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Checked statically in Block 4 `A.1` const assertions.                                               | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Runner Revision, Stage-4 Baton & Binary Roster ([MIN/REQ]) ]--------------------------------------- | || [O.3.1] VECTORS ||
// || | - - [ Group O.3.1.a: Tier-4 System Runner Constants ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/** Tier-4 system runner ABI revision pin (`Rev 5`). */                                                              // | || [O.3] DOC_REV   ||
pub const SYS_RUNNER_REV: u32 = 5;                                                                                 // ==| || [PIN] REV=5     ||
/** Macro altitude tier identifier (`4` = Tier-4 Live Compiled Binaries). */                                         // | || [O.3] DOC_TIER  ||
pub const SUITE_TIER: u8 = 4;                                                                                      // ==| || [PIN] TIER=4    ||
/** Cumulative Stage-4 system baton (`0x01`). */                                                                     // | || [O.3] DOC_BTN   ||
pub const SYS_STAGE4_EXPECTED_BATON: u32 = 0x01;                                                                   // ==| || [PIN] BTN=0x01  ||
/** Compiled binary executables verified live inside Tier-4 system testing (`2`). */                                 // | || [O.3] DOC_BIN   ||
pub const BINARIES: [&str; 2] = ["omniscaffold", "omniscaffold_tool"];                                             // ==| || [PIN] BINARIES  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: System Runner Status, 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]--------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `SysRunnerStatus`, 12B `SysRunnerFlightCard` & 16B `SysRunnerProofSheet`.                   | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Uniform C-ABI telemetry for Tier-4 live binary system convergence.                                  | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Exact 12B and 16B `#[repr(C)]` PODs pinned statically in Block 4 `A.1`.                             | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Status Enum & Proof PODs ([STD]) ]----------------------------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: SysRunnerStatus, Flight Card & Proof Sheet ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/** Quad-state T4 outcome for Tier-4 system runner (`+1/0/-1/-2`). */                                                // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum SysRunnerStatus {                                                                                           // | || [O.4] ST_DEF    ||
    /** System suite passed (`+1`). */                                                                               // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                     // | || [O.4] ST_V1     ||
    /** System suite resting (`0`). */                                                                               // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [O.4] ST_V2     ||
    /** System suite rolled back (`-1`). */                                                                          // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [O.4] ST_V3     ||
    /** System suite halted (`-2`). */                                                                               // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [O.4] ST_V4     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/** Fixed 12-byte `#[repr(C)]` Flight Card for Tier-4 `system` runner. */                                            // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct SysRunnerFlightCard {                                                                                     // | || [O.4] FC_DEF    ||
    /** Static assertions count (`5`). */ pub static_asserts: u32,                                                   // | || [POD] ASSERTS   ||
    /** Live tests count (`4`). */ pub unit_tests: u32,                                                              // | || [POD] TESTS     ||
    /** Macro CPI- clarity. */ pub macro_cpi: i8,                                                                    // | || [POD] MACRO     ||
    /** Micro -SI verdict. */ pub micro_si: i8,                                                                      // | || [POD] MICRO     ||
    /** Canonical sections (`4`). */ pub sections: u8,                                                               // | || [POD] SECS      ||
    /** Zero pad byte (`0`). */ pub reserved: u8,                                                                    // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/** Fixed 16-byte `#[repr(C)]` Proof Sheet for Tier-4 `system` runner. */                                            // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct SysRunnerProofSheet {                                                                                     // | || [O.4] PS_DEF    ||
    /** Earned Stage-4 baton (`0x01` or `0`). */ pub earned_baton: u32,                                              // | || [POD] PS_BTN    ||
    /** Criteria mask (`0x000F`). */ pub criteria_mask: u16,                                                         // | || [POD] PS_MSK    ||
    /** Escalation code (`0` clean). */ pub escalation_code: u16,                                                    // | || [POD] PS_ESC    ||
    /** Sec 1 verdict. */ pub sec1_verify: i8, /** Sec 2 verdict. */ pub sec2_validate: i8,                          // | || [POD] PS_S12    ||
    /** Sec 3 verdict. */ pub sec3_triad: i8, /** Sec 4 verdict. */ pub sec4_emerge: i8,                             // | || [POD] PS_S34    ||
    /** Validity. */ pub validity: i8, /** Soundness. */ pub soundness: i8,                                          // | || [POD] PS_VS     ||
    /** Meet T4 verdict. */ pub t4_verdict: i8, /** Zero pad (`0`). */ pub reserved: u8,                             // | || [POD] PS_T4P    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Runs the actual compiled `omniscaffold` & `omniscaffold_tool` programs end-to-end.     : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Converges Tier-4 subprocess suite (`0x01`) closing the Clean Water Filter.       : || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Tier-4 `rust_opening.unit_test` crowning `functional..system`.          : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.unit_test | zero_deps=true | zero_unsafe=true | repr_c=true                : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Stage-4 System Binary Convergence         | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Converge System | [B.2] Crown Gate | [B.3] Status | [B.4] Contract            || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.unit_test | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAV MAP ]------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Stage-4 Rollup   : `system_stage4_receipt` converging `system::cli` (`0x01`).      | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Clean Water Crown: `system_clears_release` confirming Tier-4 baton `0x01`.         | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Runner Status    : `eval_sys_runner_status` classifying `SysRunnerStatus`.         | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate : Tier-4 compiled-binary convergence + `@body_contract`.          | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Stage-4 Live Binary System Convergence (`0x01`) | Z=0 CONVERGE ]------------------------------+ || [B.1] CONVERGE  ||
// || | DOC: WHAT - Evaluates `system::cli` (`0x01`) and emits the final Stage-4 Clean Water Filter receipt.            | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Crowns `functional -> unit -> integrated -> system` with real compiled OS executable verification.  | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Collects `cli::system_cli_receipt()` and packs the Stage-4 `ScaffoldFilterReceipt`.                 | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `system_stage4_receipt` ([MIN/REQ]) ]-------------------------------------------------------------- | || [B.1.1] ROLLUP  ||
// || | - - [ Group B.1.1.a: Stage-4 System Convergence ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/** Evaluates Tier-4 live binary system suite (`system::cli`) and emits Stage-4 receipt (`0x01`). */                 // | || [B.1] DOC_SSR   ||
#[must_use]                                                                                                          // | || [B.1] MU_SSR    ||
pub fn system_stage4_receipt() -> ScaffoldFilterReceipt {                                                            // | || [B.1] FN_SSR    ||
    let c = cli::system_cli_receipt();                                                                               // | || [B.1] SSR_C     ||
    make_filter_receipt(                                                                                             // | || [B.1] SSR_0     ||
        FILTER_TIER_SYSTEM, c.earned_baton, 0x0001, c.diag_links,                                                    // | || [B.1] SSR_1     ||
        c.sec1_verify, c.sec2_validate, c.sec3_limits, c.sec4_emerge,                                                // | || [B.1] SSR_2     ||
    )                                                                                                              // ==| || [B.1] SSR_RET   ||
}                                                                                                                    // | || [B.1] FN_SSRE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Stage-4 Release Clean Water Crown Gate | Z=0 STAGE_GATE ]-----------------------------------+ || [B.2] GATE      ||
// || | DOC: WHAT - Checks whether Stage-4 (`system`) clears final release readiness cleanly.                           | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Certifies both real compiled executables pass before sealing and wave commit.                       | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Calls `can_advance_filter_stage` with `SYS_STAGE4_EXPECTED_BATON == 0x01`.                          | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `system_clears_release` ([MIN/REQ]) ]-------------------------------------------------------------- | || [B.2.1] ADV     ||
// || | - - [ Group B.2.1.a: Stage-4 Release Crown Guard ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/** Returns `true` when Stage-4 live binary system convergence clears release readiness (`0x01`). */                 // | || [B.2] DOC_CSR   ||
#[must_use]                                                                                                          // | || [B.2] MU_CSR    ||
pub const fn system_clears_release(receipt: &ScaffoldFilterReceipt) -> bool {                                        // | || [B.2] FN_CSR    ||
    FILTER_TIER_SYSTEM == 4 && (Tryte5Trunk::Proceed as u8) == 246                                                   // | || [B.2] CSR_0     ||
        && can_advance_filter_stage(receipt, SYS_STAGE4_EXPECTED_BATON)                                            // ==| || [B.2] CSR_RET   ||
}                                                                                                                    // | || [B.2] FN_CSRE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Tier-4 Runner Status Classifier | Z=0 STATUS ]-------------------------------------------+ || [B.3] STATUS    ||
// || | DOC: WHAT - Classifies converged Stage-4 baton into quad-state `SysRunnerStatus`.                               | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 `sys_runner_proof_sheet` and Block 5 Flight Card on one `const fn`.                 | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - `const fn eval_sys_runner_status` comparing `earned_baton` against `0x01`.                          | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `eval_sys_runner_status` ([MIN/REQ]) ]------------------------------------------------------------- | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: Quad-State Runner Classifier ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/** Classifies converged Stage-4 system baton into quad-state [`SysRunnerStatus`]. */                                // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_sys_runner_status(earned_baton: u32) -> SysRunnerStatus {                                          // | || [B.3] FN_EV     ||
    if SYS_RUNNER_REV != 5 || SUITE_TIER != 4 { SysRunnerStatus::Halt }                                              // | || [B.3] EV_H      ||
    else if (earned_baton & SYS_STAGE4_EXPECTED_BATON) == SYS_STAGE4_EXPECTED_BATON {                                // | || [B.3] EV_P0     ||
        SysRunnerStatus::Proceed                                                                                     // | || [B.3] EV_P1     ||
    }                                                                                                                // | || [B.3] EV_P      ||
    else if earned_baton == 0 { SysRunnerStatus::Rollback }                                                          // | || [B.3] EV_R      ||
    else { SysRunnerStatus::Await }                                                                                // ==| || [B.3] EV_A      ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] CONTRACT  ||
// ||   : For Everyday Builders: Crowns the test suite by proving both real compiled executables behave cleanly.        : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Converges `system::cli` (`0x01`) into the final Clean Water Filter gate.         : || [B.4] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Tier-4 `rust_body.unit_test` release convergence collector.    : || [B.4] ENGINE    ||
// ||   : @body_contract class=rust_body.unit_test | archetype=verification_probe | subsystems=3 | zero_deps=true       : || [B.4] CONTR_1   ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri                                                : || [B.4] CONTR_2   ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Stage-4 System Runner QA | [Z:+1] AUDIT  || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Calipers | [A.2] Self-Audit | [A.3] Triad | [A.4] 4 Tests | [A.5] Proof | [A.6]  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX (class=rust_audit.unit_test | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ATRIUM ]-------------+ || [MIN/REQ] A.0   ||
// || | - [A.1..A.3] Static calipers (5 asserts), Stage-4 runner self-audit & triad gate.                               | || [A.0] STEP_1    ||
// || | - [A.4..A.6] 4 live `#[test]` convergence probes, 16B `sys_runner_proof_sheet` (`0x01`) & `@audit_contract`.    | || [A.0] STEP_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 VERIFY ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks Rev 5, tier `4`, 2 binaries, baton `0x01` & exact 12B/16B POD sizes.                          | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents Stage-4 runner bitmask or ABI drift across the `system` binary.                            | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Five `const _: () = assert!(...)` assertions verified before runtime.                               | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Five Static Runner Calipers ([MIN/REQ]) ]---------------------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Const Calipers & `sys_runner_static_proof` ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(SYS_RUNNER_REV == 5 && SUITE_TIER == 4);                                                       // | || [A.1] CAL_REV   ||
const _: () = assert!(SYS_STAGE4_EXPECTED_BATON == 0x01);                                                            // | || [A.1] CAL_BTN   ||
const _: () = assert!(BINARIES.len() == 2);                                                                          // | || [A.1] CAL_BIN   ||
const _: () = assert!(std::mem::size_of::<SysRunnerFlightCard>() == 12);                                             // | || [A.1] CAL_FC    ||
const _: () = assert!(std::mem::size_of::<SysRunnerProofSheet>() == 16);                                             // | || [A.1] CAL_PS    ||
/** Certifies Tier-4 system runner compile-time invariants cleanly. */                                               // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn sys_runner_static_proof() -> bool {                                                                     // | || [A.1] FN_SP     ||
    SYS_RUNNER_REV == 5 && SUITE_TIER == 4                                                                           // | || [A.1] SP_RET0   ||
        && SYS_STAGE4_EXPECTED_BATON == 0x01 && BINARIES.len() == 2                                                // ==| || [A.1] SP_RET    ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Runtime Self-Audit) | Z=0 VALIDATE ]--------------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies workbench helpers & live binary system suite converge cleanly into `0x01`.                 | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees Stage-4 live OS executables pass before releasing the crate.                             | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - `sys_runner_self_audit` calls `system_stage4_receipt` & `system_clears_release`.                    | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Runtime Stage-4 Self-Audit ([MIN/REQ]) ]----------------------------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `sys_runner_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/** Runs Stage-4 convergence audit confirming compiled binaries clear release gate `0x01`. */                        // | || [A.2] DOC_SA    ||
#[must_use]                                                                                                          // | || [A.2] MU_SA     ||
pub fn sys_runner_self_audit() -> bool {                                                                             // | || [A.2] FN_SA     ||
    let r = system_stage4_receipt();                                                                                 // | || [A.2] SA_R      ||
    sys_runner_static_proof() && common::verify_workbench_helpers() && system_clears_release(&r)                   // ==| || [A.2] SA_RET    ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate | Z=0 TRIAD ]------------------------------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Grades Stage-4 earned baton into a quad-state T4 weight (`+1/0/-1/-2`).                             | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Feeds Block 4 `A.5` `sys_runner_proof_sheet` cleanly.                                               | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - `const fn sys_runner_triad_gate`.                                                                   | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `sys_runner_triad_gate` ([MIN/REQ]) ]-------------------------------------------------------------- | || [A.3.1] GATE    ||
// || | - - [ Group A.3.1.a: `sys_runner_triad_gate` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/** Grades Tier-4 system runner convergence as a T4 weight (`+1/0/-1/-2`). */                                        // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub const fn sys_runner_triad_gate(earned_baton: u32) -> i8 {                                                        // | || [A.3] FN_TG     ||
    eval_sys_runner_status(earned_baton) as i8                                                                     // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=pins@R20 | A.2=self_audit@R10 | A.3=triad_gate@R15 | A.4=four_sec_tests@R5                       | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Always Pass/Never Fail/Assertions/Emergence Tests | Z=0 UNIT ]--------------------+ || [A.4] UNIT      ||
// || | DOC: WHAT - Executes 4 live `#[test]` probes verifying Sec 1..4 & final Stage-4 Clean Water release crown.      | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Gives `cargo test --test system` explicit 4-section visibility at the runner root.                  | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Four `#[test]` functions covering Always Pass, Never Fail, Limits, and Emergence.                   | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Stage-4 Runner Tests ([STD]) ]-------------------------------------------------------- | || [A.4.1] TESTS   ||
// || | - - [ Group A.4.1.a: Sec 1..4 Convergence `#[test]` Cases ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.4.1.a   ||
#[test]                                                                                                              // | || [A.4] T1_AT     ||
fn sec1_always_pass_system_runner_pins_and_workbench() {                                                             // | || [A.4] T1_FN     ||
    assert!(sys_runner_static_proof());                                                                              // | || [A.4] T1_A1     ||
    assert_eq!(common::test_common_proof_sheet().earned_baton, common::TEST_COMMON_BATON);                           // | || [A.4] T1_A2     ||
    assert!(common::verify_workbench_helpers());                                                                     // | || [A.4] T1_A3     ||
}                                                                                                                    // | || [A.4] T1_END    ||
#[test]                                                                                                              // | || [A.4] T2_AT     ||
fn sec2_never_fail_zero_stage4_baton_blocks_release() {                                                              // | || [A.4] T2_FN     ||
    let empty = make_filter_receipt(FILTER_TIER_SYSTEM, 0, 0x01, 4, 1, -1, 1, 1);                                    // | || [A.4] T2_P      ||
    assert!(!system_clears_release(&empty));                                                                         // | || [A.4] T2_A1     ||
    assert_eq!(eval_sys_runner_status(0), SysRunnerStatus::Rollback);                                                // | || [A.4] T2_A2     ||
}                                                                                                                    // | || [A.4] T2_END    ||
#[test]                                                                                                              // | || [A.4] T3_AT     ||
fn sec3_limits_system_suite_converges_to_0x01() {                                                                    // | || [A.4] T3_FN     ||
    let r = system_stage4_receipt();                                                                                 // | || [A.4] T3_R      ||
    assert_eq!(r.tier_rank, FILTER_TIER_SYSTEM);                                                                     // | || [A.4] T3_A1     ||
    assert_eq!(r.earned_baton, SYS_STAGE4_EXPECTED_BATON);                                                           // | || [A.4] T3_A2     ||
    assert!(r.diag_links >= 4);                                                                                      // | || [A.4] T3_A3     ||
}                                                                                                                    // | || [A.4] T3_END    ||
#[test]                                                                                                              // | || [A.4] T4_AT     ||
fn sec4_emerge_stage4_clears_release_and_proof_sheet() {                                                             // | || [A.4] T4_FN     ||
    let sheet = sys_runner_proof_sheet();                                                                            // | || [A.4] T4_SH     ||
    assert_eq!(sheet.earned_baton, SYS_STAGE4_EXPECTED_BATON);                                                       // | || [A.4] T4_A1     ||
    assert_eq!(sheet.t4_verdict, 1);                                                                                 // | || [A.4] T4_A2     ||
    assert!(sys_runner_self_audit());                                                                                // | || [A.4] T4_A3     ||
}                                                                                                                    // | || [A.4] T4_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16B Stage-4 Proof Sheet Synthesizer | Z=0 PROOF ]-----------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16-byte `SysRunnerProofSheet` certifying Stage-4 (`0x01`) in 1x pass.                   | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 5 `sys_runner_flight_card` and final release gate cleanly.                            | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `system_stage4_receipt()` once and packs 16B POD.                                         | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: `sys_runner_proof_sheet` ([MIN/REQ]) ]------------------------------------------------------------- | || [A.5.1] SYNTH   ||
// || | - - [ Group A.5.1.a: `sys_runner_proof_sheet` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
/** Synthesizes [`SysRunnerProofSheet`] certifying Tier-4 `system` (`earned_baton == 0x01`). */                      // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn sys_runner_proof_sheet() -> SysRunnerProofSheet {                                                             // | || [A.5] FN_PS     ||
    let s1 = if sys_runner_static_proof() { 1 } else { -2 };                                                         // | || [A.5] PS_S1     ||
    let r = system_stage4_receipt();                                                                                 // | || [A.5] PS_R      ||
    let s2 = if system_clears_release(&r) { 1 } else { r.t4_verdict.min(-1) };                                       // | || [A.5] PS_S2     ||
    let s3 = sys_runner_triad_gate(r.earned_baton);                                                                  // | || [A.5] PS_S3     ||
    let s4 = r.sec4_emerge;                                                                                          // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let ok = s1 > 0 && t4 > 0;                                                                                       // | || [A.5] PS_OK     ||
    SysRunnerProofSheet {                                                                                            // | || [A.5] PS_LIT    ||
        earned_baton: if ok { SYS_STAGE4_EXPECTED_BATON } else { 0 },                                                // | || [A.5] PS_BTN    ||
        criteria_mask: if ok { 0x000F } else { 0 },                                                                  // | || [A.5] PS_MSK    ||
        escalation_code: if ok { 0 } else { 401 },                                                                   // | || [A.5] PS_ESC    ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_SECS   ||
        validity: if s1 > 0 && s2 > 0 { 1 } else { -2 }, soundness: s3, t4_verdict: t4, reserved: 0,                 // | || [A.5] PS_TAIL   ||
    }                                                                                                              // ==| || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Proves both real compiled programs pass every test cleanly before shipping.            : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Synthesizes 16B `SysRunnerProofSheet` releasing Stage-4 baton `0x01`.            : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Tier-4 `rust_audit.unit_test` final release crown.             : || [A.6] ENGINE    ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Flight Card     : `sys_runner_flight_card`, `is_sys_runner_ready` & status.         | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors  : `project_sys_runner_rail_label`, `project_sys_runner_tryte5`.     | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Suite Seal      : `SYS_RUNNER_MODULE_ID`, `SYS_RUNNER_CLOSING_SEALED`.              | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate     : `can_commit_sys_runner`, `commit_sys_runner_baton`.               | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd  : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card & Readiness Probe | Z=0 EXEC ]-------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Synthesizes 12B `SysRunnerFlightCard` from Block 4 `sys_runner_proof_sheet` once (`1x`).            | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Crowns the 4-tier Clean Water Filter (`functional..system`) cleanly with `0x01`.                    | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `sys_runner_flight_card`, `is_sys_runner_ready` & `sys_runner_status`.                              | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Stage-4 Flight Card & Readiness Handshake ([MIN/REQ]) ]-------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: `sys_runner_flight_card`, `is_sys_runner_ready` & `sys_runner_status` ] - - - - - - - - -  | || [GRP] C.1.1.a   ||
/** Populates a 12-byte [`SysRunnerFlightCard`] from `sys_runner_proof_sheet` (`1x`). */                             // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn sys_runner_flight_card() -> SysRunnerFlightCard {                                                             // | || [C.1] FN_FC     ||
    let ps = sys_runner_proof_sheet();                                                                               // | || [C.1] FC_PS     ||
    SysRunnerFlightCard {                                                                                            // | || [C.1] FC_LIT    ||
        static_asserts: 5, unit_tests: 4, macro_cpi: ps.sec2_validate, micro_si: ps.t4_verdict,                      // | || [C.1] FC_MID    ||
        sections: 4, reserved: 0,                                                                                    // | || [C.1] FC_END    ||
    }                                                                                                              // ==| || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/** Returns `true` when Tier-4 `system` clears release crown baton `0x01` cleanly. */                                // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_sys_runner_ready() -> bool {                                                                               // | || [C.1] FN_RDY0   ||
    sys_runner_proof_sheet().earned_baton == SYS_STAGE4_EXPECTED_BATON                                             // ==| || [C.1] FN_RDY    ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/** Returns `"READY"` or `"UNAVAILABLE"` for Stage-4 system runner diagnostics. */                                   // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn sys_runner_status() -> &'static str {                                                                         // | || [C.1] FN_STS0   ||
    if is_sys_runner_ready() { "READY" } else { "UNAVAILABLE" }                                                    // ==| || [C.1] FN_STS    ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `SysRunnerFlightCard` onto Double-Rail labels and Tryte5 sentinel octets.                  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe-stop Halt precedence blocks crate release if either compiled binary fails live.                | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - `const fn` projectors `project_sys_runner_rail_label` & `project_sys_runner_tryte5`.                | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Quad-State Exits & Tryte5 Projectors ([MIN/REQ]) ]------------------------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: `project_sys_runner_rail_label` & `project_sys_runner_tryte5` ] - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Both compiled binaries verified live -> `0x01`; Clean Water Filter crowned )        | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( System runner resting cleanly at standby )                                          | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Closing <-- Audit <-- Body: live subprocess check failed; triage before commit )    | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Static ABI caliper or workbench guard tripped fail-closed )                         | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/** Projects [`SysRunnerFlightCard`] onto its Double-Rail posture label. */                                          // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_sys_runner_rail_label(card: &SysRunnerFlightCard) -> &'static str {                             // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= -2 || card.micro_si <= -2 { "TRIP:HALT" }                                                   // | || [C.2] PRL_H     ||
    else if card.micro_si < 0 { "THROW:ROLLBACK" }                                                                   // | || [C.2] PRL_R     ||
    else if card.micro_si == 0 { "CLEAR:AWAIT" }                                                                     // | || [C.2] PRL_A     ||
    else { "CLEAR:PROCEED" }                                                                                       // ==| || [C.2] PRL_P     ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/** Projects [`SysRunnerFlightCard`] onto its Tryte5 verdict byte (`243..=246`). */                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_sys_runner_tryte5(card: &SysRunnerFlightCard) -> u8 {                                           // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= -2 || card.micro_si <= -2 { 243 }                                                           // | || [C.2] PT5_H     ||
    else if card.micro_si < 0 { 244 }                                                                                // | || [C.2] PT5_R     ||
    else if card.micro_si == 0 { 245 }                                                                               // | || [C.2] PT5_A     ||
    else { 246 }                                                                                                   // ==| || [C.2] PT5_P     ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Immutable Suite Seal & Ledger Anchor | Z=0 RECORD ]-------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Locks canonical suite ID & closing seal constant for `tests/system/main.rs`.                        | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors Tier-4 Clean Water Filter crown identity cleanly.                                           | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Static constants aligned to Block 1 `@id` and Rev-5 pin.                                            | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Suite Seal & Anchor ([STD]) ]---------------------------------------------------------------------- | || [C.3.1] SEAL    ||
// || | - - [ Group C.3.1.a: `SYS_RUNNER_MODULE_ID` & `SYS_RUNNER_CLOSING_SEALED` ] - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/** Canonical OmniCode suite identifier for `tests/system/main.rs`. */                                               // | || [C.3] DOC_ID    ||
pub const SYS_RUNNER_MODULE_ID: &str = "omnicode.track7.validator.omniscaffold.tests.system";                        // | || [C.3] SEAL_ID   ||
/** Compile-time closing seal bit (`1`). */                                                                          // | || [C.3] DOC_SL    ||
pub const SYS_RUNNER_CLOSING_SEALED: u32 = if SYS_RUNNER_REV == 5 { 1 } else { 0 };                                // ==| || [C.3] SEALED    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Guarded Baton Pass-On Gate & Closing Contract | Z=0 COMMIT ]----------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces guarded Stage-4 release baton commit (`0x01`) and pins `@closing_contract`.                | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Prevents release sign-off unless both compiled binaries pass live.                                  | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `const fn can_commit_sys_runner` + `commit_sys_runner_baton`.                                       | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Guarded Commit & Baton Pass-On ([STD]) ]----------------------------------------------------------- | || [C.4.1] GATE    ||
// || | - - [ Group C.4.1.a: `can_commit_sys_runner` & `commit_sys_runner_baton` ] - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/** Returns `true` strictly when [`SysRunnerFlightCard`] clears Stage-4 (`+1:PROCEED`). */                           // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_sys_runner(card: &SysRunnerFlightCard) -> bool {                                             // | || [C.4] FN_CAN    ||
    SYS_RUNNER_CLOSING_SEALED == 1 && card.macro_cpi > 0 && card.micro_si > 0                                      // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/** Commits `Ok(0x01)` on clean Stage-4 release proof, else `Err(micro_si)`. */                                      // | || [C.4] DOC_CMT   ||
pub const fn commit_sys_runner_baton(card: &SysRunnerFlightCard) -> Result<u32, i8> {                                // | || [C.4] FN_CMT    ||
    if can_commit_sys_runner(card) { Ok(SYS_STAGE4_EXPECTED_BATON) } else { Err(card.micro_si) }                   // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | @closing_contract class=rust_closing.unit_test | archetype=rust_test_suite | role=unit_test_suite               | || [C.4] CONTR_1   ||
// || | @closing_contract+ lifecycle=test_harness | flight_card=true | readiness_probe=true | module_id=true            | || [C.4] CONTR_2   ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, Four Voices & ALGO-02 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Crowns the test suite by confirming both real binaries work cleanly on disk.           : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Converges Tier-4 live binary checks (`0x01`) closing Clean Water Filter.         : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Tier-4 `system` runner reconciled on Hebrews 11:29 / Acts 9:26.         : || [C.5] ENGINE    ||
// ||   :   [witness_proceed] CLEAR:PROCEED - Compiled `omniscaffold` + `_tool` cleared live (`0x01`).                  : || [C.5] W_PROCEED ||
// ||   :   [witness_await]   CLEAR:AWAIT   - Stage-4 system runner resting cleanly at standby.                         : || [C.5] W_AWAIT   ||
// ||   :   [witness_rollback] THROW:ROLLBACK - Live binary subprocess check failed; triage before release.             : || [C.5] W_ROLL    ||
// ||   :   [witness_halt]    TRIP:HALT     - Static ABI caliper or workbench invariant broken fail-closed.             : || [C.5] W_HALT    ||
// ||   :   @scripture_third_key Mark 4:31 (open:WEB) [C100.62[-+-++]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "It's like a grain of mustard seed, which, when it is sown in the earth, though it is less than all         : || [C.5] 3RD_TXT   ||
// ||   :   the seeds that are on the earth,"                                                                           : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+