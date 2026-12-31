// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Tier-4 System Runner (`0x0FFE`)         | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, Tier-4 system runner chassis & seams.     | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust System-Runner Identity ] - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omnicheck/tests/system/main.rs                                                         | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.tests.system                                                 | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Verification Floor - Tier-4 System Live Binary Convergence Runner (`0x0FFE`)             | || [M.2] LAYER     ||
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
// || | @system        OmniCode Track 7 Verification Floor (`system_tests` Stage-4 Convergence Runner)                  | || [M.4] SYSTEM    ||
// || | @role          Mount 8 System Domains (`mod auditors;` Exact) & Converge All 8 Domains Into `0x0FFE`            | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Tier-4 System Runner)                             | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(Repo) over 8 system domains (`0x0002|..|0x0800 == 0x0FFE`, 86 coded links)                     | || [M.5] SCALE     ||
// || | @format        rust_vault_unit_test                                                                             | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x0002 (error) | IDEAL=0x0FFE (8 domains) | MAX=8 Domains                   | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests class:rust_metadata.unit_test schema_tier:standard                                  | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: system/{error,common,core,rules,scripture,fmt,cli,auditors} | uses: common                   | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Converges Stage-4 live binary receipts (`0x0FFE`, 86 links) closing Clean Water Filter.       | || [M.6] INVAR 2   ||
// || |                3. Preserves exact `mod auditors;` and `mod cli;` names for `infra/omni` `--skip auditors::`.    | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Psalms 147:2                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "The LORD doth build up Jerusalem: he gathereth together the outcasts of Israel."                           : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web 1 Peter 1:20                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "who was foreknown indeed before the foundation of the world, but was revealed at the end of times for      : || [Z:-1] WEB_TXT  ||
// ||   :    your sake,"                                                                                                : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C67.72[-++--]] (Psalms 147:2) | [C125.19[--+-0]] (1 Peter 1:20) dual-witness coordinates      : || [Z:-1] ANCHOR   ||
// ||   : @principle     Live compiled binaries converge all 4 Clean Water Filter stages cleanly into Stage-4 0x003E    : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:a89a343f09a26d3e2e49f6f6:cc836fd42bd6e192de5b62c656f7285fb901b141eb85e4ed      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Runs the real compiled `omnicheck` and `omnitool` programs across every verified     : || [M.8] HUMAN     ||
// ||   :     Track 7 foundation layer without mutating a single repository file.                                       : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Mounts `common`, `error`, `common_sys`, `core`, `rules`, `scripture`, `fmt`,   : || [M.8] INTERMED  ||
// ||   :     `cli`, and `auditors` (preserving `infra/omni` `--skip auditors::` filter), converging baton `0x0FFE`.    : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Tier-4 Clean Water Filter capstone runner closing Rungs `1..9` + 7A   : || [M.8] ENGINE    ||
// ||   :     (`0x0002|..|0x0740|0x0800 == 0x0FFE`, `86` links) across live OS subprocesses in Mode A & Mode B.         : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.unit_test | modules=10 | tags=24 | seal=V2 | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, system-runner ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.     : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Tier-4 System Runner Mounts       | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Imports | O.3 Pins | O.4 Status & PODs | O.5 Model | O.6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & System Runner Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.unit_test : Tier-4 system binary entrypoint converging 8 domain suites (`0x0FFE`).      | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Suite Rustdoc & Allow: Closed `/*! ... */` docs + `#![allow(dead_code)]`.                  | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Domain Mounts        : Mounts `common`, `error..scripture`, `fmt`, `cli`, exact `auditors`.| || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Runner Pins & Mask   : Rev 5, tier `4`, `0x0FFE` Stage-4 baton, 86 links & 8 domains.      | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Status & Proof PODs  : `SysRunnerStatus`, 12B FlightCard & 16B ProofSheet.                 | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Runner Multi-Line Rustdoc & Dead-Code Allowance | Z=0 THRESHOLD ]--------------------------------------+ || [O.1] SUITE_DOC ||
// || | DOC: WHAT - Documents the Tier-4 System Cargo test binary (`system_tests`) entrypoint.                          | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Unifies all 8 live binary domains (`mod auditors;` exact) and closes Clean Water Filter `0x0FFE`.   | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed `/*! ... */` multi-line docs + `#![allow(dead_code)]` cleanly inside `O.1.1`.                | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Documentation & Allow Latch ([MIN/REQ]) ]---------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: System Runner Header & Clean Water Filter Capstone ] - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Track 7 Tier-4 System live-binary test binary entrypoint (`0x0FFE` Stage-4 capstone).
 *
 * Mounts the shared `common` workbench and all eight upgraded Stage-4 domain suites (`error`,
 * `common_sys`, `core`, `rules`, `scripture`, `fmt`, `cli`, and 3-wing `auditors`), keeping
 * exact `mod auditors;` required by `infra/omni`'s `--skip auditors::` split.
 */                                                                                                                  // | || [O.1] DOC_END   ||
