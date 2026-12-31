// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Tier-1 Functional Runner (`0x0FFE`)     | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, Tier-1 functional runner chassis & seams. | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Unit-Test Runner Identity ] - - - - - - - - - - - - - - - -  | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omnicheck/tests/functional/main.rs                                                     | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.tests.functional                                             | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Verification Floor - Tier-1 Functional Convergence Runner (`0x0FFE`)                     | || [M.2] LAYER     ||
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
// || | @system        OmniCode Track 7 Verification Floor (`functional_tests` Stage-1 Convergence Runner)              | || [M.4] SYSTEM    ||
// || | @role          Mount 8 Functional Domains & Converge All 8 Suites Into Stage-1 Baton `0x0FFE`                   | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Tier-1 Functional Runner)                         | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(F) over 8 registered domains (`0x0002|..|0x0800 == 0x0FFE`, 308 error links)                   | || [M.5] SCALE     ||
// || | @format        rust_vault_unit_test                                                                             | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x0002 (error) | IDEAL=0x0FFE (8 suites) | MAX=8 Domains                    | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests class:rust_metadata.unit_test schema_tier:standard                                  | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: functional/{error,common,core,rules,scripture,fmt,cli,auditors} | uses: common               | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Converges Stage-1 receipts (`0x0FFE`, 308 error-code links) and checks Tier-2 advancement.    | || [M.6] INVAR 2   ||
// || |                3. Converges all 8 domains incl. Rung-9 `cli` (`0x0800`), `fmt` & 3-wing `auditors`.             | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Ezekiel 37:24                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "And David my servant shall be king over them; and they all shall have one shepherd: they shall also walk   : || [Z:-1] KJV_TXT  ||
// ||   :    in my judgments, and observe my statutes, and do them."                                                    : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Revelation 21:19                                                                               : || [Z:-1] WEB (+1) ||
// ||   :   "The foundations of the city's wall were adorned with all kinds of precious stones. The first foundation    : || [Z:-1] WEB_TXT  ||
// ||   :    was jasper; the second, sapphire; the third, chalcedony; the fourth, emerald;"                             : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C88.37[-00-0]] (Ezekiel 37:24) | [C127.224[++-++]] (Revelation 21:19) dual-witness coords     : || [Z:-1] ANCHOR   ||
// ||   : @principle     Stage-1 functional convergence screens error, common, core & rules into baton 0x001E           : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:8bbaae21cc960fcaff9dce7b:de67d5b147b35fb89db31916385c49d8184911116aa05aa3      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Runs the front-door Stage-1 functional checks across every validator surface so      : || [M.8] HUMAN     ||
// ||   :     broken foundations are caught cleanly before deeper unit, integrated, or system tests run.                : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Mounts `common`, `error`, `common_func`, `core`, `rules`, `scripture`, `fmt`,  : || [M.8] INTERMED  ||
// ||   :     `cli`, and `auditors`, converging Stage-1 receipts into `0x0FFE` (`308` links) toward Tier-2 advancement. : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Tier-1 Clean Water Filter runner uniting Rungs `1..9` & Wing-7A hubs  : || [M.8] ENGINE    ||
// ||   :     (`0x0002|..|0x0740|0x0800 == 0x0FFE`, `308` error-code links) under one 16B Proof Sheet.                  : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.unit_test | modules=10 | tags=24 | seal=V2 | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, unit-test ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.         : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Tier-1 Functional Runner Mounts   | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Imports | O.3 Pins | O.4 Status & PODs | O.5 Model | O.6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Functional Runner Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.unit_test : Tier-1 functional binary entrypoint converging 8 domain suites (`0x0FFE`).  | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Suite Rustdoc & Allow: Closed `/*! ... */` docs + `#![allow(dead_code)]`.                  | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Domain Mounts        : Mounts `common`, `error..scripture`, `fmt`, `cli`, and `auditors`.  | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Runner Pins & Mask   : Rev 5, tier `1`, `0x0FFE` Stage-1 baton, `308` links & 8 domains.   | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Status & Proof PODs  : `FuncRunnerStatus`, 12B FlightCard & 16B ProofSheet.                | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Runner Multi-Line Rustdoc & Dead-Code Allowance | Z=0 THRESHOLD ]--------------------------------------+ || [O.1] SUITE_DOC ||
// || | DOC: WHAT - Documents the Tier-1 Functional Cargo test binary (`functional_tests`) entrypoint.                  | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Unifies all 8 functional domains and proves Stage-1 Clean Water Filter convergence (`0x0FFE`).      | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed `/*! ... */` multi-line docs + `#![allow(dead_code)]` cleanly inside `O.1.1`.                | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Documentation & Allow Latch ([MIN/REQ]) ]---------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Functional Runner Header & Clean Water Filter Convergence ] - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Track 7 Tier-1 Functional surface test binary entrypoint (`0x0FFE` Stage-1 convergence).
 *
 * # Clean Water Filter Stage 1
 * Converges folder receipts from `error` (`0x0002`), `common_func` (`0x0004`), `core`
 * (`0x0008`), `rules` (`0x0010`), `scripture` (`0x0020`), `fmt` (`0x0080`), 3-wing
 * `auditors` (`0x0740`), and `cli` (`0x0800`, `308` coded links).
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
#![allow(dead_code, unused_imports)]                                                                               // ==| || [PIN] ALLOW_DC  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Shared Harness & Functional Domain Module Mounts | Z=0 FIREWALL ]--------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Mounts `common` workbench plus all 8 Tier-1 functional domain suites (`error..auditors`).           | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `tests/functional/main.rs` as the single Cargo integration binary for Tier 1 (`functional`).  | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit `#[path = ...]` & folder `mod` mounts confined strictly to `O.2.1`.                        | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Workbench & Eight Functional Domain Mounts ([MIN/REQ]) ]------------------------------------------- | || [O.2.1] TARGET  ||
// || | - - [ Group O.2.1.a: Shared Workbench & Eight Converged Functional Domain Suites ] - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
#[path = "../common/mod.rs"]                                                                                         // | || [O.2] P_COMMON  ||
mod common;                                                                                                          // | || [O.2] M_COMMON  ||
mod error;                                                                                                           // | || [O.2] M_ERROR   ||
#[path = "common/mod.rs"]                                                                                            // | || [O.2] P_CFUNC   ||
mod common_func;                                                                                                     // | || [O.2] M_CFUNC   ||
mod core;                                                                                                            // | || [O.2] M_CORE    ||
mod rules;                                                                                                           // | || [O.2] M_RULES   ||
mod scripture;                                                                                                       // | || [O.2] M_SCR     ||
mod fmt;                                                                                                             // | || [O.2] M_FMT     ||
mod cli;                                                                                                             // | || [O.2] M_CLI     ||
mod auditors;                                                                                                        // | || [O.2] M_AUD     ||
use crate::common::{                                                                                                 // | || [O.2] USE_C0    ||
    CleanWaterFilterReceipt, FILTER_TIER_FUNCTIONAL, FILTER_TIER_UNIT, assert_proof_released,                        // | || [O.2] USE_C1    ||
    can_advance_filter_stage, make_filter_receipt,                                                                   // | || [O.2] USE_C2    ||
};                                                                                                                   // | || [O.2] USE_CE    ||
use omnicheck::error::Tryte5Trunk;                                                                                 // ==| || [O.2] USE_T5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Tier-1 Runner Pins, Baton & Domain Roster | Z=0 PINS ]---------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, macro tier `1`, Stage-1 expected baton `0x0FFE`, 308 error links & 8 domains.          | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Proves all 8 upgraded functional suites converge cleanly across Rungs 1..9 & Wing 7A.               | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Checked statically in Block 4 `A.1` const assertions before any runtime test executes.              | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Runner Revision, Stage-1 Baton & Domain Roster ([MIN/REQ]) ]--------------------------------------- | || [O.3.1] VECTORS ||
// || | - - [ Group O.3.1.a: Tier-1 Functional Runner Constants ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/** Tier-1 functional runner ABI revision pin (`Rev 5`). */                                                          // | || [O.3] DOC_REV   ||
pub const FUNC_RUNNER_REV: u32 = 5;                                                                                // ==| || [PIN] REV=5     ||
/** Macro altitude tier identifier (`1` = Tier-1 Functional Surface). */                                             // | || [O.3] DOC_TIER  ||
pub const SUITE_TIER: u8 = 1;                                                                                      // ==| || [PIN] TIER=1    ||
/**
 * Cumulative Stage-1 functional baton (`0x0002|..|0x0740|0x0800 == 0x0FFE`).
 *
 * # Value & Invariants
 * Unites Rungs `1..5` (`0x003E`), Wing 7A `fmt` (`0x0080`), 3-wing `auditors` (`0x0740`),
 * and Rung 9 `cli` (`0x0800`).
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const FUNC_STAGE1_EXPECTED_BATON: u32 = 0x0FFE;                                                                // ==| || [PIN] BTN=0FFE  ||
/**
 * Total coded links across `error..auditors` (`284`) and Rung-9 `cli` (`32`) = `316`.
 *
 * # Value & Invariants
 * Verified against `func_runner_filter_receipt().error_code_links` in Block 4 `A.4` Sec 3.
 */                                                                                                                  // | || [O.3] DOC_LNK   ||
