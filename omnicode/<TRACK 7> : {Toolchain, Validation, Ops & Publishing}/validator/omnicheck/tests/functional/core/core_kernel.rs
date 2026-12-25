// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Tier-1 Functional: core_kernel Leaf     | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, Tier-1 functional leaf chassis & seams.   | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Unit-Test Identity ] - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omnicheck/tests/functional/core/core_kernel.rs                                         | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.tests.functional.core.core_kernel                            | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Verification Floor - Tier-1 Functional Leaf (`src/core.rs`)                              | || [M.2] LAYER     ||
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
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Functional Seams ([MIN/REQ]) ]------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Track 7 Verification Floor (`omnicheck::core`)                                          | || [M.4] SYSTEM    ||
// || | @role          Screen `HygieneRulers`, `CheckReport`, `DIAG_CORE_*` & `core_proof_sheet` Into Stage-1 Receipt   | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Tier-1 Functional Leaf)                           | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) hygiene & 5-Block surface checks feeding `tests/functional/core/mod.rs` (`0x01`)            | || [M.5] SCALE     ||
// || | @format        rust_vault_unit_test                                                                             | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 (leaf 0x01) | IDEAL=4 (4 sections) | MAX=16B Filter Receipt               | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests class:rust_metadata.unit_test schema_tier:standard                                  | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         tests: src/core.rs | converges_in: tests/functional/core/mod.rs | uses: common                   | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Links exact `E-CORE-1001..1009` & `W-CORE-1006` Tryte5 polarities via `crate::common`.        | || [M.6] INVAR 2   ||
// || |                3. Exports 16B `func_core_kernel_filter_receipt()` (`tier_rank = 1`, leaf bit `0x01`) for hub.   | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Leviticus 18:5                                                                                 : || [Z:-1] KJV (0)  ||
// ||   :   "Ye shall therefore keep my statutes, and my judgments: which if a man do, he shall live in them: I am the  : || [Z:-1] KJV_TXT  ||
// ||   :    LORD."                                                                                                     : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Galatians 5:3                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "Yes, I testify again to every man who receives circumcision, that he is a debtor to do the whole law."     : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C13.97[0-0+0]] (Leviticus 18:5) | [C120.14[--00+]] (Galatians 5:3) dual-witness coordinates   : || [Z:-1] ANCHOR   ||
// ||   : @principle     Zero-heap core rulers, five-block hygiene and DAR tickets keep every audit surface consistent  : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:1627106f3bea17325fca21fc:352e1bb92a1ff200584a55dd8de267574cc5bed88343a4ff      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Screens the core validator engine at Stage 1 so 5-block order, ASCII checks, and     : || [M.8] HUMAN     ||
// ||   :     warnings vs errors work reliably before deeper unit probes run.                                           : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Exercises `DefaultHygieneRulers`, `audit_common_hygiene`, `AuditScope`,        : || [M.8] INTERMED  ||
// ||   :     `DIAG_CORE_*`, and `core_proof_sheet` into a 16B `CleanWaterFilterReceipt` (`0x01`).                      : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Stage-1 functional leaf (`0x01`) converging into                      : || [M.8] ENGINE    ||
// ||   :     `tests/functional/core/mod.rs` (`0x01 -> 0x0008`) under the Clean Water Filter progression.               : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.unit_test | modules=10 | tags=24 | seal=V2 | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, unit-test ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.         : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Functional core_kernel            | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Imports | O.3 Pins | O.4 Status & PODs | O.5 Model | O.6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Functional Core Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.unit_test : Tier-1 functional suite leaf screening `omnicheck::core` (`src/core.rs`).   | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Suite Rustdoc & Allow: Closed `/*! ... */` docs + `#![allow(dead_code)]`.                  | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Zero-Dep Firewall    : Strictly `std::path`, `crate::common`, `omnicheck::core` & `error`. | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Leaf Pins & Bit      : Rev 5, leaf bit `0x01`, diagnostic link target `9`.                 | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Status & Proof PODs  : `FuncCoreKernelStatus`, 12B FlightCard & 16B ProofSheet.            | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Leaf Multi-Line Rustdoc & Dead-Code Allowance | Z=0 THRESHOLD ]----------------------------------------+ || [O.1] SUITE_DOC ||
// || | DOC: WHAT - Documents Stage-1 functional screening for `omnicheck::core` (`0x01`).                              | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Screens `HygieneRulers`, `CheckReport`, `AuditScope` & `E-CORE-1001..1009` ahead of Tier-2 tests.   | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed `/*! ... */` multi-line docs + `#![allow(dead_code)]` cleanly inside `O.1.1`.                | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Documentation & Allow Latch ([MIN/REQ]) ]---------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Functional Core Leaf Header & Covered Diagnostic Codes ] - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Tier-1 functional Clean Water Filter leaf screening `omnicheck::core` (`0x01`).
 *
 * # Diagnostic Codes Screened
 * - `E-CORE-1001..1005`, `W-CORE-1006`, `E-CORE-1007..1009` (`9` presets)
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
#![allow(dead_code)]                                                                                               // ==| || [PIN] ALLOW_DC  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-Dep Workbench & Core Kernel Import Firewall | Z=0 FIREWALL ]--------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits `crate::common` helpers, `omnicheck::core` public exports & `Tryte5Trunk`.                   | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps functional tests strictly external to the crate with zero private crate access.               | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports confined to `O.2.1` with zero leakage into Blocks 3, 4, or 5.                | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Workbench & `omnicheck::core` Public Bindings ([MIN/REQ]) ]---------------------------------------- | || [O.2.1] TARGET  ||
// || | - - [ Group O.2.1.a: Filter Receipts, Core Hygiene Primitives & Tryte5 Trunk ] - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PATH  ||
use crate::common::{                                                                                                 // | || [O.2] USE_C0    ||
    CleanWaterFilterReceipt, FILTER_TIER_FUNCTIONAL, assert_proof_released, assert_proof_withheld,                   // | || [O.2] USE_C1    ||
    assert_report_clean_proceed, assert_report_has_code, assert_tryte5_polarity,                                     // | || [O.2] USE_C2    ||
    make_filter_receipt, sample_crlf_bytes, sample_non_ascii_bytes, sample_out_of_order_blocks,                      // | || [O.2] USE_C3    ||
};                                                                                                                   // | || [O.2] USE_CE    ||
use omnicheck::core::{                                                                                               // | || [O.2] USE_K0    ||
    AuditScope, CORE_BATON_RUNG3, CORE_CUMULATIVE_BATON, CORE_SEALED, CheckReport,                                   // | || [O.2] USE_K1    ||
    DIAG_CORE_BANNER_OVERFLOW, DIAG_CORE_CRLF_LINE_ENDING, DIAG_CORE_FIVE_BLOCK_ORDER,                               // | || [O.2] USE_K2    ||
    DIAG_CORE_INVALID_UTF8, DIAG_CORE_LINE_OVER_MAX, DIAG_CORE_NON_ASCII,                                            // | || [O.2] USE_K3    ||
    DIAG_CORE_SELF_AUDIT_HALT, DIAG_CORE_ZONE3_REFACTOR, DIAG_CORE_ZONE4_GUTTER_CUT,                                 // | || [O.2] USE_K4    ||
    DefaultHygieneRulers, HygieneRulers, REQUIRED_BLOCKS, T4Verdict, audit_common_hygiene,                           // | || [O.2] USE_K5    ||
    audit_common_hygiene_scoped, audit_common_hygiene_with_rules, core_proof_sheet,                                  // | || [O.2] USE_K6    ||
    core_self_audit, is_core_ready,                                                                                  // | || [O.2] USE_K7    ||
};                                                                                                                   // | || [O.2] USE_KE    ||
use omnicheck::error::Tryte5Trunk;                                                                                 // ==| || [O.2] USE_T5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Functional Leaf Pins & Bitmask | Z=0 PINS ]--------------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, leaf bit `0x01`, and explicit diagnostic link count (`9` codes screened).              | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Aligns `tests/functional/core/core_kernel.rs` 1:1 with `src/core.rs` (`0x0008`).                    | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Checked statically in Block 4 `A.1` const assertions before runtime tests execute.                  | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Leaf Revision, Convergence Bit & Link Quota ([MIN/REQ]) ]------------------------------------------ | || [O.3.1] VECTORS ||
// || | - - [ Group O.3.1.a: Functional Core Kernel Leaf Constants ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/** Tier-1 functional `core_kernel` leaf ABI revision pin (`Rev 5`). */                                              // | || [O.3] DOC_REV   ||
pub const FUNC_CORE_KERNEL_REV: u32 = 5;                                                                           // ==| || [PIN] REV=5     ||
/** Convergence bit owned by `tests::functional::core::core_kernel` (`0x01`). */                                     // | || [O.3] DOC_BIT   ||
pub const FUNC_CORE_KERNEL_BIT: u16 = 0x0001;                                                                      // ==| || [PIN] BIT=01    ||
/** Count of distinct `OmniDiagCode` presets verified by this leaf (`9`). */                                         // | || [O.3] DOC_LNK   ||
pub const FUNC_CORE_KERNEL_LINK_COUNT: u16 = 9;                                                                    // ==| || [PIN] LNK=9     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Functional Status, 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]-----------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `FuncCoreKernelStatus`, 12B Flight Card & 16B Proof Sheet PODs.                             | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees uniform C-ABI proof telemetry across every Stage-1 functional leaf.                      | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(i8)]` enum + `#[repr(C)]` zero-padding PODs pinned statically in Block 4 `A.1`.             | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Functional Status Enum & Proof PODs ([STD]) ]------------------------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: FuncCoreKernelStatus, 12B Flight Card & 16B Proof Sheet ] - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/** Quad-state T4 outcome for `tests::functional::core::core_kernel` screening (`+1/0/-1/-2`). */                    // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum FuncCoreKernelStatus {                                                                                      // | || [O.4] ST_DEF    ||
    /** All 4 functional `core_kernel` checks cleared (`+1:PROCEED`). */                                             // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Functional check resting cleanly at standby (`0:AWAIT`). */                                                  // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** Core hygiene or 5-Block screening check failed (`-1:ROLLBACK`). */                                           // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Self-audit or compile-time seal invariant tripped (`NULL:HALT`). */                                          // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/** Fixed 12-byte `#[repr(C)]` zero-padding Functional Core Kernel Flight Card POD. */                               // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct FuncCoreKernelFlightCard {                                                                                // | || [O.4] FC_DEF    ||
    /** Count of static assertions pinned in Block 4 (`5`). */                                                       // | || [O.4] FC_F1     ||
    pub static_asserts: u32,                                                                                         // | || [POD] ASSERTS   ||
    /** Count of live `#[test]` cases hosted in Block 4 (`4`). */                                                    // | || [O.4] FC_F2     ||
    pub unit_tests: u32,                                                                                             // | || [POD] TESTS     ||
    /** Macro CPI- rail ground clarity (`+1` clear, `-2` trip). */                                                   // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /** Micro -SI rail leaf verdict (`+1`, `0`, `-1`, `-2`). */                                                      // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /** Count of canonical sections (`4`). */                                                                        // | || [O.4] FC_F5     ||
    pub sections: u8,                                                                                                // | || [POD] SECS      ||
    /** Explicit zero alignment pad byte locking exact 12-byte ABI size. */                                          // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/** Fixed 16-byte `#[repr(C)]` zero-padding Functional Core Kernel Proof Sheet POD. */                               // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct FuncCoreKernelProofSheet {                                                                                // | || [O.4] PS_DEF    ||
    /** Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`). */                                     // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold). */                               // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else DAR subcode (`1001..=1009`). */                                                        // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 static calipers verdict (`+1` or `-2`). */                                                         // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 self-audit verdict (`+1` or `-2`). */                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 live receipt verdict (`+1`, `0`, `-1`, or `-2`). */                                                // | || [O.4] PS_F6     ||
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
// ||   : For Everyday Builders: Checks that core 5-block order, ASCII hygiene & report verdicts work cleanly first.    : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Pins `FUNC_CORE_KERNEL_BIT = 0x0001`, 9 `DIAG_CORE_*` codes & 12B/16B PODs       : || [O.5] INTERMED  ||
// ||   :   before Block 3 builds `func_core_kernel_filter_receipt()` for `tests/functional/core/mod.rs`.               : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Stage-1 Clean Water Filter leaf (`0x01`) grounding             : || [O.5] ENGINE    ||
// ||   :   `src/core.rs` (`HygieneRulers`, `E-CORE-1001..1009`) ahead of Tier-2 unit isolation.                        : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.unit_test | zero_deps=true | zero_unsafe=true | repr_c=true                : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Functional core_kernel Filter Oracle      | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Fixtures | [B.2] Fault Probes | [B.3] Filter Receipt | [B.4] WHY/Gate        || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] rust_body.unit_test : Stage-1 functional probes & Clean Water Filter receipt for `omnicheck::core`.   | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Nominal Payload  : `sample_clean_five_block_bytes` clean 5-block source sample.              | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Fault Vectors    : `sample_overlong_line_bytes` triggering `E-CORE-1008` + scope checks.     | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Filter Receipt   : `func_core_kernel_filter_receipt` & `eval_func_core_kernel_status`.       | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY : Strict zero-`#[test]` Body boundary + `@body_contract`.                   | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Clean Five-Block & DefaultHygieneRulers Fixture | Z=0 FIXTURES ]------------------------------+ || [B.1] FIXTURES  ||
// || | DOC: WHAT - Supplies clean 5-block LF-only bytes for Stage-1 nominal `audit_common_hygiene` screening.          | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Stage-1 core screening deterministic on stack without external filesystem dependencies.       | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Pure stack `const fn` returning valid 5-block sequence under `DefaultHygieneRulers`.                | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Nominal Five-Block Payload Constructor ([MIN/REQ]) ]----------------------------------------------- | || [B.1.1] NOM_FNS ||
// || | - - [ Group B.1.1.a: Clean Five-Block Byte Fixture ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Returns a clean 5-block LF-only ASCII payload passing [`audit_common_hygiene`].
 */                                                                                                                  // | || [B.1] DOC_C5    ||