#![allow(dead_code, unused_imports)]                                                                                 // | || [O.1] ALLOW_DC  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Shared Workbench & Eight-Domain Module Mounts | Z=0 FIREWALL ]-----------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Mounts `common`, `error`, `common_sys`, `core`, `rules`, `scripture`, `fmt`, `cli`, & `auditors`.   | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `mod auditors;` exact for `infra/omni` while wiring all Rung `1..9` & Wing-7A live suites.    | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit module mounts and workbench re-imports strictly inside `O.2.1`.                            | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Workbench & Eight Tier-4 System Module Declarations ([MIN/REQ]) ]---------------------------------- | || [O.2.1] TARGET  ||
// || | - - [ Group O.2.1.a: `common` Workbench, Eight Upgraded Suites & Exact `auditors` ] - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
#[path = "../common/mod.rs"]                                                                                         // | || [O.2] P_CMN     ||
mod common;                                                                                                          // | || [O.2] M_CMN     ||
mod error;                                                                                                           // | || [O.2] M_ERR     ||
#[path = "common/mod.rs"]                                                                                            // | || [O.2] P_CS      ||
mod common_sys;                                                                                                      // | || [O.2] M_CS      ||
mod core;                                                                                                            // | || [O.2] M_CORE    ||
mod rules;                                                                                                           // | || [O.2] M_RULES   ||
mod scripture;                                                                                                       // | || [O.2] M_SCR     ||
mod fmt;                                                                                                             // | || [O.2] M_FMT     ||
mod cli;                                                                                                             // | || [O.2] M_CLI     ||
mod auditors;                                                                                                        // | || [O.2] M_AUD     ||
use common::{                                                                                                        // | || [O.2] USE_W0    ||
    CleanWaterFilterReceipt, FILTER_TIER_SYSTEM, assert_proof_released, make_filter_receipt,                         // | || [O.2] USE_W1    ||
    resolve_bin,                                                                                                     // | || [O.2] USE_W2    ||
};                                                                                                                 // ==| || [O.2] USE_WE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Tier-4 Runner Pins & Domain Roster | Z=0 PINS ]----------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, tier `4`, Stage-4 baton `0x0FFE`, `86` links & the 8-domain system roster.             | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors Clean Water Filter Stage-4 capstone counts and runner invariants at compile time.           | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Pinned statically in Block 4 `A.1` using `std::mem::size_of` (`mod core` is local).                 | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Tier, Baton & Domain Roster Constants ([MIN/REQ]) ]-------------------------------------- | || [O.3.1] VECTORS ||
// || | - - [ Group O.3.1.a: Tier-4 System Runner Constants & 8-Domain Roster ] - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/** Tier-4 system runner ABI revision pin (`Rev 5`). */                                                              // | || [O.3] DOC_REV   ||
pub const SYS_RUNNER_REV: u32 = 5;                                                                                 // ==| || [PIN] REV=5     ||
/** Clean Water Filter altitude tier for `system_tests` (`4`). */                                                    // | || [O.3] DOC_TR    ||
pub const SYSTEM_TIER: u8 = 4;                                                                                     // ==| || [PIN] TIER=4    ||
/**
 * Cumulative Stage-4 system baton (`0x0002|..|0x0740|0x0800 == 0x0FFE`).
 *
 * # Value & Invariants
 * Unites Rungs `1..5` (`0x003E`), Wing 7A `fmt` (`0x0080`), 3-wing `auditors` (`0x0740`),
 * and Rung 9 `cli` (`0x0800`).
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const SYS_STAGE4_EXPECTED_BATON: u32 = 0x0FFE;                                                                 // ==| || [PIN] BTN=0FFE  ||
/**
 * Stage-4 coded links across Rung `1..5`, `fmt` (`8`), `auditors` (`32`), & `cli` (`12`) = `86`.
 *
 * # Value & Invariants
 * Verified against `sys_runner_filter_receipt().error_code_links` in Block 4 `A.4` Sec 3.
 */                                                                                                                  // | || [O.3] DOC_LNK   ||
pub const SYS_STAGE4_EXPECTED_LINKS: u16 = 86;                                                                     // ==| || [PIN] LINKS=86  ||
/** Canonical 8-domain Tier-4 system test roster mounted by `tests/system/main.rs`. */                               // | || [O.3] DOC_DM    ||
pub const DOMAINS: [&str; 8] = [                                                                                     // | || [O.3] DM_0      ||
    "error", "common", "core", "rules", "scripture", "fmt", "cli", "auditors",                                       // | || [O.3] DM_1      ||
];                                                                                                                 // ==| || [PIN] DOMS=8    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Quad-State Status, 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]-----------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `SysRunnerStatus`, 12B `SysRunnerFlightCard` & 16B `SysRunnerProofSheet` PODs.              | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Provides uniform stack-only C-ABI telemetry for Tier-4 Clean Water Filter capstone readiness.       | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(i8)]` enum + `#[repr(C)]` zero-padding PODs pinned statically in Block 4 `A.1`.             | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: System Runner Status Enum & Proof PODs ([STD]) ]--------------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: SysRunnerStatus, 12B Flight Card & 16B Proof Sheet ] - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/** Quad-state T4 outcome for the Tier-4 `system_tests` convergence runner (`+1/0/-1/-2`). */                        // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum SysRunnerStatus {                                                                                           // | || [O.4] ST_DEF    ||
    /** All 8 upgraded Stage-4 suites converge into `0x0FFE` (`86` links) (`+1:PROCEED`). */                         // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Runner resting calmly at standby (`0:AWAIT`). */                                                             // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** Stage-4 convergence receipt drifted (`-1:ROLLBACK`). */                                                      // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Caliper or cascading self-audit tripwire fired (`NULL:HALT`). */                                             // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/** Fixed 12-byte `#[repr(C)]` zero-padding Tier-4 System Runner Flight Card POD. */                                 // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct SysRunnerFlightCard {                                                                                     // | || [O.4] FC_DEF    ||
    /** Count of static assertions pinned in Block 4 (`5`). */                                                       // | || [O.4] FC_F1     ||
    pub static_asserts: u32,                                                                                         // | || [POD] ASSERTS   ||
    /** Count of live `#[test]` functions hosted in Block 4 (`4`). */                                                // | || [O.4] FC_F2     ||
    pub unit_tests: u32,                                                                                             // | || [POD] TESTS     ||
    /** Macro CPI- rail ground clarity (`+1` clear, `-2` trip). */                                                   // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /** Micro -SI rail verdict (`+1/0/-1/-2` matching [`SysRunnerStatus`]). */                                       // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /** Ontological sections exercised (`4`). */                                                                     // | || [O.4] FC_F5     ||
    pub sections: u8,                                                                                                // | || [POD] SECS      ||
    /** Explicit zero alignment tail locking exact 12-byte ABI size (`0`). */                                        // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/** Fixed 16-byte `#[repr(C)]` zero-padding Tier-4 System Runner Proof Sheet POD. */                                 // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct SysRunnerProofSheet {                                                                                     // | || [O.4] PS_DEF    ||
    /** Earned Stage-4 baton `(0x0FFE << 16) | (sound << 8) | mask`, or `0` on failure. */                           // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Bitmask of satisfied Block 4 criteria (`0x000F` when all 4 pass). */                                         // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MASK   ||
    /** DAR escalation subcode (`0` none, `1` rollback, `2` halt). */                                                // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 Always Pass verdict (`+1`, `0`, `-1`, or `-2`). */                                                 // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 Never Fail verdict (`+1`, `0`, `-1`, or `-2`). */                                                  // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 live assertions verdict (`+1`, `0`, `-1`, or `-2`). */                                             // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /** Section 4 emergent readiness verdict (`+1`, `0`, `-1`, or `-2`). */                                          // | || [O.4] PS_F7     ||
    pub sec4_emerge: i8,                                                                                             // | || [POD] PS_S4     ||
    /** Formal validity (`+1` VALID, `-1` INVALID, `-2` CONFUSED). */                                                // | || [O.4] PS_F8     ||
    pub validity: i8,                                                                                                // | || [POD] PS_VAL    ||
    /** Live soundness (`+1` SOUND, `0` AWAIT, `-1` UNSOUND). */                                                     // | || [O.4] PS_F9     ||
    pub soundness: i8,                                                                                               // | || [POD] PS_SND    ||
    /** Monotone meet (`min`) across `sec1_verify..sec4_emerge`. */                                                  // | || [O.4] PS_F10    ||
    pub t4_verdict: i8,                                                                                              // | || [POD] PS_T4     ||
    /** Explicit zero alignment tail locking exact 16-byte ABI size (`0`). */                                        // | || [O.4] PS_F11    ||
    pub reserved: u8,                                                                                                // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Runs every live CLI binary test from one clean entrypoint covering all 8 domains.      : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Mounts `common`, `error..scripture`, `fmt`, `cli` & exact `auditors` locking     : || [O.5] INTERMED  ||