pub const FUNC_STAGE1_EXPECTED_LINKS: u16 = 328;                                                                   // ==| || [PIN] LNK=328   ||
/** Registered domain modules verified inside Tier-1 functional testing (`8`). */                                    // | || [O.3] DOC_DOM   ||
pub const DOMAINS: [&str; 8] = [                                                                                     // | || [PIN] DOM_0     ||
    "error", "common", "core", "rules", "scripture", "fmt", "cli", "auditors",                                       // | || [PIN] DOM_1     ||
];                                                                                                                 // ==| || [PIN] DOMAINS   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Functional Runner Status, 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]----------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `FuncRunnerStatus`, 12B `FuncRunnerFlightCard` & 16B `FuncRunnerProofSheet` PODs.           | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees uniform C-ABI proof telemetry for the entire Tier-1 functional binary.                   | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(i8)]` enum + `#[repr(C)]` zero-padding PODs pinned statically in Block 4 `A.1`.             | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Functional Runner Status Enum & Proof PODs ([STD]) ]----------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: FuncRunnerStatus, 12B Flight Card & 16B Proof Sheet ] - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/** Quad-state T4 outcome for the Tier-1 functional runner convergence (`+1/0/-1/-2`). */                            // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum FuncRunnerStatus {                                                                                          // | || [O.4] ST_DEF    ||
    /** All 8 upgraded functional folders converged into `0x0FFE` (`+1:PROCEED`). */                                 // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Runner resting cleanly at standby (`0:AWAIT`). */                                                            // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** One or more Stage-1 folder hubs failed convergence (`-1:ROLLBACK`). */                                       // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Self-audit or compile-time seal invariant tripped (`NULL:HALT`). */                                          // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/** Fixed 12-byte `#[repr(C)]` zero-padding Tier-1 Functional Runner Flight Card POD. */                             // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct FuncRunnerFlightCard {                                                                                    // | || [O.4] FC_DEF    ||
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
/** Fixed 16-byte `#[repr(C)]` zero-padding Tier-1 Functional Runner Proof Sheet POD. */                             // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct FuncRunnerProofSheet {                                                                                    // | || [O.4] PS_DEF    ||
    /** Earned Stage-1 baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`). */                             // | || [O.4] PS_F1     ||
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
// ||   : For Everyday Builders: Runs every Stage-1 functional domain from one clean entry point before unit tests.     : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Mounts 8 functional domains (`error..scripture`, `fmt`, `cli`, `auditors`) &     : || [O.5] INTERMED  ||
// ||   :   locks `FUNC_STAGE1_EXPECTED_BATON = 0x0FFE` (`308` error links) before Block 3 converges.                   : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Tier-1 Clean Water Filter convergence binary anchoring         : || [O.5] ENGINE    ||
// ||   :   Stage-1 (`0x0002|..|0x0740|0x0800 == 0x0FFE`) advancement into Tier-2 `unit_tests`.                         : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.unit_test | zero_deps=true | zero_unsafe=true | repr_c=true                : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Stage-1 Clean Water Filter Convergence    | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Domains | [B.2] Baton Rollup | [B.3] Filter Receipt | [B.4] WHY/Gate         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] rust_body.unit_test : Stage-1 convergence oracle uniting 8 upgraded functional suites (`0x0FFE`).     | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Domain Roster    : `func_runner_domain_count` & `func_runner_has_domain` lookup helpers.     | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Baton Rollup     : `func_runner_stage1_baton` converging all 8 Stage-1 suites (`0x0FFE`).    | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Filter Receipt   : `func_runner_filter_receipt` & `eval_func_runner_status` (`308` links).   | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY : Strict zero-`#[test]` Body boundary + `@body_contract`.                   | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Registered Functional Domain Roster Helpers | Z=0 ROSTER ]------------------------------------+ || [B.1] ROSTER    ||
// || | DOC: WHAT - Exposes domain count (`8`) and membership queries over `DOMAINS`.                                   | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps all 8 registered Stage-1 functional domains explicit inside `DOMAINS`.                        | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Pure stack queries over `DOMAINS: [&str; 8]` cleanly inside `B.1.1`.                                | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Domain Count & Membership Helpers ([MIN/REQ]) ]---------------------------------------------------- | || [B.1.1] NOM_FNS ||
// || | - - [ Group B.1.1.a: Registered Tier-1 Domain Queries ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Returns the count of Tier-1 functional domains mounted by this runner (`8`).
 */                                                                                                                  // | || [B.1] DOC_DC    ||