#[must_use]                                                                                                          // | || [B.1] MU_C5     ||
pub const fn sample_clean_five_block_bytes() -> &'static [u8] {                                                      // | || [B.1] FN_C5     ||
    b"// BLOCK 1: META\n// BLOCK 2: OPEN\n// BLOCK 3: BODY\n// BLOCK 4: AUDIT\n// BLOCK 5: CLOSE\n"                  // | || [B.1] C5_RET    ||
}                                                                                                                    // | || [B.1] FN_C5E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Adversarial Overlong Line & Scope Fault Fixtures | Z=0 FAULT_VECTORS ]----------------------+ || [B.2] FAULTS    ||
// || | DOC: WHAT - Builds an overlong-line 5-block payload exceeding 100 cols (`E-CORE-1008`).                         | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Verifies `audit_common_hygiene_with_rules` emits `E-CORE-1008` and rolls back cleanly at Stage 1.   | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Synthesizes a 105-col payload line embedded inside a valid 5-block skeleton.                        | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Overlong Line Fault Builder ([MIN/REQ]) ]---------------------------------------------------------- | || [B.2.1] FAULT_FN||
// || | - - [ Group B.2.1.a: 105-Column Line Overflow Fixture ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * Builds a 5-block payload containing a 105-col line triggering `E-CORE-1008`.
 */                                                                                                                  // | || [B.2] DOC_OL    ||
