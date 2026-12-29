// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Tier-2 Unit Leaf: traditional/makefile  | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, isolated Makefile unit suite & seams.     | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Unit-Test Identity ] - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omnicheck/tests/unit/auditors/languages/traditional/makefile/mod.rs                    | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.tests.unit.auditors.languages.traditional.makefile           | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Verification Floor - Tier-2 Isolated Unit Leaf (`traditional/makefile/`, bit `0x0040`)   | || [M.2] LAYER     ||
// || | @archetype     rust_unit_test | verification_probe | std_only | zero_deps | zero_unsafe | tier_1_working        | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_unit_test ] | Option A 143+1 LF = 144 B | Rust 2024                        | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-24                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-28                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Unit Seams ([MIN/REQ]) ]------------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Track 7 Verification Floor (`unit_tests` Tier-2 `traditional::makefile` Mirror)         | || [M.4] SYSTEM    ||
// || | @role          Isolate GNU Makefile Recipe Hygiene, Class A/B Rules & `DIAG_LANG_MAKE_0601..0604`               | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Tier-2 Unit Suite)                                | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) pure in-memory Makefile boundary & DAR polarity probes (`0x0040`)                           | || [M.5] SCALE     ||
// || | @format        rust_vault_unit_test                                                                             | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 (probe) | IDEAL=4 (4-sec suite) | MAX=16B UnitMakefileProofSheet          | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests class:rust_metadata.unit_test schema_tier:standard                                  | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         tests_unit_of: src/auditors/languages/traditional/makefile/ | parent: unit/.../traditional/      | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Zero disk I/O; verifies `DIAG_LANG_MAKE_0601..0604` Tryte5 polarity & `makefile_hub_proof`.   | || [M.6] INVAR 2   ||
// || |                3. Exports `UNIT_MAKE_SEALED`, `unit_makefile_self_audit` & 16B `unit_makefile_proof_sheet`.     | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv John 4:44                                                                                      : || [Z:-1] KJV (0)  ||
// ||   :   "For Jesus himself testified, that a prophet hath no honour in his own country."                            : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Luke 14:19                                                                                     : || [Z:-1] WEB (+1) ||
// ||   :   "Another said, 'I have bought five yoke of oxen, and I must go try them out. Please have me excused.'"      : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C107.199[+00-0]] (John 4:44) | [C105.57[-+-0-]] (Luke 14:19) dual-witness anchor              : || [Z:-1] ANCHOR   ||
// ||   : @principle     Makefile recipes stay pure 7-bit ASCII with verified tab or prefix rules before execution      : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:b35165349f5f943edab929ee:bfc0aa62f8666cd442be303c8813a6df8c519713f3fab31c      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Checks Makefiles cleanly in memory without executing build targets or touching       : || [M.8] HUMAN     ||
// ||   :     workspace build artifacts.                                                                                : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Exercises `audit_makefile_content`, `makefile_hub_proof_sheet`, and all four   : || [M.8] INTERMED  ||
// ||   :     `DIAG_LANG_MAKE_*` (`0601..0604`) diagnostic codes strictly in memory (`0` disk writes).                  : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Tier-2 isolated unit mirror (`0x0040`) feeding 16B                    : || [M.8] ENGINE    ||
// ||   :     `unit_makefile_proof_sheet()` upward into `tests/unit/auditors/languages/traditional/mod.rs` (`0x07FF`).  : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.unit_test | modules=10 | tags=24 | seal=V2 | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, unit-suite ontology, and ALGO-02 witness slot locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Tier-2 Unit traditional::makefile | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Imports | O.3 Pins | O.4 Status & PODs | O.5 Model | O.6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Tier-2 Unit Makefile Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.unit_test : Tier-2 isolated unit mirror for `auditors::languages::traditional::makefile`| || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Suite Rustdoc & Allow: Closed `/*! ... */` docs + `#![allow(dead_code)]`.                  | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Zero-Dep Firewall    : Strictly `crate::common`, `traditional::makefile` & `error`.        | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Leaf Pins & Bit      : Rev 5, leaf bit `0x0040`, 4 `DIAG_LANG_MAKE_*` links.               | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Status & Proof PODs  : `UnitMakefileStatus`, 12B `UnitMakefileFlightCard` & 16B ProofSheet.| || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Leaf Multi-Line Rustdoc & Dead-Code Allowance | Z=0 THRESHOLD ]----------------------------------------+ || [O.1] SUITE_DOC ||
// || | DOC: WHAT - Documents Tier-2 isolated unit testing for `auditors::languages::traditional::makefile` (`0x0040`). | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Isolates GNU Makefile recipe hygiene, ASCII & 5-Block checks strictly in RAM (`0` disk I/O).        | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed `/*! ... */` multi-line docs + `#![allow(dead_code)]` cleanly inside `O.1.1`.                | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Documentation & Allow Latch ([MIN/REQ]) ]---------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Unit Makefile Leaf Header & Covered Diagnostic Codes ] - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Tier-2 isolated unit suite mirroring `omnicheck::auditors::languages::traditional::makefile`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0601 | Tryte5 244/0xF4 Rollback      | -1:ROLLBACK]`: `DIAG_LANG_MAKE_RECIPE_OR_TAB`.
 * - `[E-LANG-0602 | 251/0xFB TrapParityCrc | -1:ROLLBACK]`: `DIAG_LANG_MAKE_CLASS_OR_FORWARD`.
 * - `[E-LANG-0603 | Tryte5 244/0xF4 Rollback      | -1:ROLLBACK]`: `DIAG_LANG_MAKE_PHONY_OR_SHELL`.
 * - `[E-LANG-0604 | 243/0xF3 Halt | NULL:HALT]`: `DIAG_LANG_MAKE_SELF_AUDIT_HALT`.
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
#![allow(dead_code)]                                                                                               // ==| || [PIN] ALLOW_DC  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-Dep Workbench & Makefile Auditor Import Firewall | Z=0 FIREWALL ]---------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits `Path`, `crate::common`, `traditional::makefile`, `DIAG_LANG_MAKE_*` & `CheckReport`.        | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Tier-2 unit probes strictly external to the crate with zero private access or disk writes.    | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports confined to `O.2.1` with zero leakage into Blocks 3, 4, or 5.                | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Workbench & `traditional::makefile` Public Bindings ([MIN/REQ]) ]---------------------------------- | || [O.2.1] TARGET  ||
// || | - - [ Group O.2.1.a: Assertion Helpers, Makefile Auditor API & Diagnostic Presets ] - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PTH   ||
use crate::common::{assert_proof_released, assert_tryte5_polarity};                                                  // | || [O.2] USE_CM    ||
use omnicheck::auditors::languages::traditional::makefile::{                                                         // | || [O.2] USE_L0    ||
    MAKEFILE_AUDITOR_ID, MAKEFILE_FULL_MASK, MAKEFILE_SEALED, audit_makefile_content,                                // | || [O.2] USE_L1    ||
    is_makefile_auditor_ready, makefile_hub_proof_sheet, makefile_hub_self_audit,                                    // | || [O.2] USE_L2    ||
};                                                                                                                   // | || [O.2] USE_LE    ||
use omnicheck::error::{                                                                                              // | || [O.2] USE_E0    ||
    DIAG_LANG_MAKE_CLASS_OR_FORWARD, DIAG_LANG_MAKE_PHONY_OR_SHELL, DIAG_LANG_MAKE_RECIPE_OR_TAB,                    // | || [O.2] USE_E1    ||
    DIAG_LANG_MAKE_SELF_AUDIT_HALT, Tryte5Trunk,                                                                     // | || [O.2] USE_E2    ||
};                                                                                                                   // | || [O.2] USE_EE    ||
use omnicheck::{CheckReport, T4Verdict};                                                                           // ==| || [O.2] USE_CR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Tier-2 Unit Leaf Pins & Bitmask | Z=0 PINS ]-------------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, unit bit `0x0040` & 4 `DIAG_LANG_MAKE_*` diagnostic links.                             | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Aligns `unit/.../traditional/makefile/mod.rs` 1:1 with `unit/.../traditional/mod.rs` (`0x07FF`).    | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified statically in Block 4 `A.1` const assertions before runtime tests execute.                 | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Unit Bit & Diagnostic Link Quota ([MIN/REQ]) ]------------------------------------------- | || [O.3.1] VECTORS ||
// || | - - [ Group O.3.1.a: Tier-2 Unit Makefile Leaf Constants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Tier-2 isolated unit `traditional::makefile` ABI revision pin (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed at `5`; verified statically in Block 4 `A.1`.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const UNIT_MAKEFILE_REV: u32 = 5;                                                                              // ==| || [PIN] REV=5     ||
/**
 * Convergence bit owned by `tests::unit::auditors::languages::traditional::makefile` (`0x0040`).
 *
 * # Value & Invariants
 * Disjoint power-of-two bit rolled upward by `tests/unit/auditors/languages/traditional/mod.rs`.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const UNIT_MAKEFILE_BIT: u32 = 0x0040;                                                                         // ==| || [PIN] BIT=0040  ||
/**
 * Count of distinct `DIAG_LANG_MAKE_*` presets verified by this unit leaf (`4`).
 *
 * # Value & Invariants
 * Covers `DIAG_LANG_MAKE_RECIPE_OR_TAB` through `DIAG_LANG_MAKE_SELF_AUDIT_HALT`.
 */                                                                                                                  // | || [O.3] DOC_LNK   ||