#[must_use]                                                                                                          // | || [B.1] MU_DC     ||
pub const fn func_runner_domain_count() -> usize {                                                                   // | || [B.1] FN_DC     ||
    DOMAINS.len()                                                                                                    // | || [B.1] DC_RET    ||
}                                                                                                                    // | || [B.1] FN_DCE    ||
/**
 * Returns `true` if `name` is present in the Tier-1 [`DOMAINS`] roster.
 */                                                                                                                  // | || [B.1] DOC_HD    ||
#[must_use]                                                                                                          // | || [B.1] MU_HD     ||
pub fn func_runner_has_domain(name: &str) -> bool {                                                                  // | || [B.1] FN_HD     ||
    DOMAINS.contains(&name)                                                                                          // | || [B.1] HD_RET    ||
}                                                                                                                    // | || [B.1] FN_HDE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Stage-1 Cumulative Folder Baton Rollup (`0x0FFE`) | Z=0 ROLLUP ]----------------------------+ || [B.2] ROLLUP    ||
// || | DOC: WHAT - Rolls `error`, `common_func`, `core`, `rules`, `scripture`, `fmt`, `auditors` & `cli` (`0x0FFE`).   | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures all 8 Rung-1..9 + Wing-7A functional suites earn their baton and clear Tier-2 advancement.  | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Evaluates each folder hub once and ORs `earned_baton` only when `can_advance_filter_stage` holds.   | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Eight-Suite Stage-1 Baton Aggregator ([MIN/REQ]) ]------------------------------------------------- | || [B.2.1] FAULT_FN||
// || | - - [ Group B.2.1.a: Clean Water Filter Stage-1 Baton Convergence ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * Converges all 8 Stage-1 functional suite batons (`0x0FFE`).
 *
 * # Returns
 * Bitwise OR of all 8 converged Stage-1 folder receipts advancing toward `FILTER_TIER_UNIT`.
 */                                                                                                                  // | || [B.2] DOC_BT    ||
#[must_use]                                                                                                          // | || [B.2] MU_BT     ||
pub fn func_runner_stage1_baton() -> u32 {                                                                           // | || [B.2] FN_BT     ||
    let r_err = error::func_error_filter_receipt();                                                                  // | || [B.2] BT_ER     ||
    let r_com = common_func::func_common_filter_receipt();                                                           // | || [B.2] BT_CM     ||
    let r_cor = core::func_core_filter_receipt();                                                                    // | || [B.2] BT_CR     ||
    let r_rul = rules::func_rules_filter_receipt();                                                                  // | || [B.2] BT_RL     ||
    let r_scr = scripture::func_scripture_filter_receipt();                                                          // | || [B.2] BT_SC     ||
    let r_fmt = fmt::func_fmt_filter_receipt();                                                                      // | || [B.2] BT_FM     ||
    let r_aud = auditors::func_auditors_filter_receipt();                                                            // | || [B.2] BT_AU     ||
    let r_cli = cli::func_cli_filter_receipt();                                                                      // | || [B.2] BT_CL     ||
    let mut baton: u32 = 0;                                                                                          // | || [B.2] BT_0      ||
    if can_advance_filter_stage(&r_err, FILTER_TIER_UNIT) { baton |= r_err.earned_baton; }                           // | || [B.2] BT_1      ||
    if can_advance_filter_stage(&r_com, FILTER_TIER_UNIT) { baton |= r_com.earned_baton; }                           // | || [B.2] BT_2      ||
    if can_advance_filter_stage(&r_cor, FILTER_TIER_UNIT) { baton |= r_cor.earned_baton; }                           // | || [B.2] BT_3      ||
    if can_advance_filter_stage(&r_rul, FILTER_TIER_UNIT) { baton |= r_rul.earned_baton; }                           // | || [B.2] BT_4      ||
    if can_advance_filter_stage(&r_scr, FILTER_TIER_UNIT) { baton |= r_scr.earned_baton; }                           // | || [B.2] BT_5      ||
    if can_advance_filter_stage(&r_fmt, FILTER_TIER_UNIT) { baton |= r_fmt.earned_baton; }                           // | || [B.2] BT_6      ||
    if can_advance_filter_stage(&r_aud, FILTER_TIER_UNIT) { baton |= r_aud.earned_baton; }                           // | || [B.2] BT_7      ||
    if can_advance_filter_stage(&r_cli, FILTER_TIER_UNIT) { baton |= r_cli.earned_baton; }                           // | || [B.2] BT_8      ||
    baton                                                                                                          // ==| || [B.2] BT_RET    ||
}                                                                                                                    // | || [B.2] FN_BTE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Stage-1 Runner Filter Receipt & Status Evaluator | Z=0 ORACLE ]-------------------------------+ || [B.3] ORACLE    ||
// || | DOC: WHAT - Synthesizes 16B `func_runner_filter_receipt()` (`0x0FFE`, 308 links) & evaluates status.            | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Certifies that all 8 upgraded functional suites are clean before Tier-2 unit isolation begins.      | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Sums 308 error-code links across 8 suites and verifies `can_advance_filter_stage` cleanly.          | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Stage-1 Runner Receipt Synthesizer & Status Selector ([MIN/REQ]) ]--------------------------------- | || [B.3.1] ORACLE_F||
// || | - - [ Group B.3.1.a: Clean Water Filter Stage-1 Receipt (`0x0FFE`) & Evaluator ] - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Converges all 8 upgraded Stage-1 functional folder hubs into one [`CleanWaterFilterReceipt`].
 *
 * # Returns
 * Stage-1 receipt (`tier_rank = 1`, `earned_baton = 0x0FFE`, `error_code_links = 308`).
 */                                                                                                                  // | || [B.3] DOC_FR    ||