// ||   :   `SYS_STAGE4_EXPECTED_BATON = 0x0FFE` (`86` links) and 12B/16B PODs ahead of Block 3 convergence oracles.    : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Tier-4 Clean Water Filter capstone runner unifying Rungs `1..9` + 7A    : || [O.5] ENGINE    ||
// ||   :   process suites without disturbing `infra/omni`'s `--skip auditors::` scheduling partition.                  : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.unit_test | zero_deps=true | zero_unsafe=true | repr_c=true                : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Stage-4 System Runner Convergence         | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Domain Roster | [B.2] Baton Rollup | [B.3] Filter Receipt | [B.4] WHY/Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] rust_body.unit_test : Stage-4 system runner convergence helpers across all 8 domains (`0x0FFE`).      | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Domain Roster    : `sys_runner_domain_count` & `sys_runner_has_domain` (`8` domains).        | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Baton Rollup     : `sys_runner_stage4_baton` converging 8 Stage-4 receipts (`0x0FFE`).       | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Filter Receipt   : `sys_runner_filter_receipt` (`0x0FFE`, 86 links) & `eval_sys_runner`.     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY : Strict zero-`#[test]` Body boundary + `@body_contract`.                   | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] System Domain Roster Query Helpers | Z=0 ROSTER ]---------------------------------------------+ || [B.1] ROSTER    ||
// || | DOC: WHAT - Exposes `sys_runner_domain_count()` (`8`) and `sys_runner_has_domain(name)`.                        | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Tier-4 runner coverage auditable across all 8 live binary domains (`mod auditors;` exact).    | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Const-length and slice-contains queries over Block 2 `DOMAINS`.                                     | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Domain Count & Membership Helpers ([MIN/REQ]) ]---------------------------------------------------- | || [B.1.1] ROST_FN ||
// || | - - [ Group B.1.1.a: Eight-Domain Tier-4 System Roster Queries ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/** Returns the count of Tier-4 system domains mounted by `tests/system/main.rs` (`8`). */                           // | || [B.1] DOC_DC    ||
#[must_use]                                                                                                          // | || [B.1] MU_DC     ||
pub const fn sys_runner_domain_count() -> usize {                                                                    // | || [B.1] FN_DC     ||
    DOMAINS.len()                                                                                                    // | || [B.1] DC_RET    ||
}                                                                                                                    // | || [B.1] FN_DCE    ||
/** Returns `true` if `name` is present in the Tier-4 [`DOMAINS`] roster. */                                         // | || [B.1] DOC_HD    ||
#[must_use]                                                                                                          // | || [B.1] MU_HD     ||
pub fn sys_runner_has_domain(name: &str) -> bool {                                                                   // | || [B.1] FN_HD     ||
    DOMAINS.contains(&name)                                                                                          // | || [B.1] HD_RET    ||
}                                                                                                                    // | || [B.1] FN_HDE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Stage-4 Cumulative Folder Baton Rollup (`0x0FFE`) | Z=0 ROLLUP ]----------------------------+ || [B.2] ROLLUP    ||
// || | DOC: WHAT - Rolls `error`, `common_sys`, `core`, `rules`, `scripture`, `fmt`, `cli` & `auditors` (`0x0FFE`).    | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures all 8 Rung-1..9 + Wing-7A live binary domains earn their Stage-4 baton cleanly.             | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Evaluates each Stage-4 receipt once and ORs `earned_baton` only when `tier_rank == 4` & `t4 == 1`.  | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Eight-Suite Stage-4 Baton Aggregator ([MIN/REQ]) ]------------------------------------------------- | || [B.2.1] FAULT_FN||
// || | - - [ Group B.2.1.a: Clean Water Filter Stage-4 Baton Convergence ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * Converges all 8 Stage-4 system suite batons (`0x0FFE`).
 *
 * # Returns
 * Bitwise OR of all 8 converged fast in-memory Stage-4 receipts (`0` subprocess spawns).
 */                                                                                                                  // | || [B.2] DOC_BT    ||
#[must_use]                                                                                                          // | || [B.2] MU_BT     ||
pub fn sys_runner_stage4_baton() -> u32 {                                                                            // | || [B.2] FN_BT     ||
    let r_err = error::sys_error_filter_receipt();                                                                   // | || [B.2] BT_ER     ||
    let r_com = common_sys::sys_common_filter_receipt();                                                             // | || [B.2] BT_CM     ||
    let r_cor = core::sys_core_filter_receipt();                                                                     // | || [B.2] BT_CR     ||
    let r_rul = rules::sys_rules_filter_receipt();                                                                   // | || [B.2] BT_RL     ||
    let r_scr = scripture::sys_scripture_filter_receipt();                                                           // | || [B.2] BT_SC     ||
    let r_fmt = fmt::sys_fmt_filter_receipt();                                                                       // | || [B.2] BT_FM     ||
    let r_cli = cli::sys_cli_filter_receipt();                                                                       // | || [B.2] BT_CL     ||
    let r_aud = auditors::sys_auditors_filter_receipt();                                                             // | || [B.2] BT_AU     ||
    let mut baton: u32 = 0;                                                                                          // | || [B.2] BT_0      ||
    for r in [r_err, r_com, r_cor, r_rul, r_scr, r_fmt, r_cli, r_aud] {                                              // | || [B.2] BT_LP     ||
        if r.tier_rank == FILTER_TIER_SYSTEM && r.t4_verdict == 1 && r.reserved == 0 {                               // | || [B.2] BT_IF     ||
            baton |= r.earned_baton;                                                                                 // | || [B.2] BT_OR     ||
        }                                                                                                            // | || [B.2] BT_IFE    ||
    }                                                                                                                // | || [B.2] BT_LPE    ||
    baton                                                                                                          // ==| || [B.2] BT_RET    ||
}                                                                                                                    // | || [B.2] FN_BTE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Stage-4 Runner Filter Receipt & Status Evaluator | Z=0 ORACLE ]-------------------------------+ || [B.3] ORACLE    ||
// || | DOC: WHAT - Synthesizes 16B `sys_runner_filter_receipt()` (`0x0FFE`, 86 links) & evaluates status.              | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Certifies that all 8 upgraded Stage-4 domains + compiled binaries close Clean Water Filter cleanly. | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Sums 86 coded links across 8 domains and verifies `omnicheck` + `omnitool` binaries exist on disk.  | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Stage-4 Runner Receipt Synthesizer & Status Selector ([MIN/REQ]) ]--------------------------------- | || [B.3.1] ORACLE_F||
// || | - - [ Group B.3.1.a: Clean Water Filter Stage-4 Receipt (`0x0FFE`) & Evaluator ] - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Converges all 8 upgraded Stage-4 system suites into one [`CleanWaterFilterReceipt`].
 *
 * # Returns
 * Stage-4 receipt (`tier_rank = 4`, `earned_baton = 0x0FFE`, `error_code_links = 86`).
 */                                                                                                                  // | || [B.3] DOC_FR    ||