pub const UNIT_MAKEFILE_LINK_COUNT: u16 = 4;                                                                       // ==| || [PIN] LNK=4     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Unit Status, 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]-----------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `UnitMakefileStatus`, 12B `UnitMakefileFlightCard` & 16B `UnitMakefileProofSheet` PODs.     | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees uniform stack-only C-ABI telemetry across every Tier-2 Wing-7B unit mirror.              | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(i8)]` enum + `#[repr(C)]` zero-padding PODs pinned statically in Block 4 `A.1`.             | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Unit Status Enum & Proof PODs ([STD]) ]------------------------------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: UnitMakefileStatus, 12B Flight Card & 16B Proof Sheet ] - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 outcome for `tests::unit::auditors::languages::traditional::makefile` (`+1..-2`).
 *
 * # Variants
 * - `Proceed` (`+1`), `Await` (`0`), `Rollback` (`-1`), and `Halt` (`-2`).
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum UnitMakefileStatus {                                                                                        // | || [O.4] ST_DEF    ||
    /** All 4 isolated Makefile unit checks cleared (`+1:PROCEED`). */                                               // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Unit mirror resting cleanly at standby (`0:AWAIT`). */                                                       // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** Recipe, ASCII, or 5-Block boundary drifted (`-1:ROLLBACK`). */                                               // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Self-audit or compile-time seal invariant tripped (`NULL:HALT`). */                                          // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Tier-2 Unit Makefile Flight Card POD.
 *
 * # Fields
 * - `static_asserts`, `unit_tests`, `macro_cpi`, `micro_si`, `sections`, `reserved`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct UnitMakefileFlightCard {                                                                                  // | || [O.4] FC_DEF    ||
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
 * Fixed 16-byte `#[repr(C)]` zero-padding Tier-2 Unit Makefile Proof Sheet POD.
 *
 * # Fields
 * - `earned_baton`, `criteria_mask`, `escalation_code` (`0601..0604`), `sec1..sec4`, `validity`,
 *   `soundness`, `t4_verdict`, and `reserved` (`0`).
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct UnitMakefileProofSheet {                                                                                  // | || [O.4] PS_DEF    ||
    /** Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`). */                                     // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold). */                               // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else DAR subcode (`601..=604`). */                                                          // | || [O.4] PS_F3     ||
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
// ||   : For Everyday Builders: Confirms Makefiles stay clean 7-bit ASCII without running build recipes.               : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Pins `UNIT_MAKEFILE_BIT = 0x0040`, `DIAG_LANG_MAKE_0601..0604` & 12B/16B PODs    : || [O.5] INTERMED  ||
// ||   :   ahead of Block 3 isolated boundary probes for `tests/unit/auditors/languages/traditional/mod.rs`.           : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Tier-2 unit mirror (`0x0040`) isolating `traditional/makefile/`: || [O.5] ENGINE    ||
// ||   :   strictly in memory before Wing-7B (`0x07FF -> 0x0100`) and umbrella (`0x0300`) baton rollup.                : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.unit_test | zero_deps=true | zero_unsafe=true | repr_c=true                : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Isolated traditional::makefile Probes     | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Nominal | [B.2] Faults | [B.3] Oracle | [B.4] WHY/Gate                       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] rust_body.unit_test : Pure in-memory isolated unit probes for `traditional::makefile`.                | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Nominal Probes   : `probe_clean_unit_makefile` verifying clean 5-Block `Makefile`.           | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Fault Vectors    : `probe_fault_unit_makefile` rejecting non-ASCII & missing blocks.         | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Status Evaluator : `eval_unit_makefile_status` classifying isolated Makefile unit health.    | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY : Strict zero-`#[test]` Body boundary + `@body_contract`.                   | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Clean 5-Block Makefile Unit Probe | Z=0 FIXTURES ]--------------------------------------------+ || [B.1] FIXTURES  ||
// || | DOC: WHAT - Verifies clean 5-Block `Makefile` (`.RECIPEPREFIX`, `.ONESHELL`, `.PHONY`) passes cleanly.          | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Isolates valid 5-Block Makefile grammar & exact `MAKEFILE_AUDITOR_ID` strictly in RAM (`0` I/O).    | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates sample Makefile payload via `audit_makefile_content` cleanly inside `B.1.1`.              | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Isolated Nominal Makefile Unit Helper ([MIN/REQ]) ]------------------------------------------------ | || [B.1.1] NOM_FNS ||
// || | - - [ Group B.1.1.a: Valid 5-Block Makefile Verification ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Evaluates a clean 5-Block `Makefile` declaring `.RECIPEPREFIX`, `.ONESHELL:`, and `.PHONY`
 * strictly in memory via `audit_makefile_content`.
 *
 * # Returns
 * `true` when `MAKEFILE_AUDITOR_ID` matches and the sample passes with `+1:PROCEED` (`0` errs).
 *
 * # Panics & Invariants
 * Pure in-memory unit probe (`0` disk I/O); never panics.
 */                                                                                                                  // | || [B.1] DOC_CLN   ||
#[must_use]                                                                                                          // | || [B.1] MU_CLN    ||
pub fn probe_clean_unit_makefile() -> bool {                                                                         // | || [B.1] FN_CLN    ||
    let raw = concat!(                                                                                               // | || [B.1] CL_S0     ||
        "# BLOCK 1: METADATA\n# @file Makefile\n",                                                                   // | || [B.1] CL_S1     ||
        "# BLOCK 2: OPENING\n.RECIPEPREFIX := >\n.ONESHELL:\n",                                                      // | || [B.1] CL_S1B    ||
        "# BLOCK 3: BODY\n.PHONY: help makefile-audit makefile-ready\nhelp:\n> @echo ok\n",                          // | || [B.1] CL_S2     ||
        "# BLOCK 4: AUDIT\nmakefile-audit:\n> @echo audit\n",                                                        // | || [B.1] CL_S3     ||
        "# BLOCK 5: CLOSING\nmakefile-ready:\n> @echo ready\n",                                                      // | || [B.1] CL_S3B    ||
    );                                                                                                               // | || [B.1] CL_SE     ||
    let mut rep = CheckReport::default();                                                                            // | || [B.1] CL_RP     ||
    audit_makefile_content(Path::new("Makefile"), raw.as_bytes(), &mut rep);                                         // | || [B.1] CL_AU     ||
    MAKEFILE_AUDITOR_ID == "omnicode.track7.validator.omnicheck.auditors.makefile"                                   // | || [B.1] CL_OK0    ||
        && rep.verdict() == T4Verdict::Proceed && rep.error_count() == 0                                           // ==| || [B.1] CL_OK1    ||
}                                                                                                                    // | || [B.1] FN_CLNE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Adversarial Non-ASCII & Missing-Block Makefile Probe | Z=0 FAULT_VECTORS ]------------------+ || [B.2] FAULTS    ||
// || | DOC: WHAT - Probes non-ASCII em-dash + missing 5-Block markers (`all:\n\t@echo \xE2\x80\x94`) in memory.        | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms `traditional::makefile` rejects non-ASCII bytes and structural drift fail-closed.          | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Static fault payload evaluated via `audit_makefile_content` cleanly inside `B.2.1`.                 | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Isolated Adversarial Makefile Boundary Vector ([MIN/REQ]) ]---------------------------------------- | || [B.2.1] FAULT_FN||
// || | - - [ Group B.2.1.a: Non-ASCII & Structural Rejection Probe ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * Evaluates a non-ASCII, blockless `Makefile` snippet strictly in memory via
 * `audit_makefile_content`.
 *
 * # Returns
 * `true` strictly when the malformed Makefile triggers `-1:ROLLBACK`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0601 | Tryte5 244/0xF4 Rollback      | -1:ROLLBACK]`: `DIAG_LANG_MAKE_RECIPE_OR_TAB`.
 * - `[E-LANG-0602 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: `DIAG_LANG_MAKE_PHONY_OR_SHELL`.
 */                                                                                                                  // | || [B.2] DOC_FLT   ||
#[must_use]                                                                                                          // | || [B.2] MU_FLT    ||
pub fn probe_fault_unit_makefile() -> bool {                                                                         // | || [B.2] FN_FLT    ||
    let mut rep = CheckReport::default();                                                                            // | || [B.2] FL_RP     ||
    audit_makefile_content(Path::new("Makefile"), b"all:\n\t@echo \xE2\x80\x94\n", &mut rep);                        // | || [B.2] FL_AU     ||
    rep.verdict() == T4Verdict::Rollback                                                                           // ==| || [B.2] FL_OK     ||
}                                                                                                                    // | || [B.2] FN_FLTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Isolated Unit Makefile Status Evaluator | Z=0 ORACLE ]----------------------------------------+ || [B.3] ORACLE    ||
// || | DOC: WHAT - Evaluates nominal + fault probes + `makefile_hub_proof_sheet(MAKEFILE_FULL_MASK)` into status.      | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Provides one pure deterministic oracle consumed by Block 4 `A.3`/`A.5` Proof Sheet synthesis.       | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Checks `MAKEFILE_SEALED`, `is_makefile_auditor_ready()`, `makefile_hub_proof_sheet` & probes.       | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Isolated Makefile Unit T4 Status Selector ([MIN/REQ]) ]-------------------------------------------- | || [B.3.1] ORACLE_F||
// || | - - [ Group B.3.1.a: `eval_unit_makefile_status` Deterministic Evaluator ] - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Classifies live isolated `traditional::makefile` unit checks into [`UnitMakefileStatus`].
 *
 * # Returns
 * `Proceed` when `makefile_hub_proof_sheet`, nominal, and fault probes clear; `Rollback` on drift;
 * `Halt` when crate self-audit or seal fails.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub fn eval_unit_makefile_status() -> UnitMakefileStatus {                                                           // | || [B.3] FN_EV     ||
    if MAKEFILE_SEALED != 1 || makefile_hub_self_audit().is_err() || !is_makefile_auditor_ready() {                  // | || [B.3] EV_H      ||
        return UnitMakefileStatus::Halt;                                                                             // | || [B.3] EV_HR     ||
    }                                                                                                                // | || [B.3] EV_HE     ||
    let ps = makefile_hub_proof_sheet(MAKEFILE_FULL_MASK);                                                           // | || [B.3] EV_PS     ||
    if ps.earned_baton == 0 || ps.validity != 1 || MAKEFILE_FULL_MASK != 0x07 {                                      // | || [B.3] EV_PCHK   ||
        return UnitMakefileStatus::Halt;                                                                             // | || [B.3] EV_PR     ||
    }                                                                                                                // | || [B.3] EV_PE     ||
    if probe_clean_unit_makefile() && probe_fault_unit_makefile() {                                                  // | || [B.3] EV_OK     ||
        UnitMakefileStatus::Proceed                                                                                // ==| || [B.3] EV_PRO    ||
    } else {                                                                                                         // | || [B.3] EV_EL     ||
        UnitMakefileStatus::Rollback                                                                                 // | || [B.3] EV_RB     ||
    }                                                                                                                // | || [B.3] EV_END    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Confirms Makefiles stay clean 7-bit ASCII without running build recipes.               : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Isolates `probe_clean_unit_makefile`, `probe_fault_unit_makefile`, and           : || [B.4] INTERMED  ||
// ||   :   `eval_unit_makefile_status` in Block 3 with zero `#[test]` attributes and zero filesystem I/O.              : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Pure in-memory Tier-2 unit mirror (`rust_body.unit_test`, `0x0040`)     : || [B.4] ENGINE    ||
// ||   :   feeding Block 4 `unit_makefile_proof_sheet()` and Wing-7B (`0x07FF -> 0x0100`) convergence.                 : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.unit_test | archetype=verification_probe | subsystems=3 | zero_deps=true       : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                         : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=3                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Unit traditional::make  | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Tier-2 Unit Makefile 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]--------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.unit_test : Tier-2 isolated `traditional::makefile` QA, Signal Triad, 4 `#[test]`s & Proof.| || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 5 compile-time calipers pinning Rev 5, `0x0040`, 4 links & 12B/16B PODs.     | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `unit_makefile_self_audit` verifying `makefile_hub_self_audit` & codes.      | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `unit_makefile_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP`.         | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Tests  : 4 isolated `#[test]`s proving clean 5-Block Make, non-ASCII, 0601..0604 & PS.| || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable 1x `unit_makefile_proof_sheet` synthesizer (`0x0040`).            | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`domain=tests`, `unit_tests=4`).       | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED (`0x0040`) | 0:AWAIT | -1:ROLLBACK (`0601..0603`) | NULL:HALT (`0604`).                | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (5 Compile-Time Unit Calipers) | Z=0 CALIBERS ]-----------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 5 compile-time calipers for Rev 5, bit `0x0040`, 4 links & 12B/16B POD layouts.               | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Fails compilation immediately if unit bit, link quota, or POD C-ABI layout drifts.                  | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Zero-cost compile-time const assertions evaluated by `rustc` before any unit test executes.         | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Bit, Link Quota, Crate Seal & POD Layout Calipers ([MIN/REQ]) ]----------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Five Compile-Time Tier-2 Unit Makefile Invariants ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(                                                                                               // | || [A.1] REV_0     ||
    UNIT_MAKEFILE_REV == 5 && UNIT_MAKEFILE_BIT == 0x0040 && UNIT_MAKEFILE_LINK_COUNT == 4                           // | || [A.1] REV_1     ||
);                                                                                                                 // ==| || [A.1] REV_PIN   ||
const _: () = assert!(                                                                                               // | || [A.1] BIT_PIN   ||
    UNIT_MAKEFILE_BIT.count_ones() == 1 && MAKEFILE_SEALED == 1 && MAKEFILE_FULL_MASK == 0x07,                       // | || [A.1] BIT_PINB  ||
);                                                                                                                 // ==| || [A.1] BIT_PINC  ||
const _: () = assert!(std::mem::size_of::<UnitMakefileFlightCard>() == 12);                                        // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(std::mem::size_of::<UnitMakefileProofSheet>() == 16);                                        // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (UnitMakefileStatus::Proceed as i8) == 1 && (UnitMakefileStatus::Await as i8) == 0                               // | || [A.1] T4_POS    ||
        && (UnitMakefileStatus::Rollback as i8) == -1 && (UnitMakefileStatus::Halt as i8) == -2                      // | || [A.1] T4_NEG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Isolated Unit Makefile Self-Audit) | Z=0 RUNTIME PROBE ]------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Verifies `makefile_hub_self_audit()`, non-empty `MAKEFILE_AUDITOR_ID` & `DIAG_LANG_MAKE_*`.         | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures Tier-2 unit suite rejects broken crate invariants or malformed diagnostic codes early.      | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive in-memory check returning `Result<(), &'static str>` cleanly.                       | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive Unit Makefile Self-Audit ([MIN/REQ]) ]--------------------------------------------- | || [A.2.1] PROBE   ||
// || | - - [ Group A.2.1.a: `makefile_hub_self_audit()` & 4-Code Diagnostic Check ] - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Runs non-destructive self-audit verifying `makefile_hub_self_audit()` and
 * `DIAG_LANG_MAKE_0601..0604`.
 *
 * # Returns
 * `Ok(())` when crate self-audit, auditor ID, and all 4 diagnostic presets hold cleanly.
 *
 * # Errors
 * Returns `Err("E-LANG-0604")` when any invariant fails.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn unit_makefile_self_audit() -> Result<(), &'static str> {                                                      // | || [A.2] SELF      ||
    if MAKEFILE_AUDITOR_ID.is_empty() || makefile_hub_self_audit().is_err() {                                        // | || [A.2] SA_CR     ||
        return Err("E-LANG-0604");                                                                                   // | || [A.2] SA_CRE    ||
    }                                                                                                                // | || [A.2] SA_CREE   ||
    let codes_ok = DIAG_LANG_MAKE_RECIPE_OR_TAB.is_valid()                                                           // | || [A.2] SA_C0     ||
        && DIAG_LANG_MAKE_PHONY_OR_SHELL.is_valid()                                                                  // | || [A.2] SA_C0B    ||
        && DIAG_LANG_MAKE_CLASS_OR_FORWARD.is_valid() && DIAG_LANG_MAKE_SELF_AUDIT_HALT.is_valid();                  // | || [A.2] SA_C1     ||
    if !codes_ok || UNIT_MAKEFILE_MODULE_ID.is_empty() || UNIT_MAKEFILE_SEALED != 1 {                                // | || [A.2] SA_CHK    ||
        return Err("E-LANG-0604");                                                                                   // | || [A.2] SA_ERR    ||
    }                                                                                                                // | || [A.2] SA_END    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] SELF_END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | Z=0 TRIAD ]------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `unit_makefile_triad_gate` pairing `unit_makefile_self_audit()` with oracle status.            | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Separates Macro CPI- self-audit ground from Micro -SI Makefile boundary checks cleanly.             | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Short-circuits to `UnitMakefileStatus::Halt` on self-audit fail, else returns live oracle status.   | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] GATE    ||
// || | - - [ Group A.3.1.a: `unit_makefile_triad_gate` & 4-Signal Quad Map ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
/**
 * Evaluates the live Signal Triad gate for `unit::auditors::languages::traditional::makefile`.
 *
 * # Returns
 * [`UnitMakefileStatus::Halt`] when self-audit fails, else live [`eval_unit_makefile_status()`].
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] TG_MU     ||
pub fn unit_makefile_triad_gate() -> UnitMakefileStatus {                                                            // | || [A.3] TRIAD_FN  ||
    if unit_makefile_self_audit().is_err() {                                                                         // | || [A.3] GATE_WIRE ||
        return UnitMakefileStatus::Halt;                                                                             // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    eval_unit_makefile_status()                                                                                    // ==| || [A.3] EVAL_RET  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Unit Leaf Signal Semantics                          | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_bit40@R20 | A.2=make_audit@R10 | A.3=triad_gate@R15 | A.4=four_sec_tests@R5                  | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Live Four-Section Isolated Unit Tests | Z=0 UNIT_TESTS ]--------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Executes 4 canonical Tier-2 `#[test]` cases preserving legacy Makefile checks & `0601..0604`.       | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Isolates 5-Block Makefile framing, non-ASCII rejection & exact auditor ID strictly in RAM.          | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Executed via `cargo test --test unit_tests auditors::languages::traditional::makefile::` cleanly.   | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Tier-2 Isolated Unit Test Cases ([STD]) ]--------------------------------------------- | || [A.4.1] UNIT_FNS||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[test]                                                                                                              // | || [A.4] T1_ATTR   ||
fn test_unit_makefile_sec1_always_pass_clean_5block_makefile() {                                                     // | || [A.4] SEC1_PASS ||
    let raw = concat!(                                                                                               // | || [A.4] T1_S0     ||
        "# BLOCK 1: METADATA\n# @file Makefile\n",                                                                   // | || [A.4] T1_S1     ||
        "# BLOCK 2: OPENING\n.RECIPEPREFIX := >\n.ONESHELL:\n",                                                      // | || [A.4] T1_S1B    ||
        "# BLOCK 3: BODY\n.PHONY: help makefile-audit makefile-ready\nhelp:\n> @echo ok\n",                          // | || [A.4] T1_S2     ||
        "# BLOCK 4: AUDIT\nmakefile-audit:\n> @echo audit\n",                                                        // | || [A.4] T1_S3     ||
        "# BLOCK 5: CLOSING\nmakefile-ready:\n> @echo ready\n",                                                      // | || [A.4] T1_S3B    ||
    );                                                                                                               // | || [A.4] T1_SE     ||
    let mut rep = CheckReport::default();                                                                            // | || [A.4] T1_RP     ||
    audit_makefile_content(Path::new("Makefile"), raw.as_bytes(), &mut rep);                                         // | || [A.4] T1_AU     ||
    assert_eq!(rep.verdict(), T4Verdict::Proceed, "issues: {:?}", rep.issues);                                       // | || [A.4] T1_VR     ||
    assert!(probe_clean_unit_makefile());                                                                            // | || [A.4] T1_CLN    ||
}                                                                                                                    // | || [A.4] T1_END    ||
#[test]                                                                                                              // | || [A.4] T2_ATTR   ||
fn test_unit_makefile_sec2_never_fail_rejects_non_ascii_and_missing_blocks() {                                       // | || [A.4] SEC2_FAIL ||
    let mut rep = CheckReport::default();                                                                            // | || [A.4] T2_RP     ||
    audit_makefile_content(Path::new("Makefile"), b"all:\n\t@echo \xE2\x80\x94\n", &mut rep);                        // | || [A.4] T2_AU     ||
    assert_eq!(rep.verdict(), T4Verdict::Rollback);                                                                  // | || [A.4] T2_RB     ||
    assert!(probe_fault_unit_makefile());                                                                            // | || [A.4] T2_FLT    ||
}                                                                                                                    // | || [A.4] T2_END    ||
#[test]                                                                                                              // | || [A.4] T3_ATTR   ||
fn test_unit_makefile_sec3_invariants_auditor_id() {                                                                 // | || [A.4] SEC3_INV  ||
    assert_eq!(MAKEFILE_AUDITOR_ID, "omnicode.track7.validator.omnicheck.auditors.makefile");                        // | || [A.4] T3_AID    ||
    assert_tryte5_polarity(DIAG_LANG_MAKE_RECIPE_OR_TAB, Tryte5Trunk::Rollback, -1, "0601");                         // | || [A.4] T3_C1     ||
    assert_tryte5_polarity(DIAG_LANG_MAKE_CLASS_OR_FORWARD, Tryte5Trunk::TrapParityCrc, -1, "0602");                 // | || [A.4] T3_C2     ||
    assert_tryte5_polarity(DIAG_LANG_MAKE_PHONY_OR_SHELL, Tryte5Trunk::Rollback, -1, "0603");                        // | || [A.4] T3_C3     ||
    assert_tryte5_polarity(DIAG_LANG_MAKE_SELF_AUDIT_HALT, Tryte5Trunk::Halt, -2, "0604");                           // | || [A.4] T3_C4     ||
    let expected = concat!(                                                                                          // | || [A.4] T3_ID0    ||
        "omnicode.track7.validator.omnicheck.tests.unit.",                                                           // | || [A.4] T3_ID1    ||
        "auditors.languages.traditional.makefile",                                                                   // | || [A.4] T3_ID2    ||
    );                                                                                                               // | || [A.4] T3_IDE    ||
    assert_eq!(UNIT_MAKEFILE_MODULE_ID, expected);                                                                   // | || [A.4] T3_ID     ||
}                                                                                                                    // | || [A.4] T3_END    ||
#[test]                                                                                                              // | || [A.4] T4_ATTR   ||
fn test_unit_makefile_sec4_emergence_readiness() {                                                                   // | || [A.4] SEC4_EMER ||
    let ps = unit_makefile_proof_sheet();                                                                            // | || [A.4] T4_PS     ||
    let card = unit_makefile_flight_card();                                                                          // | || [A.4] T4_FC     ||
    assert_proof_released(ps.earned_baton, ps.validity, ps.t4_verdict, "unit_makefile_ps");                          // | || [A.4] T4_PR     ||
    assert_eq!(ps.criteria_mask, 0x000F);                                                                            // | || [A.4] T4_CM     ||
    assert_eq!(unit_makefile_triad_gate(), UnitMakefileStatus::Proceed);                                             // | || [A.4] T4_TG     ||
    assert_eq!(project_unit_makefile_double_rail(&card), "CLEAR:PROCEED");                                           // | || [A.4] T4_DR     ||
    assert_eq!(commit_unit_makefile_verdict(&card), Ok(UNIT_MAKEFILE_BIT));                                          // | || [A.4] T4_CMT    ||
    assert!(unit_makefile_self_audit().is_ok() && is_makefile_auditor_ready());                                      // | || [A.4] T4_UP     ||
    assert!(is_unit_makefile_ready() && unit_makefile_status() == "READY");                                          // | || [A.4] T4_RDY    ||
}                                                                                                                    // | || [A.4] T4_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Tier-2 Unit Makefile Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `UnitMakefileProofSheet` evaluating Sec 1..Sec 4 once (`1x`) + `0x0040` relay.      | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Hands `unit/.../traditional/mod.rs` one verified 16B POD without re-running probes per caller.      | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `C.1` (`unit_makefile_flight_card`) & `C.4` commit gate cleanly.             | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Unit Makefile Proof Sheet Synthesizer ([STD]) ]-------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `unit_makefile_proof_sheet` & Baton Interlock ] - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates Tier-2 `unit::auditors::languages::traditional::makefile` criteria once (`1x`) into
 * [`UnitMakefileProofSheet`].
 *
 * # Returns
 * Fixed 16-byte [`UnitMakefileProofSheet`] releasing `UNIT_MAKEFILE_BIT` (`0x0040`).
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn unit_makefile_proof_sheet() -> UnitMakefileProofSheet {                                                       // | || [A.5] FN_PS     ||
    let sec1: i8 = if UNIT_MAKEFILE_REV == 5 && MAKEFILE_SEALED == 1 { 1 } else { -2 };                              // | || [A.5] PS_S1     ||
    let sec2: i8 = if unit_makefile_self_audit().is_ok() { 1 } else { -2 };                                          // | || [A.5] PS_S2     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 {                                                                         // | || [A.5] PS_S3A    ||
        eval_unit_makefile_status() as i8                                                                            // | || [A.5] PS_S3B    ||
    } else {                                                                                                         // | || [A.5] PS_S3C    ||
        UnitMakefileStatus::Halt as i8                                                                               // | || [A.5] PS_S3D    ||
    };                                                                                                               // | || [A.5] PS_S3     ||
    let sec4: i8 = if sec1 > 0 && sec2 > 0 && sec3 >= 0 && UNIT_MAKEFILE_SEALED == 1 {                               // | || [A.5] PS_S4     ||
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
    let esc: u16 = if validity > 0 && t4 == 1 { 0 } else if t4 == -1 { 601 } else { 604 };                           // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_B0     ||
        (UNIT_MAKEFILE_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                      // | || [A.5] PS_B1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_BE     ||
    UnitMakefileProofSheet {                                                                                         // | || [A.5] PS_LIT    ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_L1A    ||
        sec1_verify: sec1, sec2_validate: sec2, sec3_triad: sec3, sec4_emerge: sec4,                                 // | || [A.5] PS_L1B    ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_L2     ||
    }                                                                                                              // ==| || [A.5] PS_RET    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves Makefiles stay clean 7-bit ASCII without running build recipes.                 : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pins 5 calipers, self-audit, Signal Triad, 4 `#[test]`s & 16B Proof Sheet        : || [A.6] INTERMED  ||
// ||   :   certifying `DIAG_LANG_MAKE_0601..0604` (`0x0040`) for `tests/unit/auditors/languages/traditional/mod.rs`.   : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Tier-2 unit mirror (`rust_audit.unit_test`, `0x0040`)          : || [A.6] ENGINE    ||
// ||   :   isolating `src/auditors/languages/traditional/makefile/` strictly in memory (`0` disk I/O).                 : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Leaf Readiness : `unit_makefile_flight_card`, `is_unit_makefile_ready` & status.    | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors : Live Double-Rail & Tryte5 projectors + 4 safe-stop exits.          | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Leaf Seal      : `UNIT_MAKEFILE_MODULE_ID`, `UNIT_MAKEFILE_SEALED` (`1`) & ref.     | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate    : `can_commit_unit_makefile`, `commit_unit_makefile_verdict`.        | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.        | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Leaf Flight Card & Readiness Port (`main()` [OMITTED]) | Z=0 EXEC ]----------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Populates 12B `UnitMakefileFlightCard` & publishes `is_unit_makefile_ready` & status.               | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives `unit/.../traditional/mod.rs` one O(1) readiness port for Makefile (`0x0040`).                | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Block 4 `unit_makefile_proof_sheet()` once (`1x`) cleanly in memory (`0` disk I/O).       | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Leaf Flight Card & Readiness Handshake ([MIN/REQ]) ]----------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Rollup & Status Port ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * Populates a 12-byte stack [`UnitMakefileFlightCard`] from [`unit_makefile_proof_sheet`] (`1x`).
 *
 * # Returns
 * Zero-padding 12B flight card pairing Macro CPI- ground with Micro -SI leaf verdict.
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn unit_makefile_flight_card() -> UnitMakefileFlightCard {                                                       // | || [C.1] FN_FC     ||
    let ps = unit_makefile_proof_sheet();                                                                            // | || [C.1] FC_PS     ||
    UnitMakefileFlightCard {                                                                                         // | || [C.1] FC_LIT    ||
        static_asserts: 5,                                                                                           // | || [C.1] FC_SA     ||
        unit_tests: 4,                                                                                               // | || [C.1] FC_UT     ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        sections: 4,                                                                                                 // | || [C.1] FC_SEC    ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `unit::auditors::languages::traditional::makefile` earns baton `0x0040`.
 *
 * # Returns
 * `true` strictly when [`unit_makefile_proof_sheet`] emits a non-zero baton.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_unit_makefile_ready() -> bool {                                                                            // | || [C.1] FN_RDY    ||
    unit_makefile_proof_sheet().earned_baton != 0                                                                    // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for Tier-2 isolated Makefile unit diagnostics.
 *
 * # Returns
 * Static readiness label suitable for Clean Water Filter Stage-2 reports.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn unit_makefile_status() -> &'static str {                                                                      // | || [C.1] FN_STS    ||
    if is_unit_makefile_ready() { "READY" } else { "UNAVAILABLE" }                                                   // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || | NOTE (Test Harness): Custom `fn main()` is intentionally [OMITTED]; `cargo test` drives Block 4 `#[test]`s.     | || [C.1] OMIT_NOTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Live Double-Rail DAR Projectors | Z=0 PROJECT ]--------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `UnitMakefileFlightCard` onto 4 safe-stop T4 exits, Double-Rail labels & Tryte5 octets.    | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps 7-bit ASCII & recipe-prefix Makefile faults legible before Tier-3 integrated runs.            | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors reverse-walk `Closing <-- Audit <-- traditional::makefile` onto labels.            | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live Projectors ([MIN/REQ]) ]----------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Reverse-Walk Rails & Projection Functions ] - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Tier-2 Makefile unit suite earns `0x0040`, 4 links -> Wing-7B hub open )            | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Standby rests cleanly at Tryte5 245 without faking closure )                        | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Non-ASCII or recipe/block drift -> `E-LANG-0601..0603` back to `makefile` )         | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Self-audit or layout halt -> `E-LANG-0604` Tryte5 243 )                             | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`UnitMakefileFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` label.
 *
 * # Arguments
 * - `card`: 12-byte [`UnitMakefileFlightCard`] populated from Block 4 `A.5`.
 *
 * # Returns
 * One of `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or `"CLEAR:PROCEED"`.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_unit_makefile_double_rail(card: &UnitMakefileFlightCard) -> &'static str {                      // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (UnitMakefileStatus::Halt as i8) {                                    // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (UnitMakefileStatus::Rollback as i8) {                                                // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (UnitMakefileStatus::Await as i8) {                                                   // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`UnitMakefileFlightCard`] onto its Tryte5 sentinel octet (`243..=246`).
 *
 * # Arguments
 * - `card`: 12-byte [`UnitMakefileFlightCard`] populated from Block 4 `A.5`.
 *
 * # Returns
 * Canonical Tryte5 octet (`243` Halt, `244` Rollback, `245` Await, or `246` Proceed).
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_unit_makefile_tryte5(card: &UnitMakefileFlightCard) -> u8 {                                     // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= (UnitMakefileStatus::Halt as i8) {                                    // | || [C.2] PT5_H     ||
        Tryte5Trunk::Halt.as_u8()                                                                                    // | || [C.2] PT5_HR    ||
    } else if card.micro_si == (UnitMakefileStatus::Rollback as i8) {                                                // | || [C.2] PT5_R     ||
        Tryte5Trunk::Rollback.as_u8()                                                                                // | || [C.2] PT5_RR    ||
    } else if card.micro_si == (UnitMakefileStatus::Await as i8) {                                                   // | || [C.2] PT5_A     ||
        Tryte5Trunk::Await.as_u8()                                                                                   // | || [C.2] PT5_AR    ||
    } else {                                                                                                         // | || [C.2] PT5_P     ||
        Tryte5Trunk::Proceed.as_u8()                                                                               // ==| || [C.2] PT5_PR    ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Leaf Identity Seal & Earned Baton | Z=0 RECORD ]------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `UNIT_MAKEFILE_MODULE_ID` matching Block 1 `@id` & `UNIT_MAKEFILE_SEALED` (`1`).          | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Lets `unit/.../traditional/mod.rs` anchor Makefile Stage-2 readiness at compile time (`0x0040`).    | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Leaf Identity Constant & Baton Pin ([MIN/REQ]) ]--------------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Leaf ID & Seal Baton ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated identity matching Block 1 `@id` for `unit...traditional.makefile`.
 *
 * # Value & Invariants
 * Verified verbatim in Block 4 `A.4` Sec 3 invariants.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const UNIT_MAKEFILE_MODULE_ID: &str =                                                                            // | || [C.3] ID_0      ||
    "omnicode.track7.validator.omnicheck.tests.unit.auditors.languages.traditional.makefile";                        // | || [C.3] SEAL_ID   ||
/**
 * Earned compile-time verification baton certifying Tier-2 Makefile leaf closure (`1`).
 *
 * # Value & Invariants
 * Fixed at `1`; asserted statically by `tests/unit/auditors/languages/traditional/mod.rs`.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const UNIT_MAKEFILE_SEALED: u32 = 1;                                                                           // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Leaf Commit Gate & @closing_contract | Z=0 COMMIT ]------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in `const fn` (`can_commit_unit_makefile`, `commit_unit_makefile_verdict`).     | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases Tier-2 leaf bit `0x0040` ONLY when all 4 sections clear with zero padding drift.           | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_unit_makefile` checks 12B POD pins; `commit_*_verdict` emits `Ok(0x0040)`.              | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Tier-2 Leaf Bit Emitter ([STD]) ]------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On Predicate & Atomic Tier-2 Makefile Gate ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release Tier-2 `0x0040`.
 *
 * # Arguments
 * - `card`: 12-byte [`UnitMakefileFlightCard`] evaluated from Block 4 `A.5`.
 *
 * # Returns
 * `true` strictly when sealed, unpadded, and clear across all 5 asserts and 4 tests.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_unit_makefile(card: &UnitMakefileFlightCard) -> bool {                                       // | || [C.4] FN_CAN    ||
    UNIT_MAKEFILE_SEALED == 1                                                                                        // | || [C.4] CAN_SLD   ||
        && !UNIT_MAKEFILE_MODULE_ID.is_empty()                                                                       // | || [C.4] CAN_ID    ||
        && card.static_asserts == 5                                                                                  // | || [C.4] CAN_SA    ||
        && card.unit_tests == 4                                                                                      // | || [C.4] CAN_UT    ||
        && card.sections == 4                                                                                        // | || [C.4] CAN_SEC   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (UnitMakefileStatus::Await as i8)                                                        // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_unit_makefile`] before releasing Tier-2 bit `0x0040`.
 *
 * # Arguments
 * - `card`: 12-byte [`UnitMakefileFlightCard`] evaluated from Block 4 `A.5`.
 *
 * # Returns
 * `Ok(UNIT_MAKEFILE_BIT)` (`0x0040`) when isolated Makefile verification holds cleanly.
 *
 * # Errors
 * Returns `Err("E-LANG-0604")` on halt or `Err("E-LANG-0601")` on rollback.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_unit_makefile_verdict(                                                                           // | || [C.4] FN_CMT    ||
    card: &UnitMakefileFlightCard,                                                                                   // | || [C.4] FN_ARG    ||
) -> Result<u32, &'static str> {                                                                                     // | || [C.4] FN_RET    ||
    if !can_commit_unit_makefile(card) {                                                                             // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (UnitMakefileStatus::Halt as i8) {                                // | || [C.4] CMT_H     ||
            return Err("E-LANG-0604");                                                                               // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        return Err("E-LANG-0601");                                                                                   // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(UNIT_MAKEFILE_BIT)                                                                                          // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to DAR triage.         | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.unit_test | archetype=rust_test_suite | role=unit_test_suite               | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=test_harness | flight_card=true | readiness_probe=true | module_id=true            | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms Makefiles stay clean 7-bit ASCII without running build recipes.               : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Feeds 12B `UnitMakefileFlightCard` from Block 4 `A.5` (`1x`), projects rails     : || [C.5] INTERMED  ||
// ||   :   and Tryte5, and releases Tier-2 bit `0x0040` (`4` links) upward to `unit/.../traditional/mod.rs`.           : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Tier-2 isolated unit leaf certifying `traditional/makefile/`            : || [C.5] ENGINE    ||
// ||   :   (`DIAG_LANG_MAKE_0601..0604`) strictly in memory ahead of Wing-7B (`0x07FF -> 0x0100`) rollup.              : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Tier-2 Makefile unit probes earn `0x0040` (`4` links); Wing-7B hub open.   : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Standby pauses calmly at Tryte5 245 without faking closure.                : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Non-ASCII or recipe/block fault routes via `E-LANG-0601..0603`.            : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Self-audit or layout halt locks closed via `E-LANG-0604`.                  : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Isaiah 34:16 (open:WEB) [C75.98[0-0++]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "Search in the book of Yahweh, and read: not one of these will be missing. none will lack her mate. For     : || [C.5] 3RD_TXT   ||
// ||   :    my mouth has commanded, and his Spirit has gathered them."                                                 : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