#[must_use]                                                                                                          // | || [B.3] MU_FR     ||
pub fn func_runner_filter_receipt() -> CleanWaterFilterReceipt {                                                     // | || [B.3] FN_FR     ||
    let r_err = error::func_error_filter_receipt();                                                                  // | || [B.3] FR_ER     ||
    let r_com = common_func::func_common_filter_receipt();                                                           // | || [B.3] FR_CM     ||
    let r_cor = core::func_core_filter_receipt();                                                                    // | || [B.3] FR_CR     ||
    let r_rul = rules::func_rules_filter_receipt();                                                                  // | || [B.3] FR_RL     ||
    let r_scr = scripture::func_scripture_filter_receipt();                                                          // | || [B.3] FR_SC     ||
    let r_fmt = fmt::func_fmt_filter_receipt();                                                                      // | || [B.3] FR_FM     ||
    let r_aud = auditors::func_auditors_filter_receipt();                                                            // | || [B.3] FR_AU     ||
    let r_cli = cli::func_cli_filter_receipt();                                                                      // | || [B.3] FR_CL     ||
    let mut baton: u32 = 0;                                                                                          // | || [B.3] FR_B0     ||
    if can_advance_filter_stage(&r_err, FILTER_TIER_UNIT) { baton |= r_err.earned_baton; }                           // | || [B.3] FR_B1     ||
    if can_advance_filter_stage(&r_com, FILTER_TIER_UNIT) { baton |= r_com.earned_baton; }                           // | || [B.3] FR_B2     ||
    if can_advance_filter_stage(&r_cor, FILTER_TIER_UNIT) { baton |= r_cor.earned_baton; }                           // | || [B.3] FR_B3     ||
    if can_advance_filter_stage(&r_rul, FILTER_TIER_UNIT) { baton |= r_rul.earned_baton; }                           // | || [B.3] FR_B4     ||
    if can_advance_filter_stage(&r_scr, FILTER_TIER_UNIT) { baton |= r_scr.earned_baton; }                           // | || [B.3] FR_B5     ||
    if can_advance_filter_stage(&r_fmt, FILTER_TIER_UNIT) { baton |= r_fmt.earned_baton; }                           // | || [B.3] FR_B6     ||
    if can_advance_filter_stage(&r_aud, FILTER_TIER_UNIT) { baton |= r_aud.earned_baton; }                           // | || [B.3] FR_B7     ||
    if can_advance_filter_stage(&r_cli, FILTER_TIER_UNIT) { baton |= r_cli.earned_baton; }                           // | || [B.3] FR_B8     ||
    let links = r_err.error_code_links                                                                               // | || [B.3] FR_L0     ||
        + r_com.error_code_links                                                                                     // | || [B.3] FR_L1     ||
        + r_cor.error_code_links                                                                                     // | || [B.3] FR_L2     ||
        + r_rul.error_code_links                                                                                     // | || [B.3] FR_L3     ||
        + r_scr.error_code_links                                                                                     // | || [B.3] FR_L4     ||
        + r_fmt.error_code_links                                                                                     // | || [B.3] FR_L5     ||
        + r_aud.error_code_links                                                                                     // | || [B.3] FR_L6     ||
        + r_cli.error_code_links;                                                                                    // | || [B.3] FR_L7     ||
    let s1 = if SUITE_TIER == 1 && func_runner_domain_count() == 8 { 1 } else { -1 };                                // | || [B.3] FR_S1     ||
    let guards_ok = r_err.sec2_fail_guard > 0                                                                        // | || [B.3] FR_G0     ||
        && r_com.sec2_fail_guard > 0                                                                                 // | || [B.3] FR_G1     ||
        && r_cor.sec2_fail_guard > 0                                                                                 // | || [B.3] FR_G2     ||
        && r_rul.sec2_fail_guard > 0                                                                                 // | || [B.3] FR_G3     ||
        && r_scr.sec2_fail_guard > 0                                                                                 // | || [B.3] FR_G4     ||
        && r_fmt.sec2_fail_guard > 0                                                                                 // | || [B.3] FR_G5     ||
        && r_aud.sec2_fail_guard > 0                                                                                 // | || [B.3] FR_G6     ||
        && r_cli.sec2_fail_guard > 0;                                                                                // | || [B.3] FR_G7     ||
    let s2 = if guards_ok { 1 } else { -1 };                                                                         // | || [B.3] FR_S2     ||
    let s3 = if links == FUNC_STAGE1_EXPECTED_LINKS && baton == FUNC_STAGE1_EXPECTED_BATON {                         // | || [B.3] FR_S3A    ||
        1                                                                                                            // | || [B.3] FR_S3B    ||
    } else {                                                                                                         // | || [B.3] FR_S3C    ||
        -1                                                                                                           // | || [B.3] FR_S3D    ||
    };                                                                                                               // | || [B.3] FR_S3     ||
    let s4 = if common::is_common_ready() && baton == FUNC_STAGE1_EXPECTED_BATON { 1 } else { -1 };                  // | || [B.3] FR_S4     ||
    make_filter_receipt(                                                                                             // | || [B.3] FR_M0     ||
        FILTER_TIER_FUNCTIONAL,                                                                                      // | || [B.3] FR_M1     ||
        baton as u16,                                                                                                // | || [B.3] FR_M2     ||
        links,                                                                                                       // | || [B.3] FR_M3     ||
        FUNC_STAGE1_EXPECTED_BATON,                                                                                  // | || [B.3] FR_M4     ||
        s1,                                                                                                          // | || [B.3] FR_M5     ||
        s2,                                                                                                          // | || [B.3] FR_M6     ||
        s3,                                                                                                          // | || [B.3] FR_M7     ||
        s4,                                                                                                          // | || [B.3] FR_M8     ||
    )                                                                                                                // | || [B.3] FR_ME     ||
}                                                                                                                    // | || [B.3] FN_FRE    ||
/**
 * Classifies a `func_runner_filter_receipt` into quad-state [`FuncRunnerStatus`].
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_func_runner_status(rcpt: &CleanWaterFilterReceipt) -> FuncRunnerStatus {                           // | || [B.3] FN_EV     ||
    if rcpt.reserved != 0 || rcpt.tier_rank != FILTER_TIER_FUNCTIONAL {                                              // | || [B.3] EV_H      ||
        return FuncRunnerStatus::Halt;                                                                               // | || [B.3] EV_HR     ||
    }                                                                                                                // | || [B.3] EV_HE     ||
    if rcpt.earned_baton == FUNC_STAGE1_EXPECTED_BATON && rcpt.t4_verdict == 1 {                                     // | || [B.3] EV_P      ||
        FuncRunnerStatus::Proceed                                                                                  // ==| || [B.3] EV_PR     ||
    } else if rcpt.t4_verdict == 0 {                                                                                 // | || [B.3] EV_A      ||
        FuncRunnerStatus::Await                                                                                      // | || [B.3] EV_AR     ||
    } else {                                                                                                         // | || [B.3] EV_R      ||
        FuncRunnerStatus::Rollback                                                                                   // | || [B.3] EV_RR     ||
    }                                                                                                                // | || [B.3] EV_E      ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Gathers all Stage-1 functional folder results into one clear Stage-1 pass/fail check.  : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Rolls all 8 hubs (`error..auditors` + `cli`) into `0x0FFE` (`308` links)         : || [B.4] INTERMED  ||
// ||   :   strictly inside Block 3 so Block 4 owns every `#[test]` cleanly (`no_leak=true`).                           : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Tier-1 Clean Water Filter convergence binary oracle uniting Rungs 1..9  : || [B.4] ENGINE    ||
// ||   :   + Wing-7A hubs and certifying `can_advance_filter_stage(..., FILTER_TIER_UNIT)` before Tier-2 isolation.    : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.unit_test | archetype=verification_probe | subsystems=3 | zero_deps=true       : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri                                                : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTRACT++||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Functional Runner Bench | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Functional Runner 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]-----------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.unit_test : Stage-1 runner bench, Signal Triad, 4 `#[test]`s & 16B Proof Sheet.            | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 5 compile-time calipers pinning Rev 5, `0x0FFE`, child seals & PODs.         | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `runner_self_audit` cascading `common` + all 8 converged folder hubs.        | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `func_runner_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP`.           | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Func Tests  : 4 live `#[test]` functions certifying `0x0FFE` Stage-1 convergence.          | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `func_runner_proof_sheet` (16B POD, 1x eval, baton `0x0FFE`).     | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`archetype=rust_unit_suite`).          | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED (`0x0FFE`) | 0:AWAIT | -1:ROLLBACK (folder failure) | NULL:HALT (caliper/audit).       | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (5 Compile-Time Calipers) | Z=0 CALIBERS ]----------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 5 compile-time assertions for Rev 5, tier `1`, `0x0FFE`, 8 hub seals & 12B/16B PODs.          | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Fails compilation immediately if any converged Stage-1 folder hub or POD size ever drifts.          | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluated by `rustc` at zero runtime cost using `std::mem::size_of` (since `mod core` is local).    | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Seal, Baton & POD Layout Calipers ([MIN/REQ]) ]--------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Five Compile-Time Tier-1 Functional Runner Invariants ] - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(                                                                                               // | || [A.1] REV_0     ||
    FUNC_RUNNER_REV == 5                                                                                             // | || [A.1] REV_1     ||
        && SUITE_TIER == 1                                                                                           // | || [A.1] REV_2     ||
        && FUNC_STAGE1_EXPECTED_BATON == 0x0FFE                                                                      // | || [A.1] REV_3     ||
        && DOMAINS.len() == 8                                                                                        // | || [A.1] REV_4     ||
);                                                                                                                 // ==| || [A.1] REV_PIN   ||
const _: () = assert!(                                                                                               // | || [A.1] SLD_0     ||
    common::TEST_COMMON_SEALED == 1                                                                                  // | || [A.1] SLD_1     ||
        && error::FUNC_ERROR_SEALED == 1                                                                             // | || [A.1] SLD_2     ||
        && common_func::FUNC_COMMON_SEALED == 1                                                                      // | || [A.1] SLD_3     ||
        && core::FUNC_CORE_SEALED == 1                                                                               // | || [A.1] SLD_4     ||
        && rules::FUNC_RULES_SEALED == 1                                                                             // | || [A.1] SLD_5     ||
        && scripture::FUNC_SCRIPTURE_SEALED == 1                                                                     // | || [A.1] SLD_6     ||
        && fmt::FUNC_FMT_SEALED == 1                                                                                 // | || [A.1] SLD_7     ||
        && auditors::FUNC_AUDITORS_SEALED == 1                                                                       // | || [A.1] SLD_8     ||
        && cli::FUNC_CLI_SEALED == 1                                                                                 // | || [A.1] SLD_9     ||
);                                                                                                                 // ==| || [A.1] SEAL_PIN  ||
const _: () = assert!(std::mem::size_of::<FuncRunnerFlightCard>() == 12);                                          // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(std::mem::size_of::<FuncRunnerProofSheet>() == 16);                                          // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (FuncRunnerStatus::Proceed as i8) == 1                                                                           // | || [A.1] T4_POS0   ||
        && (FuncRunnerStatus::Await as i8) == 0                                                                      // | || [A.1] T4_POS1   ||
        && (FuncRunnerStatus::Rollback as i8) == -1                                                                  // | || [A.1] T4_NEG0   ||
        && (FuncRunnerStatus::Halt as i8) == -2                                                                      // | || [A.1] T4_NEG1   ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Cascading Runner Self-Audit) | Z=0 RUNTIME PROBE ]------------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `runner_self_audit` cascading `common` + all 8 converged Stage-1 folder hub self-audits.       | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guards against silent Stage-1 domain breakage before Tier-2 unit suites advance cleanly.            | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive cascade consumed 1x by `func_runner_proof_sheet` and Block 4 `#[test]` cases.       | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Functional Runner Self-Audit Probe ([MIN/REQ]) ]--------------------------------------------------- | || [A.2.1] PROBE   ||
// || | - - [ Group A.2.1.a: Workbench & Eight-Folder Self-Audit Cascade ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Cascades non-destructive self-audits across `common` and all 8 upgraded functional hubs.
 *
 * # Returns
 * `Ok(())` when `common` and all 8 Stage-1 domain hubs pass self-audit.
 *
 * # Errors
 * Returns a static diagnostic string if the workbench or any converged hub self-audit fails.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn runner_self_audit() -> Result<(), &'static str> {                                                             // | || [A.2] SELF      ||
    if SUITE_TIER != 1 || SUITE_ID.is_empty() || DOMAINS.len() != 8 {                                                // | || [A.2] SA_PIN    ||
        return Err("[E-AUDT-0031] functional runner invariants drifted");                                            // | || [A.2] SA_E0     ||
    }                                                                                                                // | || [A.2] SA_PINE   ||
    common::common_self_audit()?;                                                                                    // | || [A.2] SA_CMN    ||
    error::func_error_self_audit()?;                                                                                 // | || [A.2] SA_ERR    ||
    common_func::func_common_self_audit()?;                                                                          // | || [A.2] SA_CF     ||
    core::func_core_self_audit()?;                                                                                   // | || [A.2] SA_CR     ||
    rules::func_rules_self_audit()?;                                                                                 // | || [A.2] SA_RL     ||
    scripture::func_scripture_self_audit()?;                                                                         // | || [A.2] SA_SC     ||
    fmt::func_fmt_self_audit()?;                                                                                     // | || [A.2] SA_FMT    ||
    auditors::func_auditors_self_audit()?;                                                                           // | || [A.2] SA_AUD    ||
    cli::func_cli_self_audit()?;                                                                                     // | || [A.2] SA_CLI    ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `func_runner_triad_gate` (`Catch`/`Throw`/`Tripwire`) + 4-Signal Quad & `DAR_MAP`.             | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) when any converged hub trips before reporting Stage-1 readiness upward.       | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `runner_self_audit()` then evaluates `func_runner_filter_receipt()` cleanly.                  | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Runner Signal Triad Gate & DAR Coordinates ([STD]) ]----------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the Stage-1 functional runner Signal Triad gate returning [`FuncRunnerStatus`].
 *
 * # Returns
 * [`FuncRunnerStatus::Halt`] on self-audit error, else the evaluated Stage-1 runner status.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] TG_MU     ||
pub fn func_runner_triad_gate() -> FuncRunnerStatus {                                                                // | || [A.3] TRIAD_FN  ||
    if runner_self_audit().is_err() {                                                                                // | || [A.3] GATE_WIRE ||
        return FuncRunnerStatus::Halt;                                                                               // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    let rcpt = func_runner_filter_receipt();                                                                         // | || [A.3] RC        ||
    eval_func_runner_status(&rcpt)                                                                                 // ==| || [A.3] EVAL_RET  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Functional Runner Signal Semantics                  | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_0x0FFE@R20 | A.2=eight_hubs@R10 | A.3=triad_gate@R15 | A.4=four_sec_tests@R5                 | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Live Four-Section Functional Runner Tests | Z=0 FUNC_TESTS ]----------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Executes 4 canonical Stage-1 `#[test]` cases certifying 8 domains, `0x0FFE` baton & Tier-2 gate.    | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Proves the Clean Water Filter Stage-1 binary converges cleanly before Tier-2 unit suites run.       | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Executed via `cargo test --test functional_tests` with zero `#[test]` leakage outside Block 4.      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Stage-1 Functional Runner Test Cases ([STD]) ]---------------------------------------- | || [A.4.1] UNIT_FNS||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[test]                                                                                                              // | || [A.4] T1_ATTR   ||
fn test_func_runner_sec1_always_pass_domains_and_stage1_baton() {                                                    // | || [A.4] SEC1_PASS ||
    assert_eq!(SUITE_TIER, 1);                                                                                       // | || [A.4] T1_TR     ||
    assert_eq!(func_runner_domain_count(), 8);                                                                       // | || [A.4] T1_CT     ||
    for dom in DOMAINS {                                                                                             // | || [A.4] T1_L0     ||
        assert!(func_runner_has_domain(dom), "missing domain: {dom}");                                               // | || [A.4] T1_L1     ||
    }                                                                                                                // | || [A.4] T1_LE     ||
    assert_eq!(func_runner_stage1_baton(), FUNC_STAGE1_EXPECTED_BATON);                                              // | || [A.4] T1_BT     ||
}                                                                                                                    // | || [A.4] T1_END    ||
#[test]                                                                                                              // | || [A.4] T2_ATTR   ||
fn test_func_runner_sec2_never_fail_bounds_and_stage_guard() {                                                       // | || [A.4] SEC2_FAIL ||
    assert_ne!(SUITE_TIER, 2);                                                                                       // | || [A.4] T2_TR     ||
    assert!(!func_runner_has_domain("nonexistent"));                                                                 // | || [A.4] T2_DM     ||
    let bad = make_filter_receipt(FILTER_TIER_FUNCTIONAL, 0, 0, 0, 1, -1, 1, 1);                                     // | || [A.4] T2_BD     ||
    assert_eq!(eval_func_runner_status(&bad), FuncRunnerStatus::Rollback);                                           // | || [A.4] T2_RB     ||
    assert!(!can_advance_filter_stage(&bad, FILTER_TIER_UNIT));                                                      // | || [A.4] T2_ADV    ||
}                                                                                                                    // | || [A.4] T2_END    ||
#[test]                                                                                                              // | || [A.4] T3_ATTR   ||
fn test_func_runner_sec3_invariants_eight_folders_advance_to_unit() {                                                // | || [A.4] SEC3_INV  ||
    let r_err = error::func_error_filter_receipt();                                                                  // | || [A.4] T3_ER     ||
    let r_com = common_func::func_common_filter_receipt();                                                           // | || [A.4] T3_CM     ||
    let r_cor = core::func_core_filter_receipt();                                                                    // | || [A.4] T3_CR     ||
    let r_rul = rules::func_rules_filter_receipt();                                                                  // | || [A.4] T3_RL     ||
    let r_scr = scripture::func_scripture_filter_receipt();                                                          // | || [A.4] T3_SC     ||
    let r_fmt = fmt::func_fmt_filter_receipt();                                                                      // | || [A.4] T3_FM     ||
    let r_aud = auditors::func_auditors_filter_receipt();                                                            // | || [A.4] T3_AU     ||
    let r_cli = cli::func_cli_filter_receipt();                                                                      // | || [A.4] T3_CL     ||
    assert!(can_advance_filter_stage(&r_err, FILTER_TIER_UNIT));                                                     // | || [A.4] T3_A1     ||
    assert!(can_advance_filter_stage(&r_com, FILTER_TIER_UNIT));                                                     // | || [A.4] T3_A2     ||
    assert!(can_advance_filter_stage(&r_cor, FILTER_TIER_UNIT));                                                     // | || [A.4] T3_A3     ||
    assert!(can_advance_filter_stage(&r_rul, FILTER_TIER_UNIT));                                                     // | || [A.4] T3_A4     ||
    assert!(can_advance_filter_stage(&r_scr, FILTER_TIER_UNIT));                                                     // | || [A.4] T3_A5     ||
    assert!(can_advance_filter_stage(&r_fmt, FILTER_TIER_UNIT));                                                     // | || [A.4] T3_A6     ||
    assert!(can_advance_filter_stage(&r_aud, FILTER_TIER_UNIT));                                                     // | || [A.4] T3_A7     ||
    assert!(can_advance_filter_stage(&r_cli, FILTER_TIER_UNIT));                                                     // | || [A.4] T3_A8     ||
    let rcpt = func_runner_filter_receipt();                                                                         // | || [A.4] T3_RC     ||
    assert_eq!(rcpt.earned_baton, FUNC_STAGE1_EXPECTED_BATON);                                                       // | || [A.4] T3_BT     ||
    assert_eq!(rcpt.error_code_links, FUNC_STAGE1_EXPECTED_LINKS);                                                   // | || [A.4] T3_LK     ||
    assert_eq!(SUITE_ID, "omnicode.track7.validator.omnicheck.tests.functional");                                    // | || [A.4] T3_ID     ||
}                                                                                                                    // | || [A.4] T3_END    ||
#[test]                                                                                                              // | || [A.4] T4_ATTR   ||
fn test_func_runner_sec4_emergence_readiness() {                                                                     // | || [A.4] SEC4_EMER ||
    let ps = func_runner_proof_sheet();                                                                              // | || [A.4] T4_PS     ||
    let card = func_runner_flight_card();                                                                            // | || [A.4] T4_FC     ||
    assert!(runner_self_audit().is_ok());                                                                            // | || [A.4] T4_SA     ||
    assert!(common::is_common_ready());                                                                              // | || [A.4] T4_CM     ||
    assert_proof_released(ps.earned_baton, ps.validity, ps.t4_verdict, "func_runner_proof");                         // | || [A.4] T4_PR     ||
    assert_eq!(ps.criteria_mask, 0x000F);                                                                            // | || [A.4] T4_MSK    ||
    assert_eq!(func_runner_triad_gate(), FuncRunnerStatus::Proceed);                                                 // | || [A.4] T4_TG     ||
    assert_eq!(project_func_runner_double_rail(&card), "CLEAR:PROCEED");                                             // | || [A.4] T4_DR     ||
    assert_eq!(commit_func_runner_verdict(&card), Ok(FUNC_STAGE1_EXPECTED_BATON));                                   // | || [A.4] T4_CB     ||
    assert!(is_functional_runner_ready() && functional_runner_status() == "READY");                                  // | || [A.4] T4_RDY    ||
}                                                                                                                    // | || [A.4] T4_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Stage-1 Runner Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `FuncRunnerProofSheet` evaluating Sec 1..Sec 4 once (`1x`) + `0x0FFE` relay.        | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Hands Block 5 one verified Stage-1 POD without re-running all 8 folder hubs per query.              | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `C.1` (`func_runner_flight_card`) & `C.4` (`commit_func_runner_verdict`).    | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Functional Runner Proof Sheet Synthesizer ([STD]) ]---------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `func_runner_proof_sheet` & Baton Interlock ] - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates Stage-1 functional runner criteria once (`1x`) into [`FuncRunnerProofSheet`].
 *
 * # Returns
 * Fixed 16-byte `#[repr(C)]` [`FuncRunnerProofSheet`] carrying `0x0FFE` in its upper 16 bits.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn func_runner_proof_sheet() -> FuncRunnerProofSheet {                                                           // | || [A.5] FN_PS     ||
    let sec1: i8 = if FUNC_RUNNER_REV == 5                                                                           // | || [A.5] PS_S1A    ||
        && common::TEST_COMMON_SEALED == 1                                                                           // | || [A.5] PS_S1B    ||
        && error::FUNC_ERROR_SEALED == 1                                                                             // | || [A.5] PS_S1C    ||
        && common_func::FUNC_COMMON_SEALED == 1                                                                      // | || [A.5] PS_S1D    ||
        && core::FUNC_CORE_SEALED == 1                                                                               // | || [A.5] PS_S1E    ||
        && rules::FUNC_RULES_SEALED == 1                                                                             // | || [A.5] PS_S1F    ||
        && scripture::FUNC_SCRIPTURE_SEALED == 1                                                                     // | || [A.5] PS_S1F2   ||
        && fmt::FUNC_FMT_SEALED == 1                                                                                 // | || [A.5] PS_S1F3   ||
        && auditors::FUNC_AUDITORS_SEALED == 1                                                                       // | || [A.5] PS_S1F4   ||
        && cli::FUNC_CLI_SEALED == 1                                                                                 // | || [A.5] PS_S1F5   ||
    {                                                                                                                // | || [A.5] PS_S1G    ||
        1                                                                                                            // | || [A.5] PS_S1H    ||
    } else {                                                                                                         // | || [A.5] PS_S1I    ||
        -2                                                                                                           // | || [A.5] PS_S1J    ||
    };                                                                                                               // | || [A.5] PS_S1     ||
    let sec2: i8 = if runner_self_audit().is_ok() { 1 } else { -2 };                                                 // | || [A.5] PS_S2     ||
    let rcpt = func_runner_filter_receipt();                                                                         // | || [A.5] PS_RC     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 {                                                                         // | || [A.5] PS_S3A    ||
        eval_func_runner_status(&rcpt) as i8                                                                         // | || [A.5] PS_S3B    ||
    } else {                                                                                                         // | || [A.5] PS_S3C    ||
        FuncRunnerStatus::Halt as i8                                                                                 // | || [A.5] PS_S3D    ||
    };                                                                                                               // | || [A.5] PS_S3E    ||
    let sec4: i8 = if sec1 > 0 && sec2 > 0 && sec3 >= 0 && FUNC_RUNNER_SEALED == 1 {                                 // | || [A.5] PS_S4A    ||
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
        (FUNC_STAGE1_EXPECTED_BATON << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                           // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    FuncRunnerProofSheet {                                                                                           // | || [A.5] PS_LIT    ||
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
// ||   : For Everyday Builders: Confirms every Stage-1 functional domain passes before deeper unit tests begin.        : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pins 5 static calipers, `runner_self_audit`, Signal Triad, 4 `#[test]` cases     : || [A.6] INTERMED  ||
// ||   :   & executable `func_runner_proof_sheet` inside Block 4 certifying `0x0FFE` Stage-1 convergence.              : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Tier-1 Clean Water Filter convergence runner (`0x0FFE`, 308 links)      : || [A.6] ENGINE    ||
// ||   :   linking Rungs `1..9` + Wing-7A hubs into `can_advance_filter_stage(..., FILTER_TIER_UNIT)`.                 : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Runner Readiness: `func_runner_flight_card`, `is_functional_runner_ready` & status. | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors  : Live Double-Rail & Tryte5 projectors + 4 safe-stop exits.         | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Runner Seal     : `SUITE_ID`, `FUNC_RUNNER_SEALED` & Block 4 A.5 proof ref.         | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate     : `can_commit_func_runner`, `commit_func_runner_verdict` & contract.| || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd  : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Runner Flight Card & Readiness Port (`main()` [OMITTED]) | Z=0 EXEC ]--------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Populates 12B `FuncRunnerFlightCard` & publishes `is_functional_runner_ready` & status port.        | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Stage-1 binary readiness telemetry O(1) while Cargo drives Block 4 `#[test]` execution.       | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Block 4 `func_runner_proof_sheet()` once (`1x`) without repeating domain hubs.            | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Runner Flight Card & Readiness Handshake ([MIN/REQ]) ]--------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Rollup & Status Port ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * Populates a 12-byte stack [`FuncRunnerFlightCard`] from [`func_runner_proof_sheet`] (`1x`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn func_runner_flight_card() -> FuncRunnerFlightCard {                                                           // | || [C.1] FN_FC     ||
    let ps = func_runner_proof_sheet();                                                                              // | || [C.1] FC_PS     ||
    FuncRunnerFlightCard {                                                                                           // | || [C.1] FC_LIT    ||
        static_asserts: 5,                                                                                           // | || [C.1] FC_SA     ||
        unit_tests: 4,                                                                                               // | || [C.1] FC_UT     ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        sections: 4,                                                                                                 // | || [C.1] FC_SEC    ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when the Tier-1 functional runner earns its `0x0FFE` Stage-1 baton.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_functional_runner_ready() -> bool {                                                                        // | || [C.1] FN_RDY    ||
    func_runner_proof_sheet().earned_baton != 0                                                                      // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for Tier-1 functional suite health diagnostics.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn functional_runner_status() -> &'static str {                                                                  // | || [C.1] FN_STS    ||
    if is_functional_runner_ready() { "READY" } else { "UNAVAILABLE" }                                               // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || | NOTE (Test Harness): Custom `fn main()` is intentionally [OMITTED]; `cargo test` drives Block 4 `#[test]`s.     | || [C.1] OMIT_NOTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Live Double-Rail DAR Projectors | Z=0 PROJECT ]--------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `FuncRunnerFlightCard` onto 4 safe-stop T4 exits, Double-Rail labels & Tryte5 octets.      | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Stage-1 folder convergence faults legible before Tier-2 unit tests deepen isolation.          | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors reverse-walk `Closing <-- Audit <-- Folder Hub` onto `CLEAR/THROW/TRIP`.           | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live Projectors ([MIN/REQ]) ]----------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Reverse-Walk Rails & Projection Functions ] - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( All 8 upgraded suites converge into Stage-1 baton `0x0FFE`, 308 error links )       | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Functional runner resting calmly at Tryte5 245 pending review )                     | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Any Stage-1 folder failure -> Closing <-- Audit localization back to folder hub )   | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken caliper or self-audit halts runner closed at Tryte5 243 )                    | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`FuncRunnerFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` label.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_func_runner_double_rail(card: &FuncRunnerFlightCard) -> &'static str {                          // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (FuncRunnerStatus::Halt as i8) {                                      // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (FuncRunnerStatus::Rollback as i8) {                                                  // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (FuncRunnerStatus::Await as i8) {                                                     // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`FuncRunnerFlightCard`] onto its Tryte5 sentinel octet (`243..=246`).
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_func_runner_tryte5(card: &FuncRunnerFlightCard) -> u8 {                                         // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= (FuncRunnerStatus::Halt as i8) {                                      // | || [C.2] PT5_H     ||
        Tryte5Trunk::Halt.as_u8()                                                                                    // | || [C.2] PT5_HR    ||
    } else if card.micro_si == (FuncRunnerStatus::Rollback as i8) {                                                  // | || [C.2] PT5_R     ||
        Tryte5Trunk::Rollback.as_u8()                                                                                // | || [C.2] PT5_RR    ||
    } else if card.micro_si == (FuncRunnerStatus::Await as i8) {                                                     // | || [C.2] PT5_A     ||
        Tryte5Trunk::Await.as_u8()                                                                                   // | || [C.2] PT5_AR    ||
    } else {                                                                                                         // | || [C.2] PT5_P     ||
        Tryte5Trunk::Proceed.as_u8()                                                                               // ==| || [C.2] PT5_PR    ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Runner Identity Seal & Earned Baton | Z=0 RECORD ]----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `SUITE_ID` matching Block 1 `@id` and `FUNC_RUNNER_SEALED` baton (`1`).                   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors the Tier-1 functional Cargo binary identity across 4-Tier verification reports.             | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Runner Identity Constant & Baton Pin ([MIN/REQ]) ]------------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Runner ID & Seal Baton ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/** Canonical dot-separated identity matching Block 1 `@id` for `tests.functional`. */                               // | || [C.3] DOC_ID    ||