#[must_use]                                                                                                          // | || [B.3] MU_FR     ||
pub fn sys_runner_filter_receipt() -> CleanWaterFilterReceipt {                                                      // | || [B.3] FN_FR     ||
    let r_err = error::sys_error_filter_receipt();                                                                   // | || [B.3] FR_ER     ||
    let r_com = common_sys::sys_common_filter_receipt();                                                             // | || [B.3] FR_CM     ||
    let r_cor = core::sys_core_filter_receipt();                                                                     // | || [B.3] FR_CR     ||
    let r_rul = rules::sys_rules_filter_receipt();                                                                   // | || [B.3] FR_RL     ||
    let r_scr = scripture::sys_scripture_filter_receipt();                                                           // | || [B.3] FR_SC     ||
    let r_fmt = fmt::sys_fmt_filter_receipt();                                                                       // | || [B.3] FR_FM     ||
    let r_cli = cli::sys_cli_filter_receipt();                                                                       // | || [B.3] FR_CL     ||
    let r_aud = auditors::sys_auditors_filter_receipt();                                                             // | || [B.3] FR_AU     ||
    let all = [r_err, r_com, r_cor, r_rul, r_scr, r_fmt, r_cli, r_aud];                                              // | || [B.3] FR_ALL    ||
    let mut baton: u32 = 0;                                                                                          // | || [B.3] FR_B0     ||
    let mut links: u16 = 0;                                                                                          // | || [B.3] FR_L0     ||
    let mut guards_ok = true;                                                                                        // | || [B.3] FR_G0     ||
    for r in all {                                                                                                   // | || [B.3] FR_LP     ||
        if r.tier_rank == FILTER_TIER_SYSTEM && r.t4_verdict == 1 && r.reserved == 0 {                               // | || [B.3] FR_IF     ||
            baton |= r.earned_baton;                                                                                 // | || [B.3] FR_OR     ||
        }                                                                                                            // | || [B.3] FR_IFE    ||
        links += r.error_code_links;                                                                                 // | || [B.3] FR_ADD    ||
        if r.sec2_fail_guard <= 0 { guards_ok = false; }                                                             // | || [B.3] FR_GD     ||
    }                                                                                                                // | || [B.3] FR_LPE    ||
    let bins_ok = resolve_bin("omnicheck").is_file() && resolve_bin("omnitool").is_file();                           // | || [B.3] FR_BN     ||
    let s1 = if SYSTEM_TIER == 4 && sys_runner_domain_count() == 8 && bins_ok { 1 } else { -1 };                     // | || [B.3] FR_S1     ||
    let s2 = if guards_ok { 1 } else { -1 };                                                                         // | || [B.3] FR_S2     ||
    let s3 = if links == SYS_STAGE4_EXPECTED_LINKS && baton == SYS_STAGE4_EXPECTED_BATON {                           // | || [B.3] FR_S3A    ||
        1                                                                                                            // | || [B.3] FR_S3B    ||
    } else {                                                                                                         // | || [B.3] FR_S3C    ||
        -1                                                                                                           // | || [B.3] FR_S3D    ||
    };                                                                                                               // | || [B.3] FR_S3     ||
    let s4 = if common::is_common_ready() && baton == SYS_STAGE4_EXPECTED_BATON { 1 } else { -1 };                   // | || [B.3] FR_S4     ||
    make_filter_receipt(                                                                                             // | || [B.3] FR_M0     ||
        FILTER_TIER_SYSTEM,                                                                                          // | || [B.3] FR_M1     ||
        baton as u16,                                                                                                // | || [B.3] FR_M2     ||
        links,                                                                                                       // | || [B.3] FR_M3     ||
        SYS_STAGE4_EXPECTED_BATON,                                                                                   // | || [B.3] FR_M4     ||
        s1,                                                                                                          // | || [B.3] FR_M5     ||
        s2,                                                                                                          // | || [B.3] FR_M6     ||
        s3,                                                                                                          // | || [B.3] FR_M7     ||
        s4,                                                                                                          // | || [B.3] FR_M8     ||
    )                                                                                                                // | || [B.3] FR_ME     ||
}                                                                                                                    // | || [B.3] FN_FRE    ||
/** Classifies a Stage-4 runner [`CleanWaterFilterReceipt`] into [`SysRunnerStatus`]. */                             // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_sys_runner_status(rcpt: &CleanWaterFilterReceipt) -> SysRunnerStatus {                             // | || [B.3] FN_EV     ||
    if rcpt.tier_rank != FILTER_TIER_SYSTEM || rcpt.reserved != 0 {                                                  // | || [B.3] EV_H      ||
        SysRunnerStatus::Halt                                                                                        // | || [B.3] EV_HR     ||
    } else if rcpt.t4_verdict == 1 && rcpt.earned_baton == SYS_STAGE4_EXPECTED_BATON {                               // | || [B.3] EV_P      ||
        SysRunnerStatus::Proceed                                                                                   // ==| || [B.3] EV_PR     ||
    } else if rcpt.t4_verdict == 0 {                                                                                 // | || [B.3] EV_A      ||
        SysRunnerStatus::Await                                                                                       // | || [B.3] EV_AR     ||
    } else {                                                                                                         // | || [B.3] EV_R      ||
        SysRunnerStatus::Rollback                                                                                    // | || [B.3] EV_RR     ||
    }                                                                                                                // | || [B.3] EV_E      ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Gathers all Stage-4 live-binary results into one clear Stage-4 capstone check.         : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Rolls all 8 domains (`error..auditors` + `cli`) into `0x0FFE` (`86` links)       : || [B.4] INTERMED  ||