#[must_use]                                                                                                          // | || [B.2] MU_OL     ||
pub fn sample_overlong_line_bytes() -> Vec<u8> {                                                                     // | || [B.2] FN_OL     ||
    format!(                                                                                                         // | || [B.2] OL_F0     ||
        "// BLOCK 1:\n// BLOCK 2:\n// {}\n// BLOCK 3:\n// BLOCK 4:\n// BLOCK 5:\n",                                  // | || [B.2] OL_F1     ||
        "x".repeat(102)                                                                                              // | || [B.2] OL_F2     ||
    )                                                                                                                // | || [B.2] OL_F3     ||
    .into_bytes()                                                                                                    // | || [B.2] OL_RET    ||
}                                                                                                                    // | || [B.2] FN_OLE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Stage-1 Clean Water Filter Receipt & Status Evaluator | Z=0 ORACLE ]--------------------------+ || [B.3] ORACLE    ||
// || | DOC: WHAT - Synthesizes 16B `func_core_kernel_filter_receipt()` (`0x01`) & evaluates `FuncCoreKernelStatus`.    | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Hands `tests/functional/core/mod.rs` a verified Stage-1 receipt for `src/core.rs`.                  | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Checks clean hygiene, adversarial `DIAG_CORE_*` triggers & `core_proof_sheet(true/false)`.          | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Stage-1 Receipt Synthesizer & Status Selector ([MIN/REQ]) ]---------------------------------------- | || [B.3.1] ORACLE_F||
// || | - - [ Group B.3.1.a: Clean Water Filter Receipt (`0x01`) & T4 Evaluator ] - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Screens `omnicheck::core` and returns its Stage-1 16B [`CleanWaterFilterReceipt`].
 */                                                                                                                  // | || [B.3] DOC_FR    ||
