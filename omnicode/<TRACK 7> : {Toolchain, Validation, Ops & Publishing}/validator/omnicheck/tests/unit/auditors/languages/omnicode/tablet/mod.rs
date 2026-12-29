// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Tier-2 Unit Leaf: omnicode/tablet       | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, isolated `.tablet` unit suite & seams.    | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Unit-Test Identity ] - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omnicheck/tests/unit/auditors/languages/omnicode/tablet/mod.rs                         | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.tests.unit.auditors.languages.omnicode.tablet                | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Verification Floor - Tier-2 Isolated Unit Leaf (`omnicode/tablet/`, bit `0x0008`)        | || [M.2] LAYER     ||
// || | @archetype     rust_unit_test | verification_probe | std_only | zero_deps | zero_unsafe | tier_1_working        | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_unit_test ] | Option A 143+1 LF = 144 B | Rust 2024                        | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-21                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-28                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Unit Seams ([MIN/REQ]) ]------------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Track 7 Verification Floor (`unit_tests` Tier-2 `omnicode::tablet` Mirror)              | || [M.4] SYSTEM    ||
// || | @role          Isolate 100-Col Vault Walls, Col-77 Pillar, Room Pairing & `DIAG_OMNI_TABLET_0401..0404`         | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Tier-2 Unit Suite)                                | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) pure in-memory 100-col `.tablet` collider & DAR polarity probes (`0x0008`)                  | || [M.5] SCALE     ||
// || | @format        rust_vault_unit_test                                                                             | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 (probe) | IDEAL=4 (4-sec suite) | MAX=16B UnitTabletProofSheet            | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests class:rust_metadata.unit_test schema_tier:standard                                  | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         tests_unit_of: src/auditors/languages/omnicode/tablet/ | parent: unit/.../omnicode/mod.rs        | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Zero disk I/O; preserves roof, pillar, room-mismatch & rail probes + `DIAG_OMNI_TABLET_*`.    | || [M.6] INVAR 2   ||
// || |                3. Exports `UNIT_TABLET_SEALED`, `unit_tablet_self_audit` & `unit_tablet_proof_sheet` (`0x08`).  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Acts 4:9                                                                                       : || [Z:-1] KJV (0)  ||
// ||   :   "If we this day be examined of the good deed done to the impotent man, by what means he is made whole;"     : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Job 9:30                                                                                       : || [Z:-1] WEB (+1) ||
// ||   :   "If I wash myself with snow, and cleanse my hands with lye,"                                                : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C111.58[-+-00]] (Acts 4:9) | [C53.202[+0000]] (Job 9:30) dual-witness anchor                  : || [Z:-1] ANCHOR   ||
// ||   : @principle     Every 100-column `.tablet` wall and inner room stands square under exact geometric examination : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:632c26d1eef2d5bfbc532ccc:b7d17177d931b9ace49959e199f4e1b10b93341a9dda49a4      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Proves the 100-column box-wall collider catches even 1-column pillar shifts or       : || [M.8] HUMAN     ||
// ||   :     mismatched rooms while ignoring prose inside inner rooms mentioning block keywords.                       : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Exercises `audit_tablet_content_with_rules`, `expected_vault_roof`,            : || [M.8] INTERMED  ||
// ||   :     `tablet_hub_proof_sheet()`, and all four `DIAG_OMNI_TABLET_*` (`0401..0404`) error codes strictly in RAM. : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Tier-2 isolated unit mirror (`0x0008`) feeding 16B                    : || [M.8] ENGINE    ||
// ||   :     `unit_tablet_proof_sheet()` upward into `tests/unit/auditors/languages/omnicode/mod.rs` (`0x003F`).       : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.unit_test | modules=10 | tags=24 | seal=V2 | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, unit-suite ontology, and ALGO-02 witness slot locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Tier-2 Unit omnicode::tablet      | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Imports | O.3 Pins | O.4 Status & PODs | O.5 Model | O.6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Tier-2 Unit Tablet Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.unit_test : Tier-2 isolated unit mirror for `auditors::languages::omnicode::tablet`.    | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Suite Rustdoc & Allow: Closed `/*! ... */` docs + `#![allow(dead_code)]`.                  | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Zero-Dep Firewall    : Strictly `crate::common`, `omnicode::tablet`, `error` & `RuleSet`.  | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Leaf Pins & Bit      : Rev 5, leaf bit `0x0008`, 4 `DIAG_OMNI_TABLET_*` links.             | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Status & Proof PODs  : `UnitTabletStatus`, 12B `UnitTabletFlightCard` & 16B ProofSheet.    | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Leaf Multi-Line Rustdoc & Dead-Code Allowance | Z=0 THRESHOLD ]----------------------------------------+ || [O.1] SUITE_DOC ||
// || | DOC: WHAT - Documents Tier-2 isolated unit testing for `auditors::languages::omnicode::tablet` (`0x0008`).      | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Isolates 100-col `.tablet` walls, col-77 pillar & room pairing strictly in RAM (`0` disk I/O).      | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed `/*! ... */` multi-line docs + `#![allow(dead_code)]` cleanly inside `O.1.1`.                | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Documentation & Allow Latch ([MIN/REQ]) ]---------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Unit Tablet Leaf Header & Covered Diagnostic Codes ] - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Tier-2 isolated unit suite mirroring `omnicheck::auditors::languages::omnicode::tablet`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0401 | 249/0xF9 TrapBounds | -1:ROLLBACK]`: `DIAG_OMNI_TABLET_WALL_OR_BLANK`.
 * - `[E-OMNI-0402 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: `DIAG_OMNI_TABLET_PAIR_PARITY`.
 * - `[E-OMNI-0403 | 244/0xF4 Rollback | -1:ROLLBACK]`: `DIAG_OMNI_TABLET_STELE_OR_CLASS`.
 * - `[E-OMNI-0404 | 243/0xF3 Halt | NULL:HALT]`: `DIAG_OMNI_TABLET_SELF_AUDIT_HALT`.
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
#![allow(dead_code)]                                                                                               // ==| || [PIN] ALLOW_DC  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-Dep Workbench & Tablet Auditor Import Firewall | Z=0 FIREWALL ]-----------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits `Path`, `crate::common`, `omnicode::tablet`, `DIAG_OMNI_TABLET_*` & `RuleSet`.               | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Tier-2 unit probes strictly external to the crate with zero private access or disk writes.    | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports confined to `O.2.1` with zero leakage into Blocks 3, 4, or 5.                | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Workbench & `omnicode::tablet` Public Bindings ([MIN/REQ]) ]--------------------------------------- | || [O.2.1] TARGET  ||
// || | - - [ Group O.2.1.a: Assertion Helpers, Tablet Auditor API & Diagnostic Presets ] - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PTH   ||
use crate::common::{assert_proof_released, assert_tryte5_polarity};                                                  // | || [O.2] USE_CM    ||
use omnicheck::auditors::languages::omnicode::tablet::{                                                              // | || [O.2] USE_L0    ||
    TABLET_AUDITOR_ID, TABLET_FULL_CHILD_MASK, TABLET_HUB_SEALED, audit_tablet_content_with_rules,                   // | || [O.2] USE_L1    ||
    expected_vault_roof, is_tablet_auditor_ready, tablet_hub_proof_sheet, tablet_hub_self_audit,                     // | || [O.2] USE_L2    ||
};                                                                                                                   // | || [O.2] USE_LE    ||
use omnicheck::error::{                                                                                              // | || [O.2] USE_E0    ||
    DIAG_OMNI_TABLET_PAIR_PARITY, DIAG_OMNI_TABLET_SELF_AUDIT_HALT,                                                  // | || [O.2] USE_E1    ||
    DIAG_OMNI_TABLET_STELE_OR_CLASS, DIAG_OMNI_TABLET_WALL_OR_BLANK, Tryte5Trunk,                                    // | || [O.2] USE_E2    ||
};                                                                                                                   // | || [O.2] USE_EE    ||
use omnicheck::{CheckReport, RuleSet, T4Verdict};                                                                  // ==| || [O.2] USE_CR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Tier-2 Unit Leaf Pins & Bitmask | Z=0 PINS ]-------------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, unit bit `0x0008` & 4 `DIAG_OMNI_TABLET_*` diagnostic links.                           | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Aligns `unit/.../omnicode/tablet/mod.rs` 1:1 with `unit/.../omnicode/mod.rs` (`0x003F`).            | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified statically in Block 4 `A.1` const assertions before runtime tests execute.                 | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Unit Bit & Diagnostic Link Quota ([MIN/REQ]) ]------------------------------------------- | || [O.3.1] VECTORS ||
// || | - - [ Group O.3.1.a: Tier-2 Unit Tablet Leaf Constants ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Tier-2 isolated unit `omnicode::tablet` ABI revision pin (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed at `5`; verified statically in Block 4 `A.1`.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const UNIT_TABLET_REV: u32 = 5;                                                                                // ==| || [PIN] REV=5     ||
/**
 * Convergence bit owned by `tests::unit::auditors::languages::omnicode::tablet` (`0x0008`).
 *
 * # Value & Invariants
 * Disjoint power-of-two bit rolled upward by `tests/unit/auditors/languages/omnicode/mod.rs`.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const UNIT_TABLET_BIT: u32 = 0x0008;                                                                           // ==| || [PIN] BIT=0008  ||
/**
 * Count of distinct `DIAG_OMNI_TABLET_*` presets verified by this unit leaf (`4`).
 *
 * # Value & Invariants
 * Covers `DIAG_OMNI_TABLET_WALL_OR_BLANK` through `DIAG_OMNI_TABLET_SELF_AUDIT_HALT`.
 */                                                                                                                  // | || [O.3] DOC_LNK   ||
pub const UNIT_TABLET_LINK_COUNT: u16 = 4;                                                                         // ==| || [PIN] LNK=4     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Unit Status, 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]-----------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `UnitTabletStatus`, 12B `UnitTabletFlightCard` & 16B `UnitTabletProofSheet` PODs.           | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees uniform stack-only C-ABI telemetry across every Tier-2 Wing-7C unit mirror.              | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(i8)]` enum + `#[repr(C)]` zero-padding PODs pinned statically in Block 4 `A.1`.             | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Unit Status Enum & Proof PODs ([STD]) ]------------------------------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: UnitTabletStatus, 12B Flight Card & 16B Proof Sheet ] - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 outcome for `tests::unit::auditors::languages::omnicode::tablet` (`+1..-2`).
 *
 * # Variants
 * - `Proceed` (`+1`), `Await` (`0`), `Rollback` (`-1`), and `Halt` (`-2`).
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum UnitTabletStatus {                                                                                          // | || [O.4] ST_DEF    ||
    /** All 4 isolated `.tablet` unit checks cleared (`+1:PROCEED`). */                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Unit mirror resting cleanly at standby (`0:AWAIT`). */                                                       // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** Pillar shift, room mismatch, or W^X boundary drifted (`-1:ROLLBACK`). */                                     // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Self-audit or compile-time seal invariant tripped (`NULL:HALT`). */                                          // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Tier-2 Unit Tablet Flight Card POD.
 *
 * # Fields
 * - `static_asserts`, `unit_tests`, `macro_cpi`, `micro_si`, `sections`, `reserved`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct UnitTabletFlightCard {                                                                                    // | || [O.4] FC_DEF    ||
    /** Count of static assertions pinned in Block 4 (`5`). */                                                       // | || [O.4] FC_F1     ||
    pub static_asserts: u32,                                                                                         // | || [POD] ASSERTS   ||
    /** Count of live `#[test]` cases hosted in Block 4 (`4`). */                                                    // | || [O.4] FC_F2     ||
    pub unit_tests: u32,                                                                                             // | || [POD] TESTS     ||
    /** Macro CPI- rail ground clarity (`+1` clear, `-2` trip). */                                                   // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /** Micro -SI rail unit verdict (`+1`, `0`, `-1`, `-2`). */                                                      // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /** Count of canonical sections (`4`). */                                                                        // | || [O.4] FC_F5     ||
    pub sections: u8,                                                                                                // | || [POD] SECS      ||
    /** Explicit zero alignment pad byte locking exact 12-byte ABI size. */                                          // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Tier-2 Unit Tablet Proof Sheet POD.
 *
 * # Fields
 * - `earned_baton`, `criteria_mask`, `escalation_code` (`0401..0404`), `sec1..sec4`, `validity`,
 *   `soundness`, `t4_verdict`, and `reserved` (`0`).
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct UnitTabletProofSheet {                                                                                    // | || [O.4] PS_DEF    ||
    /** Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`). */                                     // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold). */                               // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else DAR subcode (`401..=404`). */                                                          // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 static calipers verdict (`+1` or `-2`). */                                                         // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 self-audit verdict (`+1` or `-2`). */                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 live boundary probe verdict (`+1`, `0`, `-1`, or `-2`). */                                         // | || [O.4] PS_F6     ||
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
// ||   : For Everyday Builders: Confirms 100-col `.tablet` vaults stay square and catch 1-column pillar shifts.        : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Pins `UNIT_TABLET_BIT = 0x0008`, `DIAG_OMNI_TABLET_0401..0404` & 12B/16B PODs    : || [O.5] INTERMED  ||
// ||   :   ahead of Block 3 isolated boundary probes for `tests/unit/auditors/languages/omnicode/mod.rs`.              : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Tier-2 unit mirror (`0x0008`) isolating `omnicode/tablet/`     : || [O.5] ENGINE    ||
// ||   :   strictly in memory before Wing-7C (`0x003F -> 0x0200`) and umbrella (`0x0300`) baton rollup.                : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.unit_test | zero_deps=true | zero_unsafe=true | repr_c=true                : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Isolated omnicode::tablet Unit Probes     | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Row & Clean | [B.2] Faults | [B.3] Oracle | [B.4] WHY/Gate                   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] rust_body.unit_test : Pure in-memory isolated unit probes & 100-col row builder for `omnicode::tablet`| || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Row & Clean      : `make_row` & `probe_clean_unit_tablet` verifying 100-col vault + rule.    | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Fault Vectors    : `probe_fault_unit_tablet` catching `#!`, pillar shift, room & rail.       | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Status Evaluator : `eval_unit_tablet_status` classifying isolated `.tablet` unit health.     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY : Strict zero-`#[test]` Body boundary + `@body_contract`.                   | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Synthetic 100-Col Row Builder & Clean Vault Probe | Z=0 FIXTURES ]----------------------------+ || [B.1] FIXTURES  ||
// || | DOC: WHAT - Publishes `make_row()` & verifies a 100-col `[wx_safe]` vault with inner rule text passes cleanly.  | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Isolates exact 100-col `.tablet` pillar geometry & inner-rule parsing strictly in RAM (`0` I/O).    | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Builds exact 73+21 interior/gutter rows via `make_row` cleanly inside `B.1.1`.                      | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: 100-Col Vault Row Builder & Nominal Probe ([MIN/REQ]) ]-------------------------------------------- | || [B.1.1] NOM_FNS ||
// || | - - [ Group B.1.1.a: `make_row` & `probe_clean_unit_tablet` ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Synthesizes an exact 100-column `.tablet` body row `| <73-col inner> | <21-col gutter>|`.
 *
 * # Arguments
 * - `inner_text`: Interior chamber text padded with spaces to 73 columns.
 * - `gutter_text`: Right-gutter label padded with spaces to 21 columns.
 *
 * # Returns
 * Single-line 100-column ASCII `.tablet` row string.
 */                                                                                                                  // | || [B.1] DOC_MR    ||
#[must_use]                                                                                                          // | || [B.1] MU_MR     ||
pub fn make_row(inner_text: &str, gutter_text: &str) -> String {                                                     // | || [B.1] FN_MR     ||
    let mut inner = inner_text.to_string();                                                                          // | || [B.1] MR_I0     ||
    while inner.len() < 73 { inner.push(' '); }                                                                      // | || [B.1] MR_I1     ||
    let mut gut = gutter_text.to_string();                                                                           // | || [B.1] MR_G0     ||
    while gut.len() < 21 { gut.push(' '); }                                                                          // | || [B.1] MR_G1     ||
    format!("| {inner} | {gut}|")                                                                                  // ==| || [B.1] MR_RET    ||
}                                                                                                                    // | || [B.1] FN_MRE    ||
/**
 * Evaluates a clean 100-column `.tablet` vault (including inner rule text) strictly in memory via
 * `audit_tablet_content_with_rules`.
 *
 * # Returns
 * `true` when `TABLET_AUDITOR_ID` is non-empty, `expected_vault_roof().len() == 100`, and vault ok.
 */                                                                                                                  // | || [B.1] DOC_CLN   ||
#[must_use]                                                                                                          // | || [B.1] MU_CLN    ||
pub fn probe_clean_unit_tablet() -> bool {                                                                           // | || [B.1] FN_CLN    ||
    let bar = expected_vault_roof();                                                                                 // | || [B.1] CL_BR     ||
    let rule_room = format!("| {:<69} |", "required_blocks: BLOCK 1: | BLOCK 5:");                                   // | || [B.1] CL_RR     ||
    let lines = [                                                                                                    // | || [B.1] CL_L0     ||
        bar.clone(), make_row("BLOCK 1: ROOM 1.1 | [wx_safe]", "[B1] META"),                                         // | || [B.1] CL_L1     ||
        make_row("BLOCK 2: ROOM 2.1", "[B2] OPEN"), make_row("BLOCK 3: ROOM 3.1", "[B3] BODY"),                      // | || [B.1] CL_L2     ||
        make_row(&rule_room, "[B3] RULE"), make_row("BLOCK 4: ROOM 4.1", "[B4] AUDIT"),                              // | || [B.1] CL_L3     ||
        make_row("BLOCK 5: ROOM 5.1", "[B5] SEAL"), bar.clone(),                                                     // | || [B.1] CL_L4     ||
    ];                                                                                                               // | || [B.1] CL_LE     ||
    let payload = format!("{}\n", lines.join("\n"));                                                                 // | || [B.1] CL_PY     ||
    let mut r = CheckReport::default();                                                                              // | || [B.1] CL_RP     ||
    let rules = RuleSet::builtin_rev5();                                                                             // | || [B.1] CL_RL     ||
    audit_tablet_content_with_rules(Path::new("ok.tablet"), payload.as_bytes(), &rules, &mut r);                     // | || [B.1] CL_AU     ||
    !TABLET_AUDITOR_ID.is_empty() && bar.len() == 100 && r.verdict() == T4Verdict::Proceed                         // ==| || [B.1] CL_OK     ||
}                                                                                                                    // | || [B.1] FN_CLNE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Adversarial Shebang, Pillar Shift, Room & Unclosed Rail Probes | Z=0 FAULT_VECTORS ]--------+ || [B.2] FAULTS    ||
// || | DOC: WHAT - Probes `#!/bin/sh`, 1-col shifted pillar, mismatched `ROOM 2.1` in `BLOCK 1` & unclosed rail.       | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms `omnicode::tablet` catches W^X, column geometry & inner chamber violations fail-closed.    | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Static fault payloads evaluated against `RuleSet::builtin_rev5()` cleanly inside `B.2.1`.           | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Isolated Adversarial `.tablet` Boundary Vectors ([MIN/REQ]) ]-------------------------------------- | || [B.2.1] FAULT_FN||
// || | - - [ Group B.2.1.a: Shebang, Shifted Pillar, Wrong Room & Unclosed Inner Rail ] - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Evaluates shebang W^X, shifted pillar, mismatched `ROOM 2.1` inside `BLOCK 1`, and unclosed
 * inner chamber rail strictly in memory via `audit_tablet_content_with_rules`.
 *
 * # Returns
 * `true` strictly when all 4 fault payloads trigger `-1:ROLLBACK`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0401 | 249/0xF9 TrapBounds | -1:ROLLBACK]`: `DIAG_OMNI_TABLET_WALL_OR_BLANK`.
 * - `[E-OMNI-0403 | 244/0xF4 Rollback | -1:ROLLBACK]`: `DIAG_OMNI_TABLET_STELE_OR_CLASS`.
 */                                                                                                                  // | || [B.2] DOC_FLT   ||
#[must_use]                                                                                                          // | || [B.2] MU_FLT    ||
pub fn probe_fault_unit_tablet() -> bool {                                                                           // | || [B.2] FN_FLT    ||
    let rules = RuleSet::builtin_rev5();                                                                             // | || [B.2] FL_RL     ||
    let bar = expected_vault_roof();                                                                                 // | || [B.2] FL_BR     ||
    let sh = format!("#!/bin/sh\n{bar}");                                                                            // | || [B.2] FL_S1     ||
    let mut r1 = CheckReport::default();                                                                             // | || [B.2] FL_R1     ||
    audit_tablet_content_with_rules(Path::new("wx.tablet"), sh.as_bytes(), &rules, &mut r1);                         // | || [B.2] FL_A1     ||
    let shifted = format!("{bar}\n| {} | X [B1] |\n{bar}\n", "x".repeat(71));                                        // | || [B.2] FL_S2     ||
    let mut r2 = CheckReport::default();                                                                             // | || [B.2] FL_R2     ||
    audit_tablet_content_with_rules(Path::new("col.tablet"), shifted.as_bytes(), &rules, &mut r2);                   // | || [B.2] FL_A2     ||
    let rail = format!("| +{}+ | {:<20} |", "-".repeat(71), "");                                                     // | || [B.2] FL_RAI    ||
    let mm = [                                                                                                       // | || [B.2] FL_M0     ||
        bar.clone(), make_row("BLOCK 1: ROOM 1.1", "[B1] META"), rail.clone(),                                       // | || [B.2] FL_M1     ||
        make_row("| ROOM 2.1: WRONG BLOCK", "[wx_safe]"), rail.clone(),                                              // | || [B.2] FL_M2     ||
        make_row("BLOCK 2: OPEN", "[B2] OPEN"), make_row("BLOCK 3: BODY", "[B3] BODY"),                              // | || [B.2] FL_M3     ||
        make_row("BLOCK 4: AUDIT", "[B4] AUDIT"),                                                                    // | || [B.2] FL_M4     ||
        make_row("BLOCK 5: CLOSING", "[B5] SEAL"), bar.clone(),                                                      // | || [B.2] FL_M4B    ||
    ].join("\n");                                                                                                    // | || [B.2] FL_ME     ||
    let mut r3 = CheckReport::default();                                                                             // | || [B.2] FL_R3     ||
    audit_tablet_content_with_rules(Path::new("bad.tablet"), mm.as_bytes(), &rules, &mut r3);                        // | || [B.2] FL_A3     ||
    let open = [                                                                                                     // | || [B.2] FL_O0     ||
        bar.clone(), make_row("BLOCK 1: ROOM 1.1", "[B1] META"), rail,                                               // | || [B.2] FL_O1     ||
        make_row("| ROOM 1.1: OPEN ONLY", "[wx_safe]"), make_row("BLOCK 2: OPEN", "[B2] OPEN"),                      // | || [B.2] FL_O2     ||
        make_row("BLOCK 3: BODY", "[B3] BODY"), make_row("BLOCK 4: AUDIT", "[B4] AUDIT"),                            // | || [B.2] FL_O3     ||
        make_row("BLOCK 5: CLOSING", "[B5] SEAL"), bar,                                                              // | || [B.2] FL_O4     ||
    ].join("\n");                                                                                                    // | || [B.2] FL_OE     ||
    let mut r4 = CheckReport::default();                                                                             // | || [B.2] FL_R4     ||
    audit_tablet_content_with_rules(Path::new("open.tablet"), open.as_bytes(), &rules, &mut r4);                     // | || [B.2] FL_A4     ||
    r1.verdict() == T4Verdict::Rollback && r2.verdict() == T4Verdict::Rollback                                       // | || [B.2] FL_OK1    ||
        && r3.verdict() == T4Verdict::Rollback && r4.verdict() == T4Verdict::Rollback                              // ==| || [B.2] FL_OK2    ||
}                                                                                                                    // | || [B.2] FN_FLTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Isolated Unit Tablet Status Evaluator | Z=0 ORACLE ]------------------------------------------+ || [B.3] ORACLE    ||
// || | DOC: WHAT - Evaluates nominal + fault probes + `tablet_hub_proof_sheet()` into `UnitTabletStatus`.              | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Provides one pure deterministic oracle consumed by Block 4 `A.3`/`A.5` Proof Sheet synthesis.       | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Checks `TABLET_HUB_SEALED`, `is_tablet_auditor_ready()`, `tablet_hub_proof_sheet()` & probes.       | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Isolated `.tablet` Unit T4 Status Selector ([MIN/REQ]) ]------------------------------------------- | || [B.3.1] ORACLE_F||
// || | - - [ Group B.3.1.a: `eval_unit_tablet_status` Deterministic Evaluator ] - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Classifies live isolated `omnicode::tablet` unit checks into [`UnitTabletStatus`].
 *
 * # Returns
 * `Proceed` when `tablet_hub_proof_sheet`, nominal, and fault probes clear; `Rollback` on drift;
 * `Halt` when crate self-audit or seal fails.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub fn eval_unit_tablet_status() -> UnitTabletStatus {                                                               // | || [B.3] FN_EV     ||
    if TABLET_HUB_SEALED != 1 || tablet_hub_self_audit().is_err() || !is_tablet_auditor_ready() {                    // | || [B.3] EV_H      ||
        return UnitTabletStatus::Halt;                                                                               // | || [B.3] EV_HR     ||
    }                                                                                                                // | || [B.3] EV_HE     ||
    let ps = tablet_hub_proof_sheet();                                                                               // | || [B.3] EV_PS     ||
    if ps.earned_baton == 0 || ps.validity != 1 || TABLET_FULL_CHILD_MASK != 0x07 {                                  // | || [B.3] EV_PCHK   ||
        return UnitTabletStatus::Halt;                                                                               // | || [B.3] EV_PR     ||
    }                                                                                                                // | || [B.3] EV_PE     ||
    if probe_clean_unit_tablet() && probe_fault_unit_tablet() {                                                      // | || [B.3] EV_OK     ||
        UnitTabletStatus::Proceed                                                                                  // ==| || [B.3] EV_PRO    ||
    } else {                                                                                                         // | || [B.3] EV_EL     ||
        UnitTabletStatus::Rollback                                                                                   // | || [B.3] EV_RB     ||
    }                                                                                                                // | || [B.3] EV_END    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Confirms 100-col `.tablet` vaults stay square and catch 1-column pillar shifts.        : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Isolates `make_row`, `probe_clean_unit_tablet`, `probe_fault_unit_tablet`, and   : || [B.4] INTERMED  ||
// ||   :   `eval_unit_tablet_status` in Block 3 with zero `#[test]` attributes and zero filesystem I/O.                : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Pure in-memory Tier-2 unit mirror (`rust_body.unit_test`, `0x0008`)     : || [B.4] ENGINE    ||
// ||   :   feeding Block 4 `unit_tablet_proof_sheet()` and Wing-7C (`0x003F -> 0x0200`) convergence.                   : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.unit_test | archetype=verification_probe | subsystems=3 | zero_deps=true       : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                         : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=3                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Unit omnicode::tablet   | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Tier-2 Unit Tablet 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]----------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.unit_test : Tier-2 isolated `omnicode::tablet` QA, Signal Triad, 4 `#[test]`s & Proof.     | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 5 compile-time calipers pinning Rev 5, `0x0008`, 4 links & 12B/16B PODs.     | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `unit_tablet_self_audit` verifying `tablet_hub_self_audit` & Tryte5 codes.   | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `unit_tablet_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP`.           | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Tests  : 4 isolated `#[test]`s proving 100-col roof, pillar shift, rooms & Proof.     | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable 1x `unit_tablet_proof_sheet` synthesizer (`0x0008`).              | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`domain=tests`, `unit_tests=4`).       | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED (`0x0008`) | 0:AWAIT | -1:ROLLBACK (`0401..0403`) | NULL:HALT (`0404`).                | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (5 Compile-Time Unit Calipers) | Z=0 CALIBERS ]-----------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 5 compile-time calipers for Rev 5, bit `0x0008`, 4 links & 12B/16B POD layouts.               | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Fails compilation immediately if unit bit, link quota, or POD C-ABI layout drifts.                  | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Zero-cost compile-time const assertions evaluated by `rustc` before any unit test executes.         | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Bit, Link Quota, Crate Seal & POD Layout Calipers ([MIN/REQ]) ]----------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Five Compile-Time Tier-2 Unit Tablet Invariants ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(                                                                                               // | || [A.1] REV_0     ||
    UNIT_TABLET_REV == 5 && UNIT_TABLET_BIT == 0x0008 && UNIT_TABLET_LINK_COUNT == 4                                 // | || [A.1] REV_1     ||
);                                                                                                                 // ==| || [A.1] REV_PIN   ||
const _: () = assert!(                                                                                               // | || [A.1] BIT_0     ||
    UNIT_TABLET_BIT.count_ones() == 1 && TABLET_HUB_SEALED == 1 && TABLET_FULL_CHILD_MASK == 0x07                    // | || [A.1] BIT_1     ||
);                                                                                                                 // ==| || [A.1] BIT_PIN   ||
const _: () = assert!(std::mem::size_of::<UnitTabletFlightCard>() == 12);                                          // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(std::mem::size_of::<UnitTabletProofSheet>() == 16);                                          // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (UnitTabletStatus::Proceed as i8) == 1 && (UnitTabletStatus::Await as i8) == 0                                   // | || [A.1] T4_POS    ||
        && (UnitTabletStatus::Rollback as i8) == -1 && (UnitTabletStatus::Halt as i8) == -2                          // | || [A.1] T4_NEG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Isolated Unit Tablet Self-Audit) | Z=0 RUNTIME PROBE ]--------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Verifies `tablet_hub_self_audit()`, non-empty `TABLET_AUDITOR_ID` & `DIAG_OMNI_TABLET_*` codes.     | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures Tier-2 unit suite rejects broken crate invariants or malformed diagnostic codes early.      | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive in-memory check returning `Result<(), &'static str>` cleanly.                       | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive Unit Tablet Self-Audit ([MIN/REQ]) ]----------------------------------------------- | || [A.2.1] PROBE   ||
// || | - - [ Group A.2.1.a: `tablet_hub_self_audit()` & 4-Code Diagnostic Check ] - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Runs non-destructive self-audit verifying `tablet_hub_self_audit()` and
 * `DIAG_OMNI_TABLET_0401..0404`.
 *
 * # Returns
 * `Ok(())` when crate self-audit, auditor ID, and all 4 diagnostic presets hold cleanly.
 *
 * # Errors
 * Returns `Err("E-OMNI-0404")` when any invariant fails.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn unit_tablet_self_audit() -> Result<(), &'static str> {                                                        // | || [A.2] SELF      ||
    if TABLET_AUDITOR_ID.is_empty() || tablet_hub_self_audit().is_err() {                                            // | || [A.2] SA_CR     ||
        return Err("E-OMNI-0404");                                                                                   // | || [A.2] SA_CRE    ||
    }                                                                                                                // | || [A.2] SA_CREE   ||
    let codes_ok = DIAG_OMNI_TABLET_WALL_OR_BLANK.is_valid()                                                         // | || [A.2] SA_C0     ||
        && DIAG_OMNI_TABLET_PAIR_PARITY.is_valid()                                                                   // | || [A.2] SA_C0B    ||
        && DIAG_OMNI_TABLET_STELE_OR_CLASS.is_valid()                                                                // | || [A.2] SA_C1     ||
        && DIAG_OMNI_TABLET_SELF_AUDIT_HALT.is_valid();                                                              // | || [A.2] SA_C1B    ||
    if !codes_ok || UNIT_TABLET_MODULE_ID.is_empty() || UNIT_TABLET_SEALED != 1 {                                    // | || [A.2] SA_CHK    ||
        return Err("E-OMNI-0404");                                                                                   // | || [A.2] SA_ERR    ||
    }                                                                                                                // | || [A.2] SA_END    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] SELF_END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | Z=0 TRIAD ]------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `unit_tablet_triad_gate` pairing `unit_tablet_self_audit()` with `eval_unit_tablet_status()`.  | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Separates Macro CPI- self-audit ground from Micro -SI 100-col `.tablet` boundary checks cleanly.    | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Short-circuits to `UnitTabletStatus::Halt` on self-audit fail, else returns live oracle status.     | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] GATE    ||
// || | - - [ Group A.3.1.a: `unit_tablet_triad_gate` & 4-Signal Quad Map ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
/**
 * Evaluates the live Signal Triad gate for `unit::auditors::languages::omnicode::tablet`.
 *
 * # Returns
 * [`UnitTabletStatus::Halt`] when self-audit fails, else live [`eval_unit_tablet_status()`].
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] TG_MU     ||
pub fn unit_tablet_triad_gate() -> UnitTabletStatus {                                                                // | || [A.3] TRIAD_FN  ||
    if unit_tablet_self_audit().is_err() {                                                                           // | || [A.3] GATE_WIRE ||
        return UnitTabletStatus::Halt;                                                                               // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    eval_unit_tablet_status()                                                                                      // ==| || [A.3] EVAL_RET  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Unit Leaf Signal Semantics                          | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_bit08@R20 | A.2=tablet_audit@R10 | A.3=triad_gate@R15 | A.4=four_sec_tests@R5                | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Live Four-Section Isolated Unit Tests | Z=0 UNIT_TESTS ]--------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Executes 4 canonical Tier-2 `#[test]` cases preserving legacy `.tablet` checks & `0401..0404`.      | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Isolates 100-col roof, pillar shift, `#!`, room mismatch & unclosed rail strictly in memory.        | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Executed via `cargo test --test unit_tests auditors::languages::omnicode::tablet::` cleanly.        | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Tier-2 Isolated Unit Test Cases ([STD]) ]--------------------------------------------- | || [A.4.1] UNIT_FNS||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[test]                                                                                                              // | || [A.4] T1_ATTR   ||
fn test_unit_tablet_sec1_always_pass_clean_vault_and_inner_rule_text() {                                             // | || [A.4] SEC1_PASS ||
    let bar = expected_vault_roof();                                                                                 // | || [A.4] T1_BR     ||
    let rule_room = format!("| {:<69} |", "required_blocks: BLOCK 1: | BLOCK 5:");                                   // | || [A.4] T1_RR     ||
    let lines = [                                                                                                    // | || [A.4] T1_L0     ||
        bar.clone(), make_row("BLOCK 1: ROOM 1.1 | [wx_safe]", "[B1] META"),                                         // | || [A.4] T1_L1     ||
        make_row("BLOCK 2: ROOM 2.1", "[B2] OPEN"), make_row("BLOCK 3: ROOM 3.1", "[B3] BODY"),                      // | || [A.4] T1_L2     ||
        make_row(&rule_room, "[B3] RULE"), make_row("BLOCK 4: ROOM 4.1", "[B4] AUDIT"),                              // | || [A.4] T1_L3     ||
        make_row("BLOCK 5: ROOM 5.1", "[B5] SEAL"), bar,                                                             // | || [A.4] T1_L4     ||
    ];                                                                                                               // | || [A.4] T1_LE     ||
    let payload = format!("{}\n", lines.join("\n"));                                                                 // | || [A.4] T1_PY     ||
    let mut r = CheckReport::default();                                                                              // | || [A.4] T1_RP     ||
    let rules = RuleSet::builtin_rev5();                                                                             // | || [A.4] T1_RL     ||
    audit_tablet_content_with_rules(Path::new("ok.tablet"), payload.as_bytes(), &rules, &mut r);                     // | || [A.4] T1_AU     ||
    assert_eq!(r.verdict(), T4Verdict::Proceed, "{:?}", r.issues);                                                   // | || [A.4] T1_VR     ||
    assert!(probe_clean_unit_tablet());                                                                              // | || [A.4] T1_CLN    ||
}                                                                                                                    // | || [A.4] T1_END    ||
#[test]                                                                                                              // | || [A.4] T2_ATTR   ||
fn test_unit_tablet_sec2_never_fail_catches_pillar_shift_and_shebang() {                                             // | || [A.4] SEC2_FAIL ||
    let bad = format!("#!/bin/sh\n{}", expected_vault_roof());                                                       // | || [A.4] T2_S1     ||
    let mut r = CheckReport::default();                                                                              // | || [A.4] T2_R1     ||
    let rules = RuleSet::builtin_rev5();                                                                             // | || [A.4] T2_RL     ||
    audit_tablet_content_with_rules(Path::new("wx.tablet"), bad.as_bytes(), &rules, &mut r);                         // | || [A.4] T2_A1     ||
    assert_eq!(r.verdict(), T4Verdict::Rollback);                                                                    // | || [A.4] T2_RB1    ||
    let shifted = format!(                                                                                           // | || [A.4] T2_S2A    ||
        "{}\n| {} | X [B1] |\n{}\n", expected_vault_roof(), "x".repeat(71), expected_vault_roof(),                   // | || [A.4] T2_S2B    ||
    );                                                                                                               // | || [A.4] T2_S2     ||
    let mut sr = CheckReport::default();                                                                             // | || [A.4] T2_R2     ||
    audit_tablet_content_with_rules(Path::new("col.tablet"), shifted.as_bytes(), &rules, &mut sr);                   // | || [A.4] T2_A2     ||
    assert_eq!(sr.verdict(), T4Verdict::Rollback);                                                                   // | || [A.4] T2_RB2    ||
    assert!(probe_fault_unit_tablet());                                                                              // | || [A.4] T2_FLT    ||
}                                                                                                                    // | || [A.4] T2_END    ||
#[test]                                                                                                              // | || [A.4] T3_ATTR   ||
fn test_unit_tablet_sec3_invariants_roof_is_100_cols() {                                                             // | || [A.4] SEC3_INV  ||
    let roof = expected_vault_roof();                                                                                // | || [A.4] T3_RF     ||
    assert_eq!(roof.len(), 100);                                                                                     // | || [A.4] T3_LN     ||
    assert!(roof.starts_with("+=") && roof.ends_with("=+"));                                                         // | || [A.4] T3_ST     ||
    let bar = roof;                                                                                                  // | || [A.4] T3_BR     ||
    let rail = format!("| +{}+ | {:<20} |", "-".repeat(71), "");                                                     // | || [A.4] T3_RAI    ||
    let mismatched = [                                                                                               // | || [A.4] T3_M0     ||
        bar.clone(), make_row("BLOCK 1: ROOM 1.1", "[B1] META"), rail.clone(),                                       // | || [A.4] T3_M1     ||
        make_row("| ROOM 2.1: WRONG BLOCK", "[wx_safe]"), rail.clone(),                                              // | || [A.4] T3_M2     ||
        make_row("BLOCK 2: OPEN", "[B2] OPEN"), make_row("BLOCK 3: BODY", "[B3] BODY"),                              // | || [A.4] T3_M3     ||
        make_row("BLOCK 4: AUDIT", "[B4] AUDIT"),                                                                    // | || [A.4] T3_M4     ||
        make_row("BLOCK 5: CLOSING", "[B5] SEAL"), bar.clone(),                                                      // | || [A.4] T3_M4B    ||
    ].join("\n");                                                                                                    // | || [A.4] T3_ME     ||
    let rules = RuleSet::builtin_rev5();                                                                             // | || [A.4] T3_RL     ||
    let mut r_bad = CheckReport::default();                                                                          // | || [A.4] T3_RB     ||
    audit_tablet_content_with_rules(                                                                                 // | || [A.4] T3_A1     ||
        Path::new("bad.tablet"), mismatched.as_bytes(), &rules, &mut r_bad,                                          // | || [A.4] T3_A1B    ||
    );                                                                                                               // | || [A.4] T3_A1C    ||
    assert_eq!(r_bad.verdict(), T4Verdict::Rollback);                                                                // | || [A.4] T3_V1     ||
    let unclosed = [                                                                                                 // | || [A.4] T3_O0     ||
        bar.clone(), make_row("BLOCK 1: ROOM 1.1", "[B1] META"), rail,                                               // | || [A.4] T3_O1     ||
        make_row("| ROOM 1.1: OPEN ONLY", "[wx_safe]"), make_row("BLOCK 2: OPEN", "[B2] OPEN"),                      // | || [A.4] T3_O2     ||
        make_row("BLOCK 3: BODY", "[B3] BODY"), make_row("BLOCK 4: AUDIT", "[B4] AUDIT"),                            // | || [A.4] T3_O3     ||
        make_row("BLOCK 5: CLOSING", "[B5] SEAL"), bar,                                                              // | || [A.4] T3_O4     ||
    ].join("\n");                                                                                                    // | || [A.4] T3_OE     ||
    let mut r_open = CheckReport::default();                                                                         // | || [A.4] T3_RO     ||
    audit_tablet_content_with_rules(                                                                                 // | || [A.4] T3_A2     ||
        Path::new("open.tablet"), unclosed.as_bytes(), &rules, &mut r_open,                                          // | || [A.4] T3_A2B    ||
    );                                                                                                               // | || [A.4] T3_A2C    ||
    assert_eq!(r_open.verdict(), T4Verdict::Rollback);                                                               // | || [A.4] T3_V2     ||
    assert_tryte5_polarity(DIAG_OMNI_TABLET_WALL_OR_BLANK, Tryte5Trunk::TrapBounds, -1, "0401");                     // | || [A.4] T3_C1     ||
    assert_tryte5_polarity(DIAG_OMNI_TABLET_PAIR_PARITY, Tryte5Trunk::TrapParityCrc, -1, "0402");                    // | || [A.4] T3_C2     ||
    assert_tryte5_polarity(DIAG_OMNI_TABLET_STELE_OR_CLASS, Tryte5Trunk::Rollback, -1, "0403");                      // | || [A.4] T3_C3     ||
    assert_tryte5_polarity(DIAG_OMNI_TABLET_SELF_AUDIT_HALT, Tryte5Trunk::Halt, -2, "0404");                         // | || [A.4] T3_C4     ||
    let expected = concat!(                                                                                          // | || [A.4] T3_ID0    ||
        "omnicode.track7.validator.omnicheck.tests.unit.",                                                           // | || [A.4] T3_ID1    ||
        "auditors.languages.omnicode.tablet",                                                                        // | || [A.4] T3_ID2    ||
    );                                                                                                               // | || [A.4] T3_IDE    ||
    assert_eq!(UNIT_TABLET_MODULE_ID, expected);                                                                     // | || [A.4] T3_ID     ||
}                                                                                                                    // | || [A.4] T3_END    ||
#[test]                                                                                                              // | || [A.4] T4_ATTR   ||
fn test_unit_tablet_sec4_emergence_readiness() {                                                                     // | || [A.4] SEC4_EMER ||
    let ps = unit_tablet_proof_sheet();                                                                              // | || [A.4] T4_PS     ||
    let card = unit_tablet_flight_card();                                                                            // | || [A.4] T4_FC     ||
    assert_proof_released(ps.earned_baton, ps.validity, ps.t4_verdict, "unit_tablet_ps");                            // | || [A.4] T4_PR     ||
    assert_eq!(ps.criteria_mask, 0x000F);                                                                            // | || [A.4] T4_CM     ||
    assert_eq!(unit_tablet_triad_gate(), UnitTabletStatus::Proceed);                                                 // | || [A.4] T4_TG     ||
    assert_eq!(project_unit_tablet_double_rail(&card), "CLEAR:PROCEED");                                             // | || [A.4] T4_DR     ||
    assert_eq!(commit_unit_tablet_verdict(&card), Ok(UNIT_TABLET_BIT));                                              // | || [A.4] T4_CMT    ||
    assert!(unit_tablet_self_audit().is_ok() && is_tablet_auditor_ready());                                          // | || [A.4] T4_UP     ||
    assert!(is_unit_tablet_ready() && unit_tablet_status() == "READY");                                              // | || [A.4] T4_RDY    ||
}                                                                                                                    // | || [A.4] T4_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Tier-2 Unit Tablet Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]--------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `UnitTabletProofSheet` evaluating Sec 1..Sec 4 once (`1x`) + `0x0008` baton relay.  | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Hands `unit/.../omnicode/mod.rs` one verified 16B POD without re-running probes per caller.         | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `C.1` (`unit_tablet_flight_card`) & `C.4` commit gate cleanly.               | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Unit Tablet Proof Sheet Synthesizer ([STD]) ]---------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `unit_tablet_proof_sheet` & Baton Interlock ] - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates Tier-2 `unit::auditors::languages::omnicode::tablet` criteria once (`1x`) into
 * [`UnitTabletProofSheet`].
 *
 * # Returns
 * Fixed 16-byte [`UnitTabletProofSheet`] releasing `UNIT_TABLET_BIT` (`0x0008`) when valid & sound.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn unit_tablet_proof_sheet() -> UnitTabletProofSheet {                                                           // | || [A.5] FN_PS     ||
    let sec1: i8 = if UNIT_TABLET_REV == 5 && TABLET_HUB_SEALED == 1 { 1 } else { -2 };                              // | || [A.5] PS_S1     ||
    let sec2: i8 = if unit_tablet_self_audit().is_ok() { 1 } else { -2 };                                            // | || [A.5] PS_S2     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 {                                                                         // | || [A.5] PS_S3A    ||
        eval_unit_tablet_status() as i8                                                                              // | || [A.5] PS_S3B    ||
    } else {                                                                                                         // | || [A.5] PS_S3C    ||
        UnitTabletStatus::Halt as i8                                                                                 // | || [A.5] PS_S3D    ||
    };                                                                                                               // | || [A.5] PS_S3     ||
    let sec4: i8 = if sec1 > 0 && sec2 > 0 && sec3 >= 0 && UNIT_TABLET_SEALED == 1 {                                 // | || [A.5] PS_S4     ||
        1                                                                                                            // | || [A.5] PS_S4A    ||
    } else {                                                                                                         // | || [A.5] PS_S4B    ||
        sec3                                                                                                         // | || [A.5] PS_S4C    ||
    };                                                                                                               // | || [A.5] PS_S4D    ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if sec1 >= 0 { mask |= 0x0001; }                                                                                 // | || [A.5] PS_M1     ||
    if sec2 >= 0 { mask |= 0x0002; }                                                                                 // | || [A.5] PS_M2     ||
    if sec3 >= 0 { mask |= 0x0004; }                                                                                 // | || [A.5] PS_M3     ||
    if sec4 >= 0 { mask |= 0x0008; }                                                                                 // | || [A.5] PS_M4     ||
    let t4 = sec1.min(sec2).min(sec3).min(sec4);                                                                     // | || [A.5] PS_T4     ||
    let validity: i8 = if mask == 0x000F && t4 >= 0 { 1 } else if mask == 0x000F { -2 } else { -1 };                 // | || [A.5] PS_VAL    ||
    let soundness: i8 = match (validity, t4) {                                                                       // | || [A.5] PS_SND    ||
        (1, 1) => 1, (1, 0) => 0, _ => -1,                                                                           // | || [A.5] PS_SNDB   ||
    };                                                                                                               // | || [A.5] PS_SNDC   ||
    let esc: u16 = if validity > 0 && t4 == 1 { 0 } else if t4 == -1 { 401 } else { 404 };                           // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_B0     ||
        (UNIT_TABLET_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                        // | || [A.5] PS_B1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_BE     ||
    UnitTabletProofSheet {                                                                                           // | || [A.5] PS_LIT    ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_L1A    ||
        sec1_verify: sec1, sec2_validate: sec2, sec3_triad: sec3, sec4_emerge: sec4,                                 // | || [A.5] PS_L1B    ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_L2     ||
    }                                                                                                              // ==| || [A.5] PS_RET    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves 100-col `.tablet` vaults stay square and catch 1-column pillar shifts.          : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pins 5 calipers, self-audit, Signal Triad, 4 `#[test]`s & 16B Proof Sheet        : || [A.6] INTERMED  ||
// ||   :   certifying `DIAG_OMNI_TABLET_0401..0404` (`0x0008`) for `tests/unit/auditors/languages/omnicode/mod.rs`.    : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Tier-2 unit mirror (`rust_audit.unit_test`, `0x0008`)          : || [A.6] ENGINE    ||
// ||   :   isolating `src/auditors/languages/omnicode/tablet/` strictly in memory (`0` disk I/O).                      : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Leaf Readiness : `unit_tablet_flight_card`, `is_unit_tablet_ready` & status.        | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors : Live Double-Rail & Tryte5 projectors + 4 safe-stop exits.          | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Leaf Seal      : `UNIT_TABLET_MODULE_ID`, `UNIT_TABLET_SEALED` (`1`) & A.5 ref.     | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate    : `can_commit_unit_tablet`, `commit_unit_tablet_verdict` (`0x0008`). | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.        | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Leaf Flight Card & Readiness Port (`main()` [OMITTED]) | Z=0 EXEC ]----------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Populates 12B `UnitTabletFlightCard` & publishes `is_unit_tablet_ready` & `unit_tablet_status`.     | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives `unit/.../omnicode/mod.rs` one O(1) readiness port for `.tablet` (`0x0008`).                  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Block 4 `unit_tablet_proof_sheet()` once (`1x`) cleanly in memory (`0` disk I/O).         | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Leaf Flight Card & Readiness Handshake ([MIN/REQ]) ]----------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Rollup & Status Port ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * Populates a 12-byte stack [`UnitTabletFlightCard`] from [`unit_tablet_proof_sheet`] (`1x`).
 *
 * # Returns
 * Zero-padding 12B flight card pairing Macro CPI- ground with Micro -SI leaf verdict.
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn unit_tablet_flight_card() -> UnitTabletFlightCard {                                                           // | || [C.1] FN_FC     ||
    let ps = unit_tablet_proof_sheet();                                                                              // | || [C.1] FC_PS     ||
    UnitTabletFlightCard {                                                                                           // | || [C.1] FC_LIT    ||
        static_asserts: 5,                                                                                           // | || [C.1] FC_SA     ||
        unit_tests: 4,                                                                                               // | || [C.1] FC_UT     ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        sections: 4,                                                                                                 // | || [C.1] FC_SEC    ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `unit::auditors::languages::omnicode::tablet` earns baton `0x0008`.
 *
 * # Returns
 * `true` strictly when [`unit_tablet_proof_sheet`] emits a non-zero baton.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_unit_tablet_ready() -> bool {                                                                              // | || [C.1] FN_RDY    ||
    unit_tablet_proof_sheet().earned_baton != 0                                                                      // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for Tier-2 isolated `.tablet` unit diagnostics.
 *
 * # Returns
 * Static readiness label suitable for Clean Water Filter Stage-2 reports.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn unit_tablet_status() -> &'static str {                                                                        // | || [C.1] FN_STS    ||
    if is_unit_tablet_ready() { "READY" } else { "UNAVAILABLE" }                                                     // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || | NOTE (Test Harness): Custom `fn main()` is intentionally [OMITTED]; `cargo test` drives Block 4 `#[test]`s.     | || [C.1] OMIT_NOTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Live Double-Rail DAR Projectors | Z=0 PROJECT ]--------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `UnitTabletFlightCard` onto 4 safe-stop T4 exits, Double-Rail labels & Tryte5 octets.      | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps 100-col `.tablet` pillar, room & W^X faults legible before Tier-3 integrated runs.            | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors reverse-walk `Closing <-- Audit <-- omnicode::tablet` onto `CLEAR/THROW/TRIP`.     | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live Projectors ([MIN/REQ]) ]----------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Reverse-Walk Rails & Projection Functions ] - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Tier-2 `.tablet` unit suite earns `0x0008`, 4 links -> Wing-7C hub open )           | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Standby rests cleanly at Tryte5 245 without faking closure )                        | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Pillar shift, room, or rail drift -> `E-OMNI-0401..0403` back to `tablet` )         | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Self-audit or layout halt -> `E-OMNI-0404` Tryte5 243 )                             | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`UnitTabletFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` label.
 *
 * # Arguments
 * - `card`: 12-byte [`UnitTabletFlightCard`] populated from Block 4 `A.5`.
 *
 * # Returns
 * One of `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or `"CLEAR:PROCEED"`.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_unit_tablet_double_rail(card: &UnitTabletFlightCard) -> &'static str {                          // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (UnitTabletStatus::Halt as i8) {                                      // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (UnitTabletStatus::Rollback as i8) {                                                  // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (UnitTabletStatus::Await as i8) {                                                     // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`UnitTabletFlightCard`] onto its Tryte5 sentinel octet (`243..=246`).
 *
 * # Arguments
 * - `card`: 12-byte [`UnitTabletFlightCard`] populated from Block 4 `A.5`.
 *
 * # Returns
 * Canonical Tryte5 octet (`243` Halt, `244` Rollback, `245` Await, or `246` Proceed).
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_unit_tablet_tryte5(card: &UnitTabletFlightCard) -> u8 {                                         // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= (UnitTabletStatus::Halt as i8) {                                      // | || [C.2] PT5_H     ||
        Tryte5Trunk::Halt.as_u8()                                                                                    // | || [C.2] PT5_HR    ||
    } else if card.micro_si == (UnitTabletStatus::Rollback as i8) {                                                  // | || [C.2] PT5_R     ||
        Tryte5Trunk::Rollback.as_u8()                                                                                // | || [C.2] PT5_RR    ||
    } else if card.micro_si == (UnitTabletStatus::Await as i8) {                                                     // | || [C.2] PT5_A     ||
        Tryte5Trunk::Await.as_u8()                                                                                   // | || [C.2] PT5_AR    ||
    } else {                                                                                                         // | || [C.2] PT5_P     ||
        Tryte5Trunk::Proceed.as_u8()                                                                               // ==| || [C.2] PT5_PR    ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Leaf Identity Seal & Earned Baton | Z=0 RECORD ]------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `UNIT_TABLET_MODULE_ID` matching Block 1 `@id` & `UNIT_TABLET_SEALED` (`1`).              | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Lets `unit/.../omnicode/mod.rs` anchor `.tablet` Stage-2 readiness at compile time (`0x0008`).      | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Leaf Identity Constant & Baton Pin ([MIN/REQ]) ]--------------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Leaf ID & Seal Baton ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated identity matching Block 1 `@id` for `unit...omnicode.tablet`.
 *
 * # Value & Invariants
 * Verified verbatim in Block 4 `A.4` Sec 3 invariants.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const UNIT_TABLET_MODULE_ID: &str =                                                                              // | || [C.3] ID_0      ||
    "omnicode.track7.validator.omnicheck.tests.unit.auditors.languages.omnicode.tablet";                             // | || [C.3] SEAL_ID   ||
/**
 * Earned compile-time verification baton certifying Tier-2 `.tablet` leaf closure (`1`).
 *
 * # Value & Invariants
 * Fixed at `1`; asserted statically by `tests/unit/auditors/languages/omnicode/mod.rs`.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const UNIT_TABLET_SEALED: u32 = 1;                                                                             // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Leaf Commit Gate & @closing_contract | Z=0 COMMIT ]------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in `const fn` (`can_commit_unit_tablet`, `commit_unit_tablet_verdict`).         | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases Tier-2 leaf bit `0x0008` ONLY when all 4 sections clear with zero padding drift.           | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_unit_tablet` checks 12B POD pins; `commit_unit_tablet_verdict` emits `Ok(0x0008)`.      | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Tier-2 Leaf Bit Emitter ([STD]) ]------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On Predicate & Atomic Tier-2 `.tablet` Gate ] - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release Tier-2 `0x0008`.
 *
 * # Arguments
 * - `card`: 12-byte [`UnitTabletFlightCard`] evaluated from Block 4 `A.5`.
 *
 * # Returns
 * `true` strictly when sealed, unpadded, and clear across all 5 asserts and 4 tests.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_unit_tablet(card: &UnitTabletFlightCard) -> bool {                                           // | || [C.4] FN_CAN    ||
    UNIT_TABLET_SEALED == 1                                                                                          // | || [C.4] CAN_SLD   ||
        && !UNIT_TABLET_MODULE_ID.is_empty()                                                                         // | || [C.4] CAN_ID    ||
        && card.static_asserts == 5                                                                                  // | || [C.4] CAN_SA    ||
        && card.unit_tests == 4                                                                                      // | || [C.4] CAN_UT    ||
        && card.sections == 4                                                                                        // | || [C.4] CAN_SEC   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (UnitTabletStatus::Await as i8)                                                          // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_unit_tablet`] before releasing Tier-2 bit `0x0008`.
 *
 * # Arguments
 * - `card`: 12-byte [`UnitTabletFlightCard`] evaluated from Block 4 `A.5`.
 *
 * # Returns
 * `Ok(UNIT_TABLET_BIT)` (`0x0008`) when isolated `.tablet` verification holds cleanly.
 *
 * # Errors
 * Returns `Err("E-OMNI-0404")` on halt or `Err("E-OMNI-0401")` on rollback.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_unit_tablet_verdict(card: &UnitTabletFlightCard) -> Result<u32, &'static str> {                  // | || [C.4] FN_CMT    ||
    if !can_commit_unit_tablet(card) {                                                                               // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (UnitTabletStatus::Halt as i8) {                                  // | || [C.4] CMT_H     ||
            return Err("E-OMNI-0404");                                                                               // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        return Err("E-OMNI-0401");                                                                                   // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(UNIT_TABLET_BIT)                                                                                            // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to DAR triage.         | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.unit_test | archetype=rust_test_suite | role=unit_test_suite               | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=test_harness | flight_card=true | readiness_probe=true | module_id=true            | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms 100-col `.tablet` vaults stay square and catch 1-column pillar shifts.        : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Feeds 12B `UnitTabletFlightCard` from Block 4 `A.5` (`1x`), projects rails       : || [C.5] INTERMED  ||
// ||   :   and Tryte5, and releases Tier-2 bit `0x0008` (`4` links) upward to `unit/.../omnicode/mod.rs`.              : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Tier-2 isolated unit leaf certifying `omnicode/tablet/`                 : || [C.5] ENGINE    ||
// ||   :   (`DIAG_OMNI_TABLET_0401..0404`) strictly in memory ahead of Wing-7C (`0x003F -> 0x0200`) rollup.            : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Tier-2 `.tablet` unit probes earn `0x0008` (`4` links); Wing-7C hub open.  : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Standby pauses calmly at Tryte5 245 without faking closure.                : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Pillar shift, room, or rail fault routes via `E-OMNI-0401..0403`.          : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Self-audit or layout halt locks closed via `E-OMNI-0404`.                  : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Matthew 7:5 (open:WEB) [C96.1[----0]]                                                    : || [C.5] 3RD_KEY   ||
// ||   :   "You hypocrite! First remove the beam out of your own eye, and then you can see clearly to remove the       : || [C.5] 3RD_TXT   ||
// ||   :    speck out of your brother's eye."                                                                          : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