// ||   :   strictly inside Block 3 so Block 4 owns every `#[test]` cleanly (`no_leak=true`).                           : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Tier-4 Clean Water Filter capstone binary oracle uniting Rungs 1..9     : || [B.4] ENGINE    ||
// ||   :   + Wing-7A live subprocess suites while preserving `mod auditors;` exact for `infra/omni` scheduling.        : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.unit_test | archetype=verification_probe | subsystems=3 | zero_deps=true       : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri                                                : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTRACT++||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | System Runner QA Bench  | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & System Runner 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]---------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.unit_test : Stage-4 runner bench, Signal Triad, 4 `#[test]`s & 16B Proof Sheet.            | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 5 compile-time calipers pinning Rev 5, `0x0FFE`, child seals & PODs.         | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `system_runner_self_audit` cascading `common` + all 8 Stage-4 system suites. | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `sys_runner_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP`.            | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Sys Tests   : 4 live `#[test]` functions certifying binaries & `0x0FFE` Stage-4 capstone.  | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `sys_runner_proof_sheet` (16B POD, 1x eval, baton `0x0FFE`).      | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`archetype=rust_unit_suite`).          | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED (`0x0FFE`) | 0:AWAIT | -1:ROLLBACK (domain failure) | NULL:HALT (caliper/audit).       | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (5 Compile-Time Calipers) | Z=0 CALIBERS ]----------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 5 compile-time assertions for Rev 5, tier `4`, `0x0FFE`, 8 suite seals & 12B/16B PODs.        | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Fails compilation immediately if any converged Stage-4 system suite or POD size ever drifts.        | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluated by `rustc` at zero runtime cost using `std::mem::size_of` (`mod core` is local).          | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Seal, Baton & POD Layout Calipers ([MIN/REQ]) ]--------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Five Compile-Time Tier-4 System Runner Invariants ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(                                                                                               // | || [A.1] REV_0     ||
    SYS_RUNNER_REV == 5                                                                                              // | || [A.1] REV_1     ||
        && SYSTEM_TIER == 4                                                                                          // | || [A.1] REV_2     ||
        && SYS_STAGE4_EXPECTED_BATON == 0x0FFE                                                                       // | || [A.1] REV_3     ||
        && DOMAINS.len() == 8                                                                                        // | || [A.1] REV_4     ||
);                                                                                                                 // ==| || [A.1] REV_PIN   ||
const _: () = assert!(                                                                                               // | || [A.1] SLD_0     ||
    common::TEST_COMMON_SEALED == 1                                                                                  // | || [A.1] SLD_1     ||
        && error::SYS_ERROR_SEALED == 1                                                                              // | || [A.1] SLD_2     ||
        && common_sys::SYS_COMMON_SEALED == 1                                                                        // | || [A.1] SLD_3     ||
        && core::SYS_CORE_SEALED == 1                                                                                // | || [A.1] SLD_4     ||
        && rules::SYS_RULES_SEALED == 1                                                                              // | || [A.1] SLD_5     ||
        && scripture::SYS_SCRIPTURE_SEALED == 1                                                                      // | || [A.1] SLD_6     ||
        && fmt::SYS_FMT_SEALED == 1                                                                                  // | || [A.1] SLD_7     ||
        && auditors::SYS_AUDITORS_SEALED == 1                                                                        // | || [A.1] SLD_8     ||
        && cli::SYS_CLI_SEALED == 1                                                                                  // | || [A.1] SLD_9     ||
);                                                                                                                 // ==| || [A.1] SEAL_PIN  ||
const _: () = assert!(std::mem::size_of::<SysRunnerFlightCard>() == 12);                                           // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(std::mem::size_of::<SysRunnerProofSheet>() == 16);                                           // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (SysRunnerStatus::Proceed as i8) == 1                                                                            // | || [A.1] T4_POS0   ||
        && (SysRunnerStatus::Await as i8) == 0                                                                       // | || [A.1] T4_POS1   ||
        && (SysRunnerStatus::Rollback as i8) == -1                                                                   // | || [A.1] T4_NEG0   ||
        && (SysRunnerStatus::Halt as i8) == -2                                                                       // | || [A.1] T4_NEG1   ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Cascading Runner Self-Audit) | Z=0 RUNTIME PROBE ]------------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `system_runner_self_audit` cascading `common` + all 8 Stage-4 system suite self-audits.        | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guards against silent Stage-4 domain drift before claiming Clean Water Filter closure (`0x0FFE`).   | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive cascade consumed 1x by `sys_runner_proof_sheet` and Block 4 `#[test]` cases.        | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: System Runner Self-Audit Probe ([MIN/REQ]) ]------------------------------------------------------- | || [A.2.1] PROBE   ||
// || | - - [ Group A.2.1.a: Workbench & Eight-Domain Self-Audit Cascade ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Cascades non-destructive self-audits across `common` and all 8 upgraded Stage-4 system suites.
 *
 * # Returns
 * `Ok(())` when `common` and all 8 Stage-4 system suites pass self-audit.
 *
 * # Errors
 * Returns a static diagnostic string if the workbench or any converged system suite fails.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn system_runner_self_audit() -> Result<(), &'static str> {                                                      // | || [A.2] SELF      ||
    if SYSTEM_TIER != 4 || SYSTEM_SUITE_ID.is_empty() || DOMAINS.len() != 8 {                                        // | || [A.2] SA_PIN    ||
        return Err("[E-AUDT-0031] system runner invariants drifted");                                                // | || [A.2] SA_E0     ||
    }                                                                                                                // | || [A.2] SA_PINE   ||
    common::common_self_audit()?;                                                                                    // | || [A.2] SA_CMN    ||
    error::sys_error_self_audit()?;                                                                                  // | || [A.2] SA_ERR    ||
    common_sys::sys_common_self_audit()?;                                                                            // | || [A.2] SA_CF     ||
    core::sys_core_self_audit()?;                                                                                    // | || [A.2] SA_CR     ||
    rules::sys_rules_self_audit()?;                                                                                  // | || [A.2] SA_RL     ||
    scripture::sys_scripture_self_audit()?;                                                                          // | || [A.2] SA_SC     ||
    fmt::sys_fmt_self_audit()?;                                                                                      // | || [A.2] SA_FMT    ||
    auditors::sys_auditors_self_audit()?;                                                                            // | || [A.2] SA_AUD    ||
    cli::sys_cli_self_audit()?;                                                                                      // | || [A.2] SA_CLI    ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `sys_runner_triad_gate` (`Catch`/`Throw`/`Tripwire`) + 4-Signal Quad & `DAR_MAP`.              | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) when any converged system suite trips before reporting Stage-4 readiness.     | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `system_runner_self_audit()` then evaluates `sys_runner_filter_receipt()` cleanly.            | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Runner Signal Triad Gate & DAR Coordinates ([STD]) ]----------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the Stage-4 system runner Signal Triad gate returning [`SysRunnerStatus`].
 *
 * # Returns
 * [`SysRunnerStatus::Halt`] on self-audit error, else the evaluated Stage-4 runner status.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] TG_MU     ||