#[must_use]                                                                                                          // | || [B.3] MU_FR     ||
pub fn func_core_kernel_filter_receipt() -> CleanWaterFilterReceipt {                                                // | || [B.3] FN_FR     ||
    let mut ok_r = CheckReport::default();                                                                           // | || [B.3] FR_OR     ||
    let clean = sample_clean_five_block_bytes();                                                                     // | || [B.3] FR_CL     ||
    let out = audit_common_hygiene(Path::new("clean.rs"), clean, true, &mut ok_r);                                   // | || [B.3] FR_HY     ||
    let mut scoped_r = CheckReport::default();                                                                       // | || [B.3] FR_SR     ||
    let scoped = audit_common_hygiene_scoped(                                                                        // | || [B.3] FR_SC0    ||
        Path::new("blk2.rs"),                                                                                        // | || [B.3] FR_SC1    ||
        b"// BLOCK 2: OPENING\nlet x: u32 = 1;\n",                                                                   // | || [B.3] FR_SC2    ||
        true,                                                                                                        // | || [B.3] FR_SC3    ||
        &DefaultHygieneRulers,                                                                                       // | || [B.3] FR_SC4    ||
        AuditScope::BlockUnit { present_mask: 0x02, is_template_schema: false },                                     // | || [B.3] FR_SC5    ||
        &mut scoped_r,                                                                                               // | || [B.3] FR_SC6    ||
    );                                                                                                               // | || [B.3] FR_SC     ||
    let s1 = if out.is_some()                                                                                        // | || [B.3] FR_S1A    ||
        && ok_r.verdict() == T4Verdict::Proceed                                                                      // | || [B.3] FR_S1B    ||
        && scoped.is_some()                                                                                          // | || [B.3] FR_S1C    ||
        && scoped_r.verdict() == T4Verdict::Proceed                                                                  // | || [B.3] FR_S1D    ||
    {                                                                                                                // | || [B.3] FR_S1E    ||
        1                                                                                                            // | || [B.3] FR_S1F    ||
    } else {                                                                                                         // | || [B.3] FR_S1G    ||
        -1                                                                                                           // | || [B.3] FR_S1H    ||
    };                                                                                                               // | || [B.3] FR_S1I    ||
    let mut bad_r = CheckReport::default();                                                                          // | || [B.3] FR_BR     ||
    let bad_ord = sample_out_of_order_blocks();                                                                      // | || [B.3] FR_BO     ||
    audit_common_hygiene_with_rules(                                                                                 // | || [B.3] FR_BW0    ||
        Path::new("bad.rs"), bad_ord, true, &DefaultHygieneRulers, &mut bad_r,                                       // | || [B.3] FR_BW1    ||
    );                                                                                                               // | || [B.3] FR_BW     ||
    let bad_ps = core_proof_sheet(false);                                                                            // | || [B.3] FR_BPS    ||
    let s2 = if bad_r.verdict() == T4Verdict::Rollback                                                               // | || [B.3] FR_S2A    ||
        && bad_r.has_diag_code(DIAG_CORE_FIVE_BLOCK_ORDER)                                                           // | || [B.3] FR_S2B    ||
        && bad_ps.earned_baton == 0                                                                                  // | || [B.3] FR_S2C    ||
    {                                                                                                                // | || [B.3] FR_S2D    ||
        1                                                                                                            // | || [B.3] FR_S2E    ||
    } else {                                                                                                         // | || [B.3] FR_S2F    ||
        -1                                                                                                           // | || [B.3] FR_S2G    ||
    };                                                                                                               // | || [B.3] FR_S2H    ||
    let rulers_ok = DefaultHygieneRulers.banner_cols() == 80                                                         // | || [B.3] FR_RL0    ||
        && DefaultHygieneRulers.max_line_cols() == 100                                                               // | || [B.3] FR_RL1    ||
        && REQUIRED_BLOCKS.len() == 5;                                                                               // | || [B.3] FR_RL2    ||
    let s3 = if rulers_ok                                                                                            // | || [B.3] FR_S3A    ||
        && DIAG_CORE_NON_ASCII.is_valid()                                                                            // | || [B.3] FR_S3B    ||
        && DIAG_CORE_CRLF_LINE_ENDING.is_valid()                                                                     // | || [B.3] FR_S3C    ||
        && DIAG_CORE_INVALID_UTF8.is_valid()                                                                         // | || [B.3] FR_S3D    ||
        && DIAG_CORE_FIVE_BLOCK_ORDER.is_valid()                                                                     // | || [B.3] FR_S3E    ||
        && DIAG_CORE_BANNER_OVERFLOW.is_valid()                                                                      // | || [B.3] FR_S3F    ||
        && DIAG_CORE_ZONE3_REFACTOR.is_valid()                                                                       // | || [B.3] FR_S3G    ||
        && DIAG_CORE_ZONE4_GUTTER_CUT.is_valid()                                                                     // | || [B.3] FR_S3H    ||
        && DIAG_CORE_LINE_OVER_MAX.is_valid()                                                                        // | || [B.3] FR_S3I    ||
        && DIAG_CORE_SELF_AUDIT_HALT.is_valid()                                                                      // | || [B.3] FR_S3J    ||
    {                                                                                                                // | || [B.3] FR_S3K    ||
        1                                                                                                            // | || [B.3] FR_S3L    ||
    } else {                                                                                                         // | || [B.3] FR_S3M    ||
        -1                                                                                                           // | || [B.3] FR_S3N    ||
    };                                                                                                               // | || [B.3] FR_S3O    ||
    let ok_ps = core_proof_sheet(true);                                                                              // | || [B.3] FR_OPS    ||
    let s4 = if CORE_SEALED == 1                                                                                     // | || [B.3] FR_S4A    ||
        && CORE_BATON_RUNG3 == 0x0008                                                                                // | || [B.3] FR_S4B    ||
        && CORE_CUMULATIVE_BATON == 0x000F                                                                           // | || [B.3] FR_S4C    ||
        && ok_ps.earned_baton != 0                                                                                   // | || [B.3] FR_S4D    ||
        && is_core_ready()                                                                                           // | || [B.3] FR_S4E    ||
    {                                                                                                                // | || [B.3] FR_S4F    ||
        1                                                                                                            // | || [B.3] FR_S4G    ||
    } else {                                                                                                         // | || [B.3] FR_S4H    ||
        -1                                                                                                           // | || [B.3] FR_S4I    ||
    };                                                                                                               // | || [B.3] FR_S4J    ||
    make_filter_receipt(                                                                                             // | || [B.3] FR_M0     ||
        FILTER_TIER_FUNCTIONAL,                                                                                      // | || [B.3] FR_M1     ||
        FUNC_CORE_KERNEL_BIT,                                                                                        // | || [B.3] FR_M2     ||
        FUNC_CORE_KERNEL_LINK_COUNT,                                                                                 // | || [B.3] FR_M3     ||
        u32::from(FUNC_CORE_KERNEL_BIT),                                                                             // | || [B.3] FR_M4     ||
        s1,                                                                                                          // | || [B.3] FR_M5     ||
        s2,                                                                                                          // | || [B.3] FR_M6     ||
        s3,                                                                                                          // | || [B.3] FR_M7     ||
        s4,                                                                                                          // | || [B.3] FR_M8     ||
    )                                                                                                                // | || [B.3] FR_ME     ||
}                                                                                                                    // | || [B.3] FN_FRE    ||
/**
 * Classifies a `func_core_kernel_filter_receipt` into quad-state [`FuncCoreKernelStatus`].
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_func_core_kernel_status(rcpt: &CleanWaterFilterReceipt) -> FuncCoreKernelStatus {                  // | || [B.3] FN_EV     ||
    if rcpt.reserved != 0 || rcpt.tier_rank != FILTER_TIER_FUNCTIONAL {                                              // | || [B.3] EV_H      ||
        return FuncCoreKernelStatus::Halt;                                                                           // | || [B.3] EV_HR     ||
    }                                                                                                                // | || [B.3] EV_HE     ||
    if rcpt.earned_baton != 0 && rcpt.t4_verdict == 1 {                                                              // | || [B.3] EV_P      ||
        FuncCoreKernelStatus::Proceed                                                                              // ==| || [B.3] EV_PR     ||
    } else if rcpt.t4_verdict == 0 {                                                                                 // | || [B.3] EV_A      ||
        FuncCoreKernelStatus::Await                                                                                  // | || [B.3] EV_AR     ||
    } else {                                                                                                         // | || [B.3] EV_R      ||
        FuncCoreKernelStatus::Rollback                                                                               // | || [B.3] EV_RR     ||
    }                                                                                                                // | || [B.3] EV_E      ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Runs clean and broken 5-block samples and packs one clear Stage-1 receipt.             : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Keeps hygiene fixtures and `func_core_kernel_filter_receipt()` strictly in       : || [B.4] INTERMED  ||
// ||   :   Block 3 so Block 4 owns every `#[test]` attribute cleanly (`no_leak=true`).                                 : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Stage-1 Clean Water Filter oracle (`0x01`) linking             : || [B.4] ENGINE    ||
// ||   :   `E-CORE-1001..1009`, `W-CORE-1006`, and `core_proof_sheet` directly into `tests/functional/core/mod.rs`.    : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.unit_test | archetype=verification_probe | subsystems=3 | zero_deps=true       : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri                                                : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTRACT++||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Func core_kernel        | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Functional Core 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]-------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.unit_test : Stage-1 functional bench, Signal Triad, 4 `#[test]`s & 16B Proof Sheet.        | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 5 compile-time calipers pinning Rev 5, bit `0x01`, seal & 12B/16B PODs.      | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `func_core_kernel_self_audit` verifying `core_self_audit` & Stage-1 receipt. | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `func_core_kernel_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP`.      | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Func Tests  : 4 live `#[test]` functions screening `omnicheck::core` (`0x01`).             | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `func_core_kernel_proof_sheet` (16B POD, 1x eval, baton `0x01`).  | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`archetype=rust_unit_suite`).          | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (`W-CORE-1006`) | -1:ROLLBACK (`E-CORE-1001..1008`) | NULL:HALT (`1009`).    | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (5 Compile-Time Calipers) | Z=0 CALIBERS ]----------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 5 compile-time assertions for Rev 5, bit `0x01`, `CORE_SEALED` & 12B/16B POD sizes.           | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Fails compilation immediately if `src/core.rs` seal or Stage-1 leaf POD layout ever drifts.         | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluated by `rustc` at zero runtime cost before any Stage-1 functional `#[test]` executes.         | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Seal, Bit & POD Layout Calipers ([MIN/REQ]) ]----------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Five Compile-Time Functional Core Kernel Invariants ] - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(                                                                                               // | || [A.1] REV_0     ||
    FUNC_CORE_KERNEL_REV == 5 && FUNC_CORE_KERNEL_BIT == 0x0001 && FUNC_CORE_KERNEL_LINK_COUNT == 9                  // | || [A.1] REV_1     ||
);                                                                                                                 // ==| || [A.1] REV_PIN   ||
const _: () = assert!(CORE_SEALED == 1);                                                                           // ==| || [A.1] SEAL_PIN  ||
const _: () = assert!(core::mem::size_of::<FuncCoreKernelFlightCard>() == 12);                                     // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<FuncCoreKernelProofSheet>() == 16);                                     // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (FuncCoreKernelStatus::Proceed as i8) == 1 && (FuncCoreKernelStatus::Await as i8) == 0                           // | || [A.1] T4_POS    ||
        && (FuncCoreKernelStatus::Rollback as i8) == -1 && (FuncCoreKernelStatus::Halt as i8) == -2                  // | || [A.1] T4_NEG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Leaf Self-Audit) | Z=0 RUNTIME PROBE ]--------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `func_core_kernel_self_audit` verifying `core_self_audit` & Stage-1 receipt.                   | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guards against vacuous functional screens if core hygiene or DAR tickets regress silently.          | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive check consumed 1x by `func_core_kernel_proof_sheet` and Block 4 tests.              | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Functional Leaf Self-Audit Probe ([MIN/REQ]) ]----------------------------------------------------- | || [A.2.1] PROBE   ||
// || | - - [ Group A.2.1.a: Crate Self-Audit & Stage-1 Receipt Verification ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Runs non-destructive self-audit across `core_self_audit()` and the Stage-1 receipt.
 *
 * # Errors
 * Returns `Err("[E-CORE-1009] ...")` if `core_self_audit` fails or the receipt rejects.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn func_core_kernel_self_audit() -> Result<(), &'static str> {                                                   // | || [A.2] SELF      ||
    if core_self_audit().is_err() {                                                                                  // | || [A.2] SA_UP     ||
        return Err("[E-CORE-1009] functional core_kernel self-audit failed");                                        // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_UPE    ||
    let rcpt = func_core_kernel_filter_receipt();                                                                    // | || [A.2] SA_RC     ||
    if eval_func_core_kernel_status(&rcpt) != FuncCoreKernelStatus::Proceed {                                        // | || [A.2] SA_ST     ||
        return Err("[E-CORE-1004] functional core_kernel filter receipt not clear");                                 // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_STE    ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `func_core_kernel_triad_gate` (`Catch`/`Throw`/`Tripwire`) + 4-Signal Quad & `DAR_MAP`.        | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) when self-audit trips before passing Stage-1 `0x01` upward to `core/mod.rs`.  | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `func_core_kernel_self_audit()` then evaluates `func_core_kernel_filter_receipt()`.           | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Leaf Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the Stage-1 `core_kernel` Signal Triad gate returning [`FuncCoreKernelStatus`].
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] TG_MU     ||
pub fn func_core_kernel_triad_gate() -> FuncCoreKernelStatus {                                                       // | || [A.3] TRIAD_FN  ||
    if func_core_kernel_self_audit().is_err() {                                                                      // | || [A.3] GATE_WIRE ||
        return FuncCoreKernelStatus::Halt;                                                                           // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    let rcpt = func_core_kernel_filter_receipt();                                                                    // | || [A.3] RC        ||
    eval_func_core_kernel_status(&rcpt)                                                                            // ==| || [A.3] EVAL_RET  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Functional Leaf Signal Semantics                    | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_bit01@R20 | A.2=core_audit@R10 | A.3=triad_gate@R15 | A.4=four_sec_tests@R5                  | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Live Four-Section Functional Tests | Z=0 FUNC_TESTS ]-----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Executes 4 canonical Stage-1 `#[test]` cases linked to `E-CORE-1001..1009` & `W-CORE-1006`.         | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Verifies surface contract viability of `src/core.rs` before Tier-2 unit isolation runs.             | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Executed via `cargo test --test functional_tests core::core_kernel::` with zero leak outside B4.    | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Stage-1 Functional Test Cases ([STD]) ]----------------------------------------------- | || [A.4.1] UNIT_FNS||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[test]                                                                                                              // | || [A.4] T1_ATTR   ||
fn test_func_core_kernel_sec1_always_pass_hygiene_and_scope() {                                                      // | || [A.4] SEC1_PASS ||
    let mut rep = CheckReport::default();                                                                            // | || [A.4] T1_RP     ||
    let clean = sample_clean_five_block_bytes();                                                                     // | || [A.4] T1_CL     ||
    assert!(audit_common_hygiene(Path::new("clean.rs"), clean, true, &mut rep).is_some());                           // | || [A.4] T1_HY     ||
    assert_report_clean_proceed(&rep, "clean 5-block hygiene");                                                      // | || [A.4] T1_OK     ||
    let rcpt = func_core_kernel_filter_receipt();                                                                    // | || [A.4] T1_RC     ||
    assert_eq!(eval_func_core_kernel_status(&rcpt), FuncCoreKernelStatus::Proceed);                                  // | || [A.4] T1_EV     ||
}                                                                                                                    // | || [A.4] T1_END    ||
#[test]                                                                                                              // | || [A.4] T2_ATTR   ||
fn test_func_core_kernel_sec2_never_fail_rejects_bad_hygiene() {                                                     // | || [A.4] SEC2_FAIL ||
    let mut r_na = CheckReport::default();                                                                           // | || [A.4] T2_RNA    ||
    let bad_na = sample_non_ascii_bytes();                                                                           // | || [A.4] T2_BNA    ||
    audit_common_hygiene(Path::new("na.rs"), bad_na, true, &mut r_na);                                               // | || [A.4] T2_HNA    ||
    assert_report_has_code(&r_na, DIAG_CORE_NON_ASCII, "E-CORE-1001 non-ascii");                                     // | || [A.4] T2_CNA    ||
    let mut r_cr = CheckReport::default();                                                                           // | || [A.4] T2_RCR    ||
    let bad_cr = sample_crlf_bytes();                                                                                // | || [A.4] T2_BCR    ||
    audit_common_hygiene(Path::new("cr.rs"), bad_cr, true, &mut r_cr);                                               // | || [A.4] T2_HCR    ||
    assert_report_has_code(&r_cr, DIAG_CORE_CRLF_LINE_ENDING, "E-CORE-1002 crlf");                                   // | || [A.4] T2_CCR    ||
    let mut r_ord = CheckReport::default();                                                                          // | || [A.4] T2_RBO    ||
    audit_common_hygiene(Path::new("ord.rs"), sample_out_of_order_blocks(), true, &mut r_ord);                       // | || [A.4] T2_HBO    ||
    assert_report_has_code(&r_ord, DIAG_CORE_FIVE_BLOCK_ORDER, "E-CORE-1004 order");                                 // | || [A.4] T2_CBO    ||
    let mut r_ol = CheckReport::default();                                                                           // | || [A.4] T2_ROL    ||
    let bad_ol = sample_overlong_line_bytes();                                                                       // | || [A.4] T2_BOL    ||
    audit_common_hygiene_with_rules(                                                                                 // | || [A.4] T2_HOL0   ||
        Path::new("ol.rs"), &bad_ol, true, &DefaultHygieneRulers, &mut r_ol,                                         // | || [A.4] T2_HOL1   ||
    );                                                                                                               // | || [A.4] T2_HOL    ||
    assert_report_has_code(&r_ol, DIAG_CORE_LINE_OVER_MAX, "E-CORE-1008 overlong");                                  // | || [A.4] T2_COL    ||
    let bad_ps = core_proof_sheet(false);                                                                            // | || [A.4] T2_BPS    ||
    assert_proof_withheld(bad_ps.earned_baton, bad_ps.validity, "core_proof_sheet(false)");                          // | || [A.4] T2_WTH    ||
}                                                                                                                    // | || [A.4] T2_END    ||
#[test]                                                                                                              // | || [A.4] T3_ATTR   ||
fn test_func_core_kernel_sec3_invariants_diag_codes_and_id() {                                                       // | || [A.4] SEC3_INV  ||
    assert_tryte5_polarity(DIAG_CORE_NON_ASCII, Tryte5Trunk::TrapParityCrc, -1, "E-CORE-1001");                      // | || [A.4] T3_C1     ||
    assert_tryte5_polarity(DIAG_CORE_CRLF_LINE_ENDING, Tryte5Trunk::TrapBus, -1, "E-CORE-1002");                     // | || [A.4] T3_C2     ||
    assert_tryte5_polarity(DIAG_CORE_INVALID_UTF8, Tryte5Trunk::TrapBus, -1, "E-CORE-1003");                         // | || [A.4] T3_C3     ||
    assert_tryte5_polarity(DIAG_CORE_FIVE_BLOCK_ORDER, Tryte5Trunk::TrapParityCrc, -1, "1004");                      // | || [A.4] T3_C4     ||
    assert_tryte5_polarity(DIAG_CORE_BANNER_OVERFLOW, Tryte5Trunk::TrapBounds, -1, "E-CORE-1005");                   // | || [A.4] T3_C5     ||
    assert_tryte5_polarity(DIAG_CORE_ZONE3_REFACTOR, Tryte5Trunk::Await, 0, "W-CORE-1006");                          // | || [A.4] T3_C6     ||
    assert_tryte5_polarity(DIAG_CORE_ZONE4_GUTTER_CUT, Tryte5Trunk::TrapBounds, -1, "E-CORE-1007");                  // | || [A.4] T3_C7     ||
    assert_tryte5_polarity(DIAG_CORE_LINE_OVER_MAX, Tryte5Trunk::TrapBounds, -1, "E-CORE-1008");                     // | || [A.4] T3_C8     ||
    assert_tryte5_polarity(DIAG_CORE_SELF_AUDIT_HALT, Tryte5Trunk::Halt, -2, "E-CORE-1009");                         // | || [A.4] T3_C9     ||
    let expected = "omnicode.track7.validator.omnicheck.tests.functional.core.core_kernel";                          // | || [A.4] T3_ID0    ||
    assert_eq!(FUNC_CORE_KERNEL_MODULE_ID, expected);                                                                // | || [A.4] T3_ID     ||
}                                                                                                                    // | || [A.4] T3_END    ||
#[test]                                                                                                              // | || [A.4] T4_ATTR   ||
fn test_func_core_kernel_sec4_emergence_receipt_and_proof_sheet() {                                                  // | || [A.4] SEC4_EMER ||
    let rcpt = func_core_kernel_filter_receipt();                                                                    // | || [A.4] T4_RC     ||
    let ps = func_core_kernel_proof_sheet();                                                                         // | || [A.4] T4_PS     ||
    let card = func_core_kernel_flight_card();                                                                       // | || [A.4] T4_FC     ||
    assert_eq!(rcpt.tier_rank, FILTER_TIER_FUNCTIONAL);                                                              // | || [A.4] T4_TR     ||
    assert_eq!(rcpt.domain_mask, FUNC_CORE_KERNEL_BIT);                                                              // | || [A.4] T4_DM     ||
    assert_eq!(rcpt.error_code_links, FUNC_CORE_KERNEL_LINK_COUNT);                                                  // | || [A.4] T4_LK     ||
    assert_proof_released(ps.earned_baton, ps.validity, ps.t4_verdict, "core_kernel proof");                         // | || [A.4] T4_PR     ||
    assert_eq!(ps.criteria_mask, 0x000F);                                                                            // | || [A.4] T4_CM     ||
    assert_eq!(func_core_kernel_triad_gate(), FuncCoreKernelStatus::Proceed);                                        // | || [A.4] T4_TG     ||
    assert_eq!(project_func_core_kernel_double_rail(&card), "CLEAR:PROCEED");                                        // | || [A.4] T4_DR     ||
    assert_eq!(commit_func_core_kernel_verdict(&card), Ok(u32::from(FUNC_CORE_KERNEL_BIT)));                         // | || [A.4] T4_CMT    ||
    assert!(is_func_core_kernel_ready() && func_core_kernel_status() == "READY");                                    // | || [A.4] T4_RDY    ||
}                                                                                                                    // | || [A.4] T4_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Stage-1 Leaf Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]--------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `FuncCoreKernelProofSheet` evaluating Sec 1..Sec 4 once (`1x`) + `0x01` relay.      | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Hands Block 5 one verified Stage-1 POD without re-running raw hygiene scans per caller query.       | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `C.1` (`func_core_kernel_flight_card`) & `C.4` commit gate.                  | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Functional Core Kernel Proof Sheet Synthesizer ([STD]) ]----------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `func_core_kernel_proof_sheet` & Baton Interlock ] - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates Stage-1 `core_kernel` criteria once (`1x`) into [`FuncCoreKernelProofSheet`].
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn func_core_kernel_proof_sheet() -> FuncCoreKernelProofSheet {                                                  // | || [A.5] FN_PS     ||
    let sec1: i8 = if FUNC_CORE_KERNEL_REV == 5 && CORE_SEALED == 1 { 1 } else { -2 };                               // | || [A.5] PS_S1     ||
    let sec2: i8 = if core_self_audit().is_ok() { 1 } else { -2 };                                                   // | || [A.5] PS_S2     ||
    let rcpt = func_core_kernel_filter_receipt();                                                                    // | || [A.5] PS_RC     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 {                                                                         // | || [A.5] PS_S3A    ||
        eval_func_core_kernel_status(&rcpt) as i8                                                                    // | || [A.5] PS_S3B    ||
    } else {                                                                                                         // | || [A.5] PS_S3C    ||
        FuncCoreKernelStatus::Halt as i8                                                                             // | || [A.5] PS_S3D    ||
    };                                                                                                               // | || [A.5] PS_S3E    ||
    let sec4: i8 = if sec1 > 0 && sec2 > 0 && sec3 >= 0 && FUNC_CORE_KERNEL_SEALED == 1 {                            // | || [A.5] PS_S4A    ||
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
        1009                                                                                                         // | || [A.5] PS_E3     ||
    } else {                                                                                                         // | || [A.5] PS_E4     ||
        1004                                                                                                         // | || [A.5] PS_E5     ||
    };                                                                                                               // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (u32::from(FUNC_CORE_KERNEL_BIT) << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                      // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    FuncCoreKernelProofSheet {                                                                                       // | || [A.5] PS_LIT    ||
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
// ||   : For Everyday Builders: Checks 5-block order, ASCII hygiene & report verdicts automatically at Stage 1.        : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pins 5 static calipers, `func_core_kernel_self_audit`, Signal Triad, 4 `#[test]` : || [A.6] INTERMED  ||
// ||   :   sections & executable `func_core_kernel_proof_sheet` inside Block 4 with zero test leakage outside.         : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Stage-1 functional leaf (`0x01`) linked directly to `E-CORE-1001..1009` : || [A.6] ENGINE    ||
// ||   :   and `core_proof_sheet` feeding `tests/functional/core/mod.rs`.                                              : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Leaf Readiness  : `func_core_kernel_flight_card`, ready & status ports.             | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors  : Live Double-Rail & Tryte5 projectors + 4 safe-stop exits.         | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Leaf Seal       : `FUNC_CORE_KERNEL_MODULE_ID`, `FUNC_CORE_KERNEL_SEALED` & A.5 ref.| || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate     : `can_commit_func_core_kernel`, commit gate & `@closing_contract`. | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd  : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Leaf Flight Card & Readiness Port (`main()` [OMITTED]) | Z=0 EXEC ]----------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Populates 12B `FuncCoreKernelFlightCard` & publishes `is_func_core_kernel_ready` & status port.     | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Stage-1 functional leaf telemetry O(1) while Cargo drives Block 4 `#[test]` execution.        | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Block 4 `func_core_kernel_proof_sheet()` once (`1x`) without repeating hygiene scans.     | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Leaf Flight Card & Readiness Handshake ([MIN/REQ]) ]----------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Rollup & Status Port ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * Populates a 12-byte stack [`FuncCoreKernelFlightCard`] from [`func_core_kernel_proof_sheet`].
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn func_core_kernel_flight_card() -> FuncCoreKernelFlightCard {                                                  // | || [C.1] FN_FC     ||
    let ps = func_core_kernel_proof_sheet();                                                                         // | || [C.1] FC_PS     ||
    FuncCoreKernelFlightCard {                                                                                       // | || [C.1] FC_LIT    ||
        static_asserts: 5,                                                                                           // | || [C.1] FC_SA     ||
        unit_tests: 4,                                                                                               // | || [C.1] FC_UT     ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        sections: 4,                                                                                                 // | || [C.1] FC_SEC    ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when this Stage-1 leaf earns its `0x01` baton via proof synthesis.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_func_core_kernel_ready() -> bool {                                                                         // | || [C.1] FN_RDY    ||
    func_core_kernel_proof_sheet().earned_baton != 0                                                                 // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for Stage-1 functional `core_kernel` diagnostics.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn func_core_kernel_status() -> &'static str {                                                                   // | || [C.1] FN_STS    ||
    if is_func_core_kernel_ready() { "READY" } else { "UNAVAILABLE" }                                                // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || | NOTE (Test Harness): Custom `fn main()` is intentionally [OMITTED]; `cargo test` drives Block 4 `#[test]`s.     | || [C.1] OMIT_NOTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Live Double-Rail DAR Projectors | Z=0 PROJECT ]--------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `FuncCoreKernelFlightCard` onto 4 safe-stop T4 exits, Double-Rail & Tryte5 octets.         | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Stage-1 core hygiene errors legible to DAR triage without weakening hygiene checks.           | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors reverse-walk `Closing <-- Audit <-- Subject` onto `CLEAR/THROW/TRIP` & `243..246`. | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live Projectors ([MIN/REQ]) ]----------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Reverse-Walk Rails & Projection Functions ] - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Core hygiene, scope & DAR screens clear Stage-1 functional check (`0x01`) )         | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Functional leaf resting calmly at Tryte5 245 via `W-CORE-1006` )                    | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Hygiene mismatch -> Closing <-- Audit localization via `E-CORE-1001..1008` )        | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken caliper or self-audit halts leaf closed at Tryte5 243 via `E-CORE-1009` )    | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`FuncCoreKernelFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` label.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_func_core_kernel_double_rail(card: &FuncCoreKernelFlightCard) -> &'static str {                 // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (FuncCoreKernelStatus::Halt as i8) {                                  // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (FuncCoreKernelStatus::Rollback as i8) {                                              // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (FuncCoreKernelStatus::Await as i8) {                                                 // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`FuncCoreKernelFlightCard`] onto its Tryte5 sentinel octet (`243..=246`).
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_func_core_kernel_tryte5(card: &FuncCoreKernelFlightCard) -> u8 {                                // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= (FuncCoreKernelStatus::Halt as i8) {                                  // | || [C.2] PT5_H     ||
        Tryte5Trunk::Halt.as_u8()                                                                                    // | || [C.2] PT5_HR    ||
    } else if card.micro_si == (FuncCoreKernelStatus::Rollback as i8) {                                              // | || [C.2] PT5_R     ||
        Tryte5Trunk::Rollback.as_u8()                                                                                // | || [C.2] PT5_RR    ||
    } else if card.micro_si == (FuncCoreKernelStatus::Await as i8) {                                                 // | || [C.2] PT5_A     ||
        Tryte5Trunk::Await.as_u8()                                                                                   // | || [C.2] PT5_AR    ||
    } else {                                                                                                         // | || [C.2] PT5_P     ||
        Tryte5Trunk::Proceed.as_u8()                                                                               // ==| || [C.2] PT5_PR    ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Leaf Identity Seal & Earned Baton | Z=0 RECORD ]------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `FUNC_CORE_KERNEL_MODULE_ID` matching Block 1 `@id` and `FUNC_CORE_KERNEL_SEALED` (`1`).  | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Lets `tests/functional/core/mod.rs` pin this leaf statically at compile time before aggregating.    | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Leaf Identity Constant & Baton Pin ([MIN/REQ]) ]--------------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Leaf ID & Seal Baton ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/** Canonical dot-separated identity matching Block 1 `@id` for `functional::core::core_kernel`. */                  // | || [C.3] DOC_ID    ||