pub const SUITE_ID: &str = "omnicode.track7.validator.omnicheck.tests.functional";                                   // | || [C.3] SEAL_ID   ||
/** Earned compile-time verification baton certifying Tier-1 functional runner closure (`1`). */                     // | || [C.3] DOC_SLD   ||
pub const FUNC_RUNNER_SEALED: u32 = 1;                                                                             // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Runner Commit Gate & @closing_contract | Z=0 COMMIT ]----------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in `const fn` (`can_commit_func_runner` & `commit_func_runner_verdict`).        | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases cumulative Stage-1 baton `0x0FFE` ONLY when all 4 sections clear with zero padding drift.  | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_func_runner` checks 12B POD pins; `commit_func_runner_verdict` emits `Ok(0x0FFE)`.      | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Stage-1 Baton Emitter ([STD]) ]--------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On Predicate & Atomic Stage-1 Runner Gate ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release Stage-1 `0x0FFE`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_func_runner(card: &FuncRunnerFlightCard) -> bool {                                           // | || [C.4] FN_CAN    ||
    FUNC_RUNNER_SEALED == 1                                                                                          // | || [C.4] CAN_SLD   ||
        && !SUITE_ID.is_empty()                                                                                      // | || [C.4] CAN_ID    ||
        && card.static_asserts == 5                                                                                  // | || [C.4] CAN_SA    ||
        && card.unit_tests == 4                                                                                      // | || [C.4] CAN_UT    ||
        && card.sections == 4                                                                                        // | || [C.4] CAN_SEC   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (FuncRunnerStatus::Await as i8)                                                          // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_func_runner`] before releasing Stage-1 baton `0x0FFE`.
 *
 * # Errors
 * Returns `Err("E-AUDT-0031")` on halt or `Err("E-AUDT-0021")` on rollback.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_func_runner_verdict(                                                                             // | || [C.4] FN_CMT0   ||
    card: &FuncRunnerFlightCard,                                                                                     // | || [C.4] FN_CMT1   ||
) -> Result<u32, &'static str> {                                                                                     // | || [C.4] FN_CMT    ||
    if !can_commit_func_runner(card) {                                                                               // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (FuncRunnerStatus::Halt as i8) {                                  // | || [C.4] CMT_H     ||
            return Err("E-AUDT-0031");                                                                               // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        return Err("E-AUDT-0021");                                                                                   // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(FUNC_STAGE1_EXPECTED_BATON)                                                                                 // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to DAR triage.         | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.unit_test | archetype=rust_test_suite | role=unit_test_suite               | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=test_harness | flight_card=true | readiness_probe=true | module_id=true            | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms all Stage-1 functional surfaces pass before deeper unit tests begin.          : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Feeds 12B `FuncRunnerFlightCard` from Block 4 `A.5` (`1x`), projects             : || [C.5] INTERMED  ||
// ||   :   Double-Rail/Tryte5 & releases cumulative Stage-1 baton `0x0FFE` (`308` error links) cleanly.                : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Tier-1 Clean Water Filter convergence binary closing Rungs 1..9 + 7A    : || [C.5] ENGINE    ||
// ||   :   surface screening with ALGO-02 V2 3rd key witness ahead of Tier-2 unit isolation (`unit_tests`).            : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : All 8 folder hubs converge (`0x0FFE`, 308 links); Tier-2 gate open.        : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Functional runner pauses calmly at Tryte5 245 without mutating assertions. : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Folder convergence fault routes cleanly back to failing Stage-1 domain.    : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken caliper or self-audit halts runner closed at Tryte5 243.            : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Numbers 31:10 (open:WEB) [C19.58[-+-00]]                                                 : || [C.5] 3RD_KEY   ||
// ||   :   "All their cities in the places in which they lived, and all their encampments, they burnt with fire."      : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