pub fn sys_runner_triad_gate() -> SysRunnerStatus {                                                                  // | || [A.3] TRIAD_FN  ||
    if system_runner_self_audit().is_err() {                                                                         // | || [A.3] GATE_WIRE ||
        return SysRunnerStatus::Halt;                                                                                // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    let rcpt = sys_runner_filter_receipt();                                                                          // | || [A.3] RC        ||
    eval_sys_runner_status(&rcpt)                                                                                  // ==| || [A.3] EVAL_RET  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State System Runner Signal Semantics                      | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_0x0FFE@R20 | A.2=eight_sys@R10 | A.3=triad_gate@R15 | A.4=four_sec_tests@R5                  | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Live Four-Section System Runner Tests | Z=0 SYS_TESTS ]---------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Executes 4 canonical Stage-4 `#[test]` cases certifying binaries, 8 domains & `0x0FFE` capstone.    | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Proves the Clean Water Filter Stage-4 binary closes Rungs `1..9` + Wing-7A cleanly over binaries.   | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Executed via `cargo test --test system_tests` with `mod auditors;` preserved for `infra/omni`.      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Stage-4 System Runner Test Cases ([STD]) ]-------------------------------------------- | || [A.4.1] UNIT_FNS||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[test]                                                                                                              // | || [A.4] T1_ATTR   ||
fn test_sys_runner_sec1_always_pass_tier_and_bins_present() {                                                        // | || [A.4] SEC1_PASS ||
    assert_eq!(SYSTEM_TIER, 4);                                                                                      // | || [A.4] T1_TR     ||
    assert_eq!(sys_runner_domain_count(), 8);                                                                        // | || [A.4] T1_CT     ||
    for dom in DOMAINS {                                                                                             // | || [A.4] T1_L0     ||
        assert!(sys_runner_has_domain(dom), "missing domain: {dom}");                                                // | || [A.4] T1_L1     ||
    }                                                                                                                // | || [A.4] T1_LE     ||
    assert!(resolve_bin("omnicheck").is_file());                                                                     // | || [A.4] T1_B1     ||
    assert!(resolve_bin("omnitool").is_file());                                                                      // | || [A.4] T1_B2     ||
    assert_eq!(sys_runner_stage4_baton(), SYS_STAGE4_EXPECTED_BATON);                                                // | || [A.4] T1_BT     ||
}                                                                                                                    // | || [A.4] T1_END    ||
#[test]                                                                                                              // | || [A.4] T2_ATTR   ||
fn test_sys_runner_sec2_never_fail_tier_bounds() {                                                                   // | || [A.4] SEC2_FAIL ||
    assert_ne!(SYSTEM_TIER, 1);                                                                                      // | || [A.4] T2_T1     ||
    assert_ne!(SYSTEM_TIER, 3);                                                                                      // | || [A.4] T2_T3     ||
    assert!(!sys_runner_has_domain("nonexistent"));                                                                  // | || [A.4] T2_DM     ||
    let bad = make_filter_receipt(FILTER_TIER_SYSTEM, 0, 0, 0, 1, -1, 1, 1);                                         // | || [A.4] T2_BD     ||
    assert_eq!(eval_sys_runner_status(&bad), SysRunnerStatus::Rollback);                                             // | || [A.4] T2_RB     ||
}                                                                                                                    // | || [A.4] T2_END    ||
#[test]                                                                                                              // | || [A.4] T3_ATTR   ||
fn test_sys_runner_sec3_invariants_id() {                                                                            // | || [A.4] SEC3_INV  ||
    let rcpt = sys_runner_filter_receipt();                                                                          // | || [A.4] T3_RC     ||
    assert_eq!(rcpt.tier_rank, FILTER_TIER_SYSTEM);                                                                  // | || [A.4] T3_TR     ||
    assert_eq!(rcpt.earned_baton, SYS_STAGE4_EXPECTED_BATON);                                                        // | || [A.4] T3_BT     ||
    assert_eq!(rcpt.error_code_links, SYS_STAGE4_EXPECTED_LINKS);                                                    // | || [A.4] T3_LK     ||
    assert_eq!(SYSTEM_SUITE_ID, "omnicode.track7.validator.omnicheck.tests.system");                                 // | || [A.4] T3_ID     ||
}                                                                                                                    // | || [A.4] T3_END    ||
#[test]                                                                                                              // | || [A.4] T4_ATTR   ||
fn test_sys_runner_sec4_emergence_readiness() {                                                                      // | || [A.4] SEC4_EMER ||
    let ps = sys_runner_proof_sheet();                                                                               // | || [A.4] T4_PS     ||
    let card = sys_runner_flight_card();                                                                             // | || [A.4] T4_FC     ||
    assert!(system_runner_self_audit().is_ok());                                                                     // | || [A.4] T4_SA     ||
    assert!(common::is_common_ready());                                                                              // | || [A.4] T4_CM     ||
    assert_proof_released(ps.earned_baton, ps.validity, ps.t4_verdict, "sys_runner_proof");                          // | || [A.4] T4_PR     ||
    assert_eq!(ps.criteria_mask, 0x000F);                                                                            // | || [A.4] T4_MSK    ||
    assert_eq!(sys_runner_triad_gate(), SysRunnerStatus::Proceed);                                                   // | || [A.4] T4_TG     ||
    assert_eq!(project_sys_runner_double_rail(&card), "CLEAR:PROCEED");                                              // | || [A.4] T4_DR     ||
    assert_eq!(commit_sys_runner_verdict(&card), Ok(SYS_STAGE4_EXPECTED_BATON));                                     // | || [A.4] T4_CB     ||
    assert!(is_system_runner_ready() && system_runner_status() == "READY");                                          // | || [A.4] T4_RDY    ||
}                                                                                                                    // | || [A.4] T4_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Stage-4 Runner Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `SysRunnerProofSheet` evaluating Sec 1..Sec 4 once (`1x`) + `0x0FFE` relay.         | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Hands Block 5 one verified Stage-4 POD without repeating all 8 system receipts per query.           | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `C.1` (`sys_runner_flight_card`) & `C.4` (`commit_sys_runner_verdict`).      | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound System Runner Proof Sheet Synthesizer ([STD]) ]-------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `sys_runner_proof_sheet` & Baton Interlock ] - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates Stage-4 system runner criteria once (`1x`) into [`SysRunnerProofSheet`].
 *
 * # Returns
 * Fixed 16-byte `#[repr(C)]` [`SysRunnerProofSheet`] carrying `0x0FFE` in its upper 16 bits.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn sys_runner_proof_sheet() -> SysRunnerProofSheet {                                                             // | || [A.5] FN_PS     ||
    let sec1: i8 = if SYS_RUNNER_REV == 5                                                                            // | || [A.5] PS_S1A    ||
        && common::TEST_COMMON_SEALED == 1                                                                           // | || [A.5] PS_S1B    ||
        && error::SYS_ERROR_SEALED == 1                                                                              // | || [A.5] PS_S1C    ||
        && common_sys::SYS_COMMON_SEALED == 1                                                                        // | || [A.5] PS_S1D    ||
        && core::SYS_CORE_SEALED == 1                                                                                // | || [A.5] PS_S1E    ||
        && rules::SYS_RULES_SEALED == 1                                                                              // | || [A.5] PS_S1F    ||
        && scripture::SYS_SCRIPTURE_SEALED == 1                                                                      // | || [A.5] PS_S1F2   ||
        && fmt::SYS_FMT_SEALED == 1                                                                                  // | || [A.5] PS_S1F3   ||
        && auditors::SYS_AUDITORS_SEALED == 1                                                                        // | || [A.5] PS_S1F4   ||
        && cli::SYS_CLI_SEALED == 1                                                                                  // | || [A.5] PS_S1F5   ||
    {                                                                                                                // | || [A.5] PS_S1G    ||
        1                                                                                                            // | || [A.5] PS_S1H    ||
    } else {                                                                                                         // | || [A.5] PS_S1I    ||
        -2                                                                                                           // | || [A.5] PS_S1J    ||
    };                                                                                                               // | || [A.5] PS_S1     ||
    let sec2: i8 = if system_runner_self_audit().is_ok() { 1 } else { -2 };                                          // | || [A.5] PS_S2     ||
    let rcpt = sys_runner_filter_receipt();                                                                          // | || [A.5] PS_RC     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 {                                                                         // | || [A.5] PS_S3A    ||
        eval_sys_runner_status(&rcpt) as i8                                                                          // | || [A.5] PS_S3B    ||
    } else {                                                                                                         // | || [A.5] PS_S3C    ||
        SysRunnerStatus::Halt as i8                                                                                  // | || [A.5] PS_S3D    ||
    };                                                                                                               // | || [A.5] PS_S3E    ||
    let sec4: i8 = if sec1 > 0 && sec2 > 0 && sec3 >= 0 && SYS_RUNNER_SEALED == 1 {                                  // | || [A.5] PS_S4A    ||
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
        (SYS_STAGE4_EXPECTED_BATON << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                            // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    SysRunnerProofSheet {                                                                                            // | || [A.5] PS_LIT    ||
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
// ||   : For Everyday Builders: Confirms every Stage-4 live binary domain passes across the real workspace.            : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pins 5 static calipers, `system_runner_self_audit`, Signal Triad, 4 `#[test]`s   : || [A.6] INTERMED  ||
// ||   :   & executable `sys_runner_proof_sheet` inside Block 4 certifying `0x0FFE` Stage-4 capstone convergence.      : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Tier-4 Clean Water Filter capstone runner (`0x0FFE`, 86 links) uniting  : || [A.6] ENGINE    ||
// ||   :   Rungs `1..9` + Wing-7A OS process suites while preserving exact `mod auditors;` for `infra/omni` filter.    : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Runner Readiness: `sys_runner_flight_card`, `is_system_runner_ready` & status.      | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors  : Live Double-Rail & Tryte5 projectors + 4 safe-stop exits.         | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Runner Seal     : `SYSTEM_SUITE_ID`, `SYS_RUNNER_SEALED` & Block 4 A.5 proof ref.   | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate     : `can_commit_sys_runner`, `commit_sys_runner_verdict` & contract.  | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd  : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Runner Flight Card & Readiness Port (`main()` [OMITTED]) | Z=0 EXEC ]--------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Populates 12B `SysRunnerFlightCard` & publishes `is_system_runner_ready` & `system_runner_status`.  | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Stage-4 binary readiness telemetry O(1) while Cargo drives Block 4 `#[test]` execution.       | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Block 4 `sys_runner_proof_sheet()` once (`1x`) without respawning domain subprocesses.    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Runner Flight Card & Readiness Handshake ([MIN/REQ]) ]--------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Rollup & Status Port ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/** Populates a 12-byte stack [`SysRunnerFlightCard`] from [`sys_runner_proof_sheet`] (`1x`). */                     // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn sys_runner_flight_card() -> SysRunnerFlightCard {                                                             // | || [C.1] FN_FC     ||
    let ps = sys_runner_proof_sheet();                                                                               // | || [C.1] FC_PS     ||
    SysRunnerFlightCard {                                                                                            // | || [C.1] FC_LIT    ||
        static_asserts: 5,                                                                                           // | || [C.1] FC_SA     ||
        unit_tests: 4,                                                                                               // | || [C.1] FC_UT     ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        sections: 4,                                                                                                 // | || [C.1] FC_SEC    ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/** Returns `true` when the Tier-4 system runner earns its `0x0FFE` Stage-4 capstone baton. */                       // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_system_runner_ready() -> bool {                                                                            // | || [C.1] FN_RDY    ||
    sys_runner_proof_sheet().earned_baton != 0                                                                       // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/** Returns `"READY"` or `"UNAVAILABLE"` for Tier-4 system suite health diagnostics. */                              // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn system_runner_status() -> &'static str {                                                                      // | || [C.1] FN_STS    ||
    if is_system_runner_ready() { "READY" } else { "UNAVAILABLE" }                                                   // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || | NOTE (Test Harness): Custom `fn main()` is intentionally [OMITTED]; `cargo test` drives Block 4 `#[test]`s.     | || [C.1] OMIT_NOTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Live Double-Rail DAR Projectors | Z=0 PROJECT ]--------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `SysRunnerFlightCard` onto 4 safe-stop T4 exits, Double-Rail labels & Tryte5 octets.       | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Stage-4 live-binary convergence faults legible across all 8 registered system domains.        | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors reverse-walk `Closing <-- Audit <-- Domain Suite` onto `CLEAR/THROW/TRIP`.         | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live Projectors ([MIN/REQ]) ]----------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Reverse-Walk Rails & Projection Functions ] - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( All 8 upgraded Stage-4 suites converge into `0x0FFE`, 86 links -> Filter sealed )   | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( System runner resting calmly at Tryte5 245 pending review )                         | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Any Stage-4 suite failure -> Closing <-- Audit localization back to system domain ) | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken caliper or self-audit halts runner closed at Tryte5 243 )                    | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/** Projects a [`SysRunnerFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` label. */                       // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_sys_runner_double_rail(card: &SysRunnerFlightCard) -> &'static str {                            // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (SysRunnerStatus::Halt as i8) {                                       // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (SysRunnerStatus::Rollback as i8) {                                                   // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (SysRunnerStatus::Await as i8) {                                                      // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/** Projects a [`SysRunnerFlightCard`] onto its Tryte5 sentinel octet (`243..=246`). */                              // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_sys_runner_tryte5(card: &SysRunnerFlightCard) -> u8 {                                           // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= (SysRunnerStatus::Halt as i8) {                                       // | || [C.2] PT5_H     ||
        omnicheck::error::Tryte5Trunk::Halt.as_u8()                                                                  // | || [C.2] PT5_HR    ||
    } else if card.micro_si == (SysRunnerStatus::Rollback as i8) {                                                   // | || [C.2] PT5_R     ||
        omnicheck::error::Tryte5Trunk::Rollback.as_u8()                                                              // | || [C.2] PT5_RR    ||
    } else if card.micro_si == (SysRunnerStatus::Await as i8) {                                                      // | || [C.2] PT5_A     ||
        omnicheck::error::Tryte5Trunk::Await.as_u8()                                                                 // | || [C.2] PT5_AR    ||
    } else {                                                                                                         // | || [C.2] PT5_P     ||
        omnicheck::error::Tryte5Trunk::Proceed.as_u8()                                                             // ==| || [C.2] PT5_PR    ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Runner Identity Seal & Earned Baton | Z=0 RECORD ]----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `SYSTEM_SUITE_ID` matching Block 1 `@id` & `SYS_RUNNER_SEALED` baton (`1`).               | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors the Tier-4 system Cargo binary identity across 4-Tier verification reports.                 | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Runner Identity Constant & Baton Pin ([MIN/REQ]) ]------------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Runner ID & Seal Baton ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/** Canonical dot-separated identity matching Block 1 `@id` for `tests.system`. */                                   // | || [C.3] DOC_ID    ||
pub const SYSTEM_SUITE_ID: &str = "omnicode.track7.validator.omnicheck.tests.system";                                // | || [C.3] SEAL_ID   ||
/** Earned compile-time verification baton certifying Tier-4 system runner closure (`1`). */                         // | || [C.3] DOC_SLD   ||
pub const SYS_RUNNER_SEALED: u32 = 1;                                                                              // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Runner Commit Gate & @closing_contract | Z=0 COMMIT ]----------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in `const fn` (`can_commit_sys_runner` & `commit_sys_runner_verdict`).          | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases cumulative Stage-4 baton `0x0FFE` ONLY when all 4 sections clear with zero padding drift.  | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_sys_runner` checks 12B POD pins; `commit_sys_runner_verdict` emits `Ok(0x0FFE)`.        | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Stage-4 Baton Emitter ([STD]) ]--------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On Predicate & Atomic Stage-4 Runner Gate ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
/** Pure `const` Commit Law predicate verifying whether `card` may release Stage-4 `0x0FFE`. */                      // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_sys_runner(card: &SysRunnerFlightCard) -> bool {                                             // | || [C.4] FN_CAN    ||
    SYS_RUNNER_SEALED == 1                                                                                           // | || [C.4] CAN_SLD   ||
        && !SYSTEM_SUITE_ID.is_empty()                                                                               // | || [C.4] CAN_ID    ||
        && card.static_asserts == 5                                                                                  // | || [C.4] CAN_SA    ||
        && card.unit_tests == 4                                                                                      // | || [C.4] CAN_UT    ||
        && card.sections == 4                                                                                        // | || [C.4] CAN_SEC   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (SysRunnerStatus::Await as i8)                                                           // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_sys_runner`] before releasing Stage-4 baton `0x0FFE`.
 *
 * # Errors
 * Returns `Err("E-AUDT-0031")` on halt or `Err("E-AUDT-0021")` on rollback.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_sys_runner_verdict(                                                                              // | || [C.4] FN_CMT0   ||
    card: &SysRunnerFlightCard,                                                                                      // | || [C.4] FN_CMT1   ||
) -> Result<u32, &'static str> {                                                                                     // | || [C.4] FN_CMT    ||
    if !can_commit_sys_runner(card) {                                                                                // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (SysRunnerStatus::Halt as i8) {                                   // | || [C.4] CMT_H     ||
            return Err("E-AUDT-0031");                                                                               // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        return Err("E-AUDT-0021");                                                                                   // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(SYS_STAGE4_EXPECTED_BATON)                                                                                  // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to DAR triage.         | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.unit_test | archetype=rust_test_suite | role=unit_test_suite               | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=test_harness | flight_card=true | readiness_probe=true | module_id=true            | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms real `omnicheck`/`omnitool` binaries pass across every foundation layer.      : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Feeds 12B `SysRunnerFlightCard` from Block 4 `A.5` (`1x`), projects              : || [C.5] INTERMED  ||
// ||   :   Double-Rail/Tryte5 & releases cumulative Stage-4 baton `0x0FFE` (`86` coded links) preserving `auditors`.   : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Tier-4 Clean Water Filter capstone binary closing Rungs 1..9 + 7A       : || [C.5] ENGINE    ||
// ||   :   (`functional -> unit -> integrated -> system`) with ALGO-02 V2 3rd key witness in Mode A & Mode B.          : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : All 8 Stage-4 suites converge (`0x0FFE`, 86 links); Filter complete.       : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : System runner pauses calmly at Tryte5 245 without mutating repo.           : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : System convergence fault routes cleanly back to failing Stage-4 domain.    : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken caliper or self-audit halts runner closed at Tryte5 243.            : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key 2 Samuel 7:22 (open:WEB) [C33.184[+-+00]]                                                : || [C.5] 3RD_KEY   ||
// ||   :   "Therefore you are great, Yahweh God: for there is none like you, neither is there any God                  : || [C.5] 3RD_TXT   ||
// ||   :    besides you, according to all that we have heard with our ears."                                           : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