pub const FUNC_CORE_KERNEL_MODULE_ID: &str =                                                                         // | || [C.3] ID_0      ||
    "omnicode.track7.validator.omnicheck.tests.functional.core.core_kernel";                                         // | || [C.3] SEAL_ID   ||
/** Earned compile-time verification baton certifying Stage-1 `core_kernel` leaf closure (`1`). */                   // | || [C.3] DOC_SLD   ||
pub const FUNC_CORE_KERNEL_SEALED: u32 = 1;                                                                        // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Leaf Commit Gate & @closing_contract | Z=0 COMMIT ]------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in `const fn` (`can_commit_func_core_kernel` & commit gate).                    | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases leaf bit `0x01` ONLY when all 4 functional sections clear with zero padding drift.         | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_func_core_kernel` checks 12B POD pins; commit gate emits `Ok(0x01)`.                    | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Leaf Baton Emitter ([STD]) ]------------------------------------------------ | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On Predicate & Atomic Stage-1 Leaf Gate ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release leaf baton `0x01`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_func_core_kernel(card: &FuncCoreKernelFlightCard) -> bool {                                  // | || [C.4] FN_CAN    ||
    FUNC_CORE_KERNEL_SEALED == 1                                                                                     // | || [C.4] CAN_SLD   ||
        && !FUNC_CORE_KERNEL_MODULE_ID.is_empty()                                                                    // | || [C.4] CAN_ID    ||
        && card.static_asserts == 5                                                                                  // | || [C.4] CAN_SA    ||
        && card.unit_tests == 4                                                                                      // | || [C.4] CAN_UT    ||
        && card.sections == 4                                                                                        // | || [C.4] CAN_SEC   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (FuncCoreKernelStatus::Await as i8)                                                      // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_func_core_kernel`] before releasing leaf baton `0x01`.
 *
 * # Errors
 * Returns `Err("E-CORE-1009")` on halt or `Err("E-CORE-1004")` on rollback.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_func_core_kernel_verdict(                                                                        // | || [C.4] FN_CMT0   ||
    card: &FuncCoreKernelFlightCard,                                                                                 // | || [C.4] FN_CMT1   ||
) -> Result<u32, &'static str> {                                                                                     // | || [C.4] FN_CMT    ||
    if !can_commit_func_core_kernel(card) {                                                                          // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (FuncCoreKernelStatus::Halt as i8) {                              // | || [C.4] CMT_H     ||
            return Err("E-CORE-1009");                                                                               // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        return Err("E-CORE-1004");                                                                                   // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(FUNC_CORE_KERNEL_BIT as u32)                                                                                // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to DAR triage.         | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.unit_test | archetype=rust_test_suite | role=unit_test_suite               | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=test_harness | flight_card=true | readiness_probe=true | module_id=true            | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Certifies core hygiene & 5-block checks before `core/mod.rs` converges.                : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Feeds 12B `FuncCoreKernelFlightCard` from Block 4 `A.5` (`1x`), projects         : || [C.5] INTERMED  ||
// ||   :   Double-Rail/Tryte5 & gates leaf bit `0x01` cleanly for Stage-1 convergence.                                 : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Tier-1 functional Clean Water Filter leaf (`0x01`) closing              : || [C.5] ENGINE    ||
// ||   :   `src/core.rs` surface soundness with ALGO-02 V2 3rd key witness ahead of Tier-2 unit tests.                 : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Hygiene, scope & 9 `DIAG_CORE_*` presets clear; baton `0x01` released.     : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Functional leaf pauses calmly at Tryte5 245 without mutating assertions.   : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Hygiene failure routes cleanly via `E-CORE-1001..1008`.                    : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken caliper or self-audit halts leaf closed via `E-CORE-1009` (243).    : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Acts 18:17 (open:WEB) [C113.123[000+-]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "Then all the Greeks laid hold on Sosthenes, the ruler of the synagogue, and beat him before the judgment   : || [C.5] 3RD_TXT   ||
// ||   :    seat. Gallio didn't care about any of these things."                                                       : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
