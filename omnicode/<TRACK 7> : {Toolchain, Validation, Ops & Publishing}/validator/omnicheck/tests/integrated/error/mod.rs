// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Tier-3 Error Integrated Suite (`0x0002`)| [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, Tier-3 integrated suite chassis & seams.  | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Integrated-Test Identity ] - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omnicheck/tests/integrated/error/mod.rs                                                | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.tests.integrated.error                                       | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Verification Floor - Tier-3 Integrated `error <-> core` Pipeline Suite (`0x0002`)        | || [M.2] LAYER     ||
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
// || | @system        OmniCode Track 7 Verification Floor (`integrated_tests` Stage-3 Error Pipeline)                  | || [M.4] SYSTEM    ||
// || | @role          Verify `build.rs` Codes, `error::*`, `core::CheckReport` Meet & Disk Logs Into Stage-3 `0x0002`  | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Tier-3 Integrated Suite)                          | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(I) cross-module error -> DAR ticket -> CheckReport -> scratch log persistence pipeline         | || [M.5] SCALE     ||
// || | @format        rust_vault_unit_test                                                                             | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 (ticket) | IDEAL=4 (4-sec suite) | MAX=16B CleanWaterFilterReceipt        | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests class:rust_metadata.unit_test schema_tier:standard                                  | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         tests_int_of: src/error/ <-> src/core.rs | mounted_by: tests/integrated/main.rs | uses: common   | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Gates Sec 1 on Stage-2 Clean Water Filter receipt before testing cross-module error flow.     | || [M.6] INVAR 2   ||
// || |                3. Uses isolated `TempDirGuard` scratch logs with zero repo mutation and zero `#[test]` leaks.   | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Proverbs 22:21                                                                                 : || [Z:-1] KJV (0)  ||
// ||   :   "That I might make thee know the certainty of the words of truth; that thou mightest answer the words of    : || [Z:-1] KJV_TXT  ||
// ||   :    truth to them that send unto thee?"                                                                        : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web John 3:11                                                                                      : || [Z:-1] WEB (+1) ||
// ||   :   "Most certainly I tell you, we speak that which we know, and testify of that which we have seen, and you    : || [Z:-1] WEB_TXT  ||
// ||   :    don't receive our witness."                                                                                : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C70.26[--+++]] (Proverbs 22:21) | [C107.130[00+00]] (John 3:11) dual-witness coordinates      : || [Z:-1] ANCHOR   ||
// ||   : @principle     Certain diagnostic words flow intact from build probes through DAR tickets to CheckReport logs : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:a2366481d21ee6957d2ac7e6:18b15a9906ea75d3a900de99a0cb1cf306bacea80698c545      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Proves error tags, repair instructions, and saved ASCII/JSON logs stay accurate and  : || [M.8] HUMAN     ||
// ||   :     clear when errors travel across multiple parts of `omnicheck` together.                                   : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Bridges `build.rs` Mode A/B codes, `omnicheck::error`, `core::CheckReport`,    : || [M.8] INTERMED  ||
// ||   :     and scratch disk logs inside `TempDirGuard`, emitting a Stage-3 `CleanWaterFilterReceipt` (`0x0002`).     : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Tier-3 Clean Water Filter error pipeline verifying monotone Tryte5    : || [M.8] ENGINE    ||
// ||   :     verdict meets (`Proceed -> Await -> Rollback`), Mode A/B build code parity, and Stage-4 gate readiness.   : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.unit_test | modules=10 | tags=24 | seal=V2 | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, integrated-suite ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.  : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Tier-3 Error Integrated Harness   | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Suite Doc | O.2 Imports | O.3 Pins | O.4 Card & Proof | O.5 Model | O.6 Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Tier-3 Error Pipeline Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.unit_test : External Tier-3 integrated suite wiring `error <-> core` over disk logs.    | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Suite Rustdoc       : Multi-line `/*! ... */` header with `[T/I/E-TEST-0900..0903]`.       | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Crate Public Imports: Curated imports from `common`, `error`, `core`, and `cipher_seam`.   | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Vector & Rung Pins  : Rev 5, `0x0002` baton, Stage-3 tier, 4 sections & 6 static asserts.  | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Status, Card & Proof: `IntErrorStatus`, 12B `IntErrorFlightCard` & 16B ProofSheet POD.     | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Suite Multi-Line Rustdoc Header | Z=0 THRESHOLD ]------------------------------------------------------+ || [O.1] SUITE_DOC ||
// || | DOC: WHAT - Documents the Tier-3 `tests/integrated/error/mod.rs` suite and its DAR codes via `/*! ... */`.      | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps cross-module error pipeline suites self-describing for humans and DAR triage agents.          | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses Option A multi-line `/*! ... */` docstring window (`<= 100` cols, zero rail pollution).        | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Suite Documentation ([MIN/REQ]) ]------------------------------------------------ | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Tri-Audience Suite Header & Fault Codes ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Tier-3 integrated pipeline suite for `omnicheck::error` <-> `omnicheck::core` & scratch logs.
 *
 * # Diagnostic & DAR Suite Codes
 * - `[T-TEST-0900 | Tryte5 246/0xF6 Proceed    | +1:PROCEED]`: All 4 error integration proofs ok.
 * - `[I-TEST-0900 | Tryte5 245/0xF5 Await      | 0:AWAIT   ]`: Optional probe resting cleanly.
 * - `[E-TEST-0901 | Tryte5 244/0xF4 Rollback   | -1:ROLLBACK]`: Cross-module error flow drifted.
 * - `[E-TEST-0902 | Tryte5 251/0xFB TrapParity | -1:ROLLBACK]`: Proof Sheet or filter drift.
 * - `[E-TEST-0903 | Tryte5 243/0xF3 Halt       | NULL:HALT ]`: Suite self-audit or caliper halt.
 *
 * # Clean Water Filter Stage-3 Gate
 * Gates Sec 1 on `screen_stage2_error_baseline()` and emits a Stage-3 receipt (`0x0002`) feeding
 * Tier-4 system tests (`FILTER_TIER_SYSTEM`).
 */                                                                                                                  // | || [O.1] DOC_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-Dep Public Crate Import Firewall | Z=0 FIREWALL ]-------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits `std::fs`, `std::path::Path`, `crate::common`, `error`, `core` & `scripture::cipher_seam`.   | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Verifies cross-rung diagnostic transport across build probes, DAR tickets, reports & disk logs.     | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports confined strictly to `O.2.1` with zero leakage into Blocks 3, 4, or 5.       | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Workbench & Cross-Rung Error/Core Bindings ([MIN/REQ]) ]------------------------------------------- | || [O.2.1] TARGET  ||
// || | - - [ Group O.2.1.a: Stage-2 Gate, Error Codes, CheckReport & Cipher Seam Imports ] - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::fs;                                                                                                         // | || [O.2] USE_FS    ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PATH  ||
use crate::common::{                                                                                                 // | || [O.2] USE_W0    ||
    CleanWaterFilterReceipt, FILTER_TIER_INTEGRATED, FILTER_TIER_SYSTEM, TempDirGuard,                               // | || [O.2] USE_W1    ||
    assert_proof_released, assert_proof_withheld, assert_report_has_code, can_advance_filter_stage,                  // | || [O.2] USE_W2    ||
    make_filter_receipt, screen_stage2_error_baseline,                                                               // | || [O.2] USE_W3    ||
};                                                                                                                   // | || [O.2] USE_WE    ||
use omnicheck::core::{CORE_SEALED, CheckReport, Severity, T4Verdict};                                                // | || [O.2] USE_CR    ||
use omnicheck::error::{                                                                                              // | || [O.2] USE_E0    ||
    DIAG_BUILD_BAD_SUFFIX, DIAG_BUILD_DIR_COLLIDE, DIAG_BUILD_MODA_PROCEED, DIAG_BUILD_MODB_AWAIT,                   // | || [O.2] USE_E1    ||
    DIAG_BUILD_PATH_TRAVERSAL, DIAG_BUILD_PREFLIGHT_HALT, DIAG_DAR_EMPTY_HINT, DarRepairTicket,                      // | || [O.2] USE_E2    ||
    DarRepairTier, DiagCoord, DiagDomain, DiagLevel, ERROR_CRATE_BATON_RUNG1, ERROR_FULL_MASK,                       // | || [O.2] USE_E3    ||
    ERROR_SEALED, OmniDiagCode, StructuredLogRecord, TRYTE5_TRUNK_MAX, TRYTE5_TRUNK_MIN,                             // | || [O.2] USE_E4    ||
    Tryte5Trunk, codes_proof_sheet, error_proof_sheet, error_self_audit, escape_json_ascii,                          // | || [O.2] USE_E5    ||
};                                                                                                                   // | || [O.2] USE_EE    ||
use omnicheck::scripture::cipher_seam::is_local_cipher_available;                                                  // ==| || [O.2] USE_CS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Suite Revision, Baton & Quota Pins | Z=0 PINS ]----------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, Stage-3 error baton `0x0002`, 4 sections, 4 tests, 6 static asserts & 8 code links.    | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Tier-3 error integration constants aligned with `tests/integrated/main.rs` (`0x003E`).        | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified statically in Block 4 `A.1` before any runtime integration test executes.                  | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Baton & 4-Section Test Quotas ([MIN/REQ]) ]---------------------------------------------- | || [O.3.1] VECTORS ||
// || | - - [ Group O.3.1.a: Tier-3 Error Integrated Suite Constants ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/** Tier-3 `integrated::error` suite ABI revision pin (`Rev 5`). */                                                  // | || [O.3] DOC_REV   ||
pub const INT_ERROR_REV: u32 = 5;                                                                                  // ==| || [PIN] REV=5     ||
/** Rung-1 baton bit certified by this Tier-3 integrated suite (`0x0002`). */                                        // | || [O.3] DOC_BTN   ||
pub const INT_ERROR_BATON_BIT: u32 = ERROR_CRATE_BATON_RUNG1;                                                      // ==| || [PIN] BTN=0002  ||
/** Coded diagnostic links verified by this Stage-3 error pipeline (`8`). */                                         // | || [O.3] DOC_LNK   ||
pub const INT_ERROR_DIAG_LINKS: u16 = 8;                                                                           // ==| || [PIN] LINKS=8   ||
/** Count of canonical ontological sections (`4`). */                                                                // | || [O.3] DOC_SEC   ||
pub const INT_ERROR_SECTIONS: u8 = 4;                                                                              // ==| || [PIN] SECS=4    ||
/** Count of live `#[test]` functions hosted in Block 4 `A.4` (`4`). */                                              // | || [O.3] DOC_TST   ||
pub const INT_ERROR_TEST_COUNT: u32 = 4;                                                                           // ==| || [PIN] TESTS=4   ||
/** Count of compile-time static calipers pinned in Block 4 `A.1` (`6`). */                                          // | || [O.3] DOC_SA    ||
pub const INT_ERROR_STATIC_ASSERTS: u32 = 6;                                                                       // ==| || [PIN] ASSRT=6   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Quad-State Status, 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]-----------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `IntErrorStatus`, 12B `IntErrorFlightCard` & 16B `IntErrorProofSheet` PODs.                 | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Provides uniform stack-only C-ABI telemetry for Tier-3 error integration readiness.                 | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(i8)]` enum + `#[repr(C)]` zero-padding PODs pinned statically in Block 4 `A.1`.             | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Integrated Error Status Enum & Proof PODs ([STD]) ]------------------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: IntErrorStatus, 12B Flight Card & 16B Proof Sheet ] - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/** Quad-state T4 outcome for the Tier-3 `integrated::error` verification suite (`+1/0/-1/-2`). */                   // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum IntErrorStatus {                                                                                            // | || [O.4] ST_DEF    ||
    /** All 4 error integration proofs and Stage-2 gate cleared (`+1:PROCEED`). */                                   // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Suite resting calmly at standby (`0:AWAIT`). */                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** Cross-module error oracle or filter receipt drifted (`-1:ROLLBACK`). */                                      // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Caliper or self-audit tripwire fired (`NULL:HALT`). */                                                       // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/** Fixed 12-byte `#[repr(C)]` zero-padding Tier-3 Error Integrated Flight Card POD. */                              // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct IntErrorFlightCard {                                                                                      // | || [O.4] FC_DEF    ||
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
/** Fixed 16-byte `#[repr(C)]` zero-padding Tier-3 Error Integrated Proof Sheet POD. */                              // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct IntErrorProofSheet {                                                                                      // | || [O.4] PS_DEF    ||
    /** Earned Tier-3 baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`). */                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold). */                               // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else suite DAR subcode (`902` or `903`). */                                                 // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 static calipers & Stage-2 gate verdict (`+1` or `-2`). */                                          // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 self-audit verdict (`+1` or `-2`). */                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 live error pipeline oracle verdict (`+1`, `0`, `-1`, or `-2`). */                                  // | || [O.4] PS_F6     ||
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
// ||   : For Everyday Builders: Sets up the shared error-to-report test harness before testing saved log output.       : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Connects Stage-2 filter gates, `DIAG_BUILD_*`, `DarRepairTicket`, `CheckReport`, : || [O.5] INTERMED  ||
// ||   :   and `TempDirGuard` inside Block 2 ahead of Block 3 cross-module pipeline builders and oracles.              : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Tier-3 `rust_opening.unit_test` pinning Rung-1 (`0x0002`)      : || [O.5] ENGINE    ||
// ||   :   PODs (`12B`/`16B`) and Stage-3 `CleanWaterFilterReceipt` advancement invariants toward Tier-4 `system`.     : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.unit_test | zero_deps=true | zero_unsafe=true | repr_c=true                : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Error Pipeline Builders & Filter Receipt  | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Report/Log Flow | [B.2] Fault Traps | [B.3] Filter Receipt | [B.4] WHY/Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] rust_body.unit_test : Cross-module `error <-> core` pipeline builders & Stage-3 filter receipt.       | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Pipeline Builder : `build_integrated_dar_report` & scratch ASCII/JSON disk log emitter.      | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Fault Vectors    : Corrupted Tryte5 `242` code & hostile control-char JSON escape payload.   | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Stage-3 Oracles  : `verify_stage2_error_filter_gate`, `int_error_filter_receipt` & eval.     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY : Strict zero-`#[test]` Body boundary + `@body_contract`.                   | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Cross-Module Error -> DAR Ticket -> CheckReport -> Disk Log Flow | Z=0 PIPELINE ]-------------+ || [B.1] PIPELINE  ||
// || | DOC: WHAT - Wires `OmniDiagCode` -> `DarRepairTicket` -> `CheckReport::push_dar_issue` -> `StructuredLogRecord`.| || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Exercises genuine Rung 1 <-> Rung 3 collaboration + disk persistence inside `TempDirGuard`.         | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Builds a multi-issue report mixing advisory `Warn` and blocking `Error` DAR tickets cleanly.        | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Multi-Issue DAR Report & Scratch Disk Log Builders ([MIN/REQ]) ]----------------------------------- | || [B.1.1] PIPE_FN ||
// || | - - [ Group B.1.1.a: CheckReport DAR Aggregation & JSON/ASCII Disk Persistence ] - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Builds a multi-issue [`CheckReport`] wiring `Warn` and `Error` [`DarRepairTicket`]s together.
 */                                                                                                                  // | || [B.1] DOC_REP   ||
#[must_use]                                                                                                          // | || [B.1] MU_REP    ||
pub fn build_integrated_dar_report() -> CheckReport {                                                                // | || [B.1] FN_REP    ||
    let mut rep = CheckReport::default();                                                                            // | || [B.1] RP_0      ||
    let warn_code = OmniDiagCode::with_trunk(                                                                        // | || [B.1] RP_W0     ||
        DiagLevel::Warn, DiagDomain::Body, 310, Tryte5Trunk::Await,                                                  // | || [B.1] RP_W1     ||
    );                                                                                                               // | || [B.1] RP_WE     ||
    let warn_tkt = DarRepairTicket::new(                                                                             // | || [B.1] RP_WT0    ||
        warn_code, DiagCoord::in_block_room(3, "B.1", Some(42), Some(0)),                                            // | || [B.1] RP_WT1    ||
        DarRepairTier::Tier1Mechanical, "Wrap Zone-3 line", None,                                                    // | || [B.1] RP_WT2    ||
    );                                                                                                               // | || [B.1] RP_WTE    ||
    rep.push_dar_issue(Path::new("src/demo.rs"), Some(42), Severity::Warn, warn_tkt, "zone3 warn");                  // | || [B.1] RP_PW     ||
    let err_code = OmniDiagCode::error(DiagDomain::Metadata, 101);                                                   // | || [B.1] RP_EC     ||
    let err_tkt = DarRepairTicket::new(                                                                              // | || [B.1] RP_ET0    ||
        err_code, DiagCoord::in_block_room(1, "M.7", Some(12), Some(-1)),                                            // | || [B.1] RP_ET1    ||
        DarRepairTier::Tier2Semantic,                                                                                // | || [B.1] RP_ET2A   ||
        "Repair V2 seal witness",                                                                                    // | || [B.1] RP_ET2B   ||
        Some("omnicheck seal --verify".into()),                                                                      // | || [B.1] RP_ET2    ||
    );                                                                                                               // | || [B.1] RP_ETE    ||
    rep.push_dar_issue(Path::new("src/demo.rs"), Some(12), Severity::Error, err_tkt, "seal drift");                  // | || [B.1] RP_PE     ||
    rep                                                                                                              // | || [B.1] RP_RET    ||
}                                                                                                                    // | || [B.1] FN_REPE   ||
/**
 * Converts `report` issues into [`StructuredLogRecord`]s and persists ASCII + JSONL into `dir`.
 */                                                                                                                  // | || [B.1] DOC_LOG   ||
pub fn write_report_logs_to_scratch(dir: &TempDirGuard, report: &CheckReport) -> (String, String) {                  // | || [B.1] FN_LOG    ||
    let mut ascii_buf = String::new();                                                                               // | || [B.1] LG_A      ||
    let mut json_buf = String::new();                                                                                // | || [B.1] LG_J      ||
    for issue in &report.issues {                                                                                    // | || [B.1] LG_LP     ||
        let lvl = match issue.severity {                                                                             // | || [B.1] LG_LV0    ||
            Severity::Error => DiagLevel::Error,                                                                     // | || [B.1] LG_LV1    ||
            Severity::Warn => DiagLevel::Warn,                                                                       // | || [B.1] LG_LV2    ||
        };                                                                                                           // | || [B.1] LG_LVE    ||
        let rec = StructuredLogRecord {                                                                              // | || [B.1] LG_R0     ||
            level: lvl,                                                                                              // | || [B.1] LG_R1     ||
            target: issue.file.display().to_string(),                                                                // | || [B.1] LG_R2     ||
            line: issue.line,                                                                                        // | || [B.1] LG_R3     ||
            message: issue.message.clone(),                                                                          // | || [B.1] LG_R4     ||
            code: issue.diag_code,                                                                                   // | || [B.1] LG_R5     ||
            dar_ticket: issue.dar_ticket.clone(),                                                                    // | || [B.1] LG_R6     ||
        };                                                                                                           // | || [B.1] LG_RE     ||
        ascii_buf.push_str(&rec.format_ascii());                                                                     // | || [B.1] LG_PA     ||
        ascii_buf.push('\n');                                                                                        // | || [B.1] LG_PN     ||
        json_buf.push_str(&rec.format_json());                                                                       // | || [B.1] LG_PJ     ||
        json_buf.push('\n');                                                                                         // | || [B.1] LG_PJN    ||
    }                                                                                                                // | || [B.1] LG_LPE    ||
    let a_path = dir.write("dar_batch.log", ascii_buf.as_bytes());                                                   // | || [B.1] LG_WA     ||
    let j_path = dir.write("dar_batch.jsonl", json_buf.as_bytes());                                                  // | || [B.1] LG_WJ     ||
    let a_read = fs::read_to_string(a_path).unwrap_or_default();                                                     // | || [B.1] LG_RA     ||
    let j_read = fs::read_to_string(j_path).unwrap_or_default();                                                     // | || [B.1] LG_RJ     ||
    (a_read, j_read)                                                                                                 // | || [B.1] LG_RET    ||
}                                                                                                                    // | || [B.1] FN_LOGE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Adversarial Fault Vectors & Build-Mode Parity | Z=0 FAULT_VECTORS ]-------------------------+ || [B.2] FAULTS    ||
// || | DOC: WHAT - Synthesizes corrupted Tryte5 `242` codes and resolves active Mode A/B build diagnostic codes.       | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms corrupted codes withhold batons and Mode A/B build codes align with `cipher_seam`.         | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Pure constructors and const probes free of any private cipher literals.                             | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Corrupted Tryte5 Vector & Mode A/B Build Code Selector ([MIN/REQ]) ]------------------------------- | || [B.2.1] FAULT_FN||
// || | - - [ Group B.2.1.a: Bad-Tryte5 Trap & Active Build Probe Diagnostic ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/** Returns an adversarial out-of-band Tryte5 `242` [`OmniDiagCode`] (`E-CORE-0101`). */                             // | || [B.2] DOC_BAD   ||
#[must_use]                                                                                                          // | || [B.2] MU_BAD    ||
pub const fn sample_corrupted_tryte5_code() -> OmniDiagCode {                                                        // | || [B.2] FN_BAD    ||
    OmniDiagCode {                                                                                                   // | || [B.2] BAD_0     ||
        level: DiagLevel::Error,                                                                                     // | || [B.2] BAD_1     ||
        domain: DiagDomain::Core,                                                                                    // | || [B.2] BAD_2     ||
        subcode: 101,                                                                                                // | || [B.2] BAD_3     ||
        tryte5_trunk: 242,                                                                                           // | || [B.2] BAD_4     ||
    }                                                                                                                // | || [B.2] BAD_E     ||
}                                                                                                                    // | || [B.2] FN_BADE   ||
/** Returns active build-probe diagnostic (`I-SEAL-0001` in Mode A, `I-SEAL-0002` in Mode B). */                     // | || [B.2] DOC_BM    ||
#[must_use]                                                                                                          // | || [B.2] MU_BM     ||
pub const fn active_build_mode_diag() -> OmniDiagCode {                                                              // | || [B.2] FN_BM     ||
    if is_local_cipher_available() { DIAG_BUILD_MODA_PROCEED } else { DIAG_BUILD_MODB_AWAIT }                        // | || [B.2] BM_RET    ||
}                                                                                                                    // | || [B.2] FN_BME    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Stage-2 Gate, Stage-3 Receipt & Status Oracle | Z=0 ORACLE ]----------------------------------+ || [B.3] ORACLE    ||
// || | DOC: WHAT - Verifies Stage-2 filter gate, emits Stage-3 `CleanWaterFilterReceipt` (`0x0002`) & evals status.    | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Connects Stage-2 (`unit`) cleanly into Stage-3 (`integrated`) and Stage-4 (`system`) progression.   | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Gates `s1` on `screen_stage2_error_baseline()` and returns `tier_rank = FILTER_TIER_INTEGRATED`.    | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Stage-2 Gate, Stage-3 Receipt Synthesizer & Oracle ([MIN/REQ]) ]----------------------------------- | || [B.3.1] ORACLE_F||
// || | - - [ Group B.3.1.a: Clean Water Filter Stage-3 Error Receipt (`0x0002`) ] - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/** Returns `true` when Stage-2 error screen cleanly clears advancement into Stage-3. */                             // | || [B.3] DOC_SG    ||
#[must_use]                                                                                                          // | || [B.3] MU_SG     ||
pub fn verify_stage2_error_filter_gate() -> bool {                                                                   // | || [B.3] FN_SG     ||
    let prev = screen_stage2_error_baseline();                                                                       // | || [B.3] SG_PR     ||
    can_advance_filter_stage(&prev, FILTER_TIER_INTEGRATED)                                                          // | || [B.3] SG_RET    ||
}                                                                                                                    // | || [B.3] FN_SGE    ||
/** Synthesizes the Stage-3 Clean Water Filter receipt for `integrated::error` (`0x0002`). */                        // | || [B.3] DOC_FR    ||
#[must_use]                                                                                                          // | || [B.3] MU_FR     ||
pub fn int_error_filter_receipt() -> CleanWaterFilterReceipt {                                                       // | || [B.3] FN_FR     ||
    let s1 = if verify_stage2_error_filter_gate() { 1 } else { -1 };                                                 // | || [B.3] FR_S1     ||
    let rep = build_integrated_dar_report();                                                                         // | || [B.3] FR_RP     ||
    let bad_ps = codes_proof_sheet(Some(&sample_corrupted_tryte5_code()));                                           // | || [B.3] FR_BP     ||
    let s2 = if rep.verdict() == T4Verdict::Rollback && bad_ps.earned_baton == 0 { 1 } else { -1 };                  // | || [B.3] FR_S2     ||
    let bm = active_build_mode_diag();                                                                               // | || [B.3] FR_BM     ||
    let s3 = if bm.is_valid() && DIAG_DAR_EMPTY_HINT.is_valid() { 1 } else { -1 };                                   // | || [B.3] FR_S3     ||
    let hub = error_proof_sheet(ERROR_FULL_MASK);                                                                    // | || [B.3] FR_HB     ||
    let s4 = if hub.earned_baton != 0 && hub.t4_verdict >= 0 { 1 } else { -1 };                                      // | || [B.3] FR_S4     ||
    make_filter_receipt(                                                                                             // | || [B.3] FR_M0     ||
        FILTER_TIER_INTEGRATED,                                                                                      // | || [B.3] FR_M1     ||
        ERROR_FULL_MASK as u16,                                                                                      // | || [B.3] FR_M2     ||
        INT_ERROR_DIAG_LINKS,                                                                                        // | || [B.3] FR_M3     ||
        INT_ERROR_BATON_BIT,                                                                                         // | || [B.3] FR_M4     ||
        s1,                                                                                                          // | || [B.3] FR_M5     ||
        s2,                                                                                                          // | || [B.3] FR_M6     ||
        s3,                                                                                                          // | || [B.3] FR_M7     ||
        s4,                                                                                                          // | || [B.3] FR_M8     ||
    )                                                                                                                // | || [B.3] FR_ME     ||
}                                                                                                                    // | || [B.3] FN_FRE    ||
/** Evaluates the Stage-3 error integration oracle into [`IntErrorStatus`]. */                                       // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub fn eval_int_error_oracle() -> IntErrorStatus {                                                                   // | || [B.3] FN_EV     ||
    let rcpt = int_error_filter_receipt();                                                                           // | || [B.3] EV_RC     ||
    if rcpt.tier_rank != FILTER_TIER_INTEGRATED {                                                                    // | || [B.3] EV_H      ||
        IntErrorStatus::Halt                                                                                         // | || [B.3] EV_HR     ||
    } else if can_advance_filter_stage(&rcpt, FILTER_TIER_SYSTEM) {                                                  // | || [B.3] EV_P      ||
        IntErrorStatus::Proceed                                                                                    // ==| || [B.3] EV_PR     ||
    } else {                                                                                                         // | || [B.3] EV_R      ||
        IntErrorStatus::Rollback                                                                                     // | || [B.3] EV_RR     ||
    }                                                                                                                // | || [B.3] EV_E      ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Runs realistic error-to-log pipelines in temporary folders before Block 4 asserts.     : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Keeps `CheckReport` DAR aggregation, scratch JSONL persistence, and Stage-3      : || [B.4] INTERMED  ||
// ||   :   receipt synthesis cleanly in Block 3 so Block 4 owns every `#[test]` attribute (`no_leak=true`).            : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Tier-3 `rust_body.unit_test` proving monotone Tryte5 meets,    : || [B.4] ENGINE    ||
// ||   :   Mode A/B build code parity, and `FILTER_TIER_SYSTEM` Clean Water Filter progression (`0x0002`).             : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.unit_test | archetype=verification_probe | subsystems=3 | zero_deps=true       : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri                                                : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTRACT++||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Error Integration Bench | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Error Integration 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]-----------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.unit_test : Stage-3 `error <-> core` bench, Signal Triad, 4 `#[test]`s & 16B Proof Sheet.  | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 compile-time calipers pinning Rev 5, `0x0002`, seals & 12B/16B PODs.       | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `int_error_self_audit` verifying Rung-1 `error_self_audit` & Stage-2 gate.   | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `int_error_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP`.             | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Int Tests   : 4 live `#[test]` functions proving DAR report meet, disk logs & `0x0002`.    | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable 1x `int_error_proof_sheet` (16B POD, earned baton `0x0002`).      | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`archetype=rust_unit_suite`).          | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED (`0x0002`) | 0:AWAIT | -1:ROLLBACK (`E-TEST-0901/0902`) | NULL:HALT (`E-TEST-0903`).   | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (6 Compile-Time Calipers) | Z=0 CALIBERS ]----------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 6 compile-time calipers for Rev 5, `0x0002`, seals, Tryte5 bounds & 12B/16B POD sizes.        | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Fails compilation immediately if Rung-1/Rung-3 seals or suite POD sizes ever drift.                 | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluated at zero runtime cost by `rustc` before any Stage-3 `#[test]` executes.                    | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Seal, Baton, Tryte5 & POD Calipers ([MIN/REQ]) ]-------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Compile-Time Tier-3 Error Integration Invariants ] - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(                                                                                               // | || [A.1] REV_0     ||
    INT_ERROR_REV == 5 && INT_ERROR_BATON_BIT == 0x0002                                                              // | || [A.1] REV_1     ||
        && INT_ERROR_SECTIONS == 4 && INT_ERROR_TEST_COUNT == 4                                                      // | || [A.1] REV_2     ||
);                                                                                                                 // ==| || [A.1] REV_PIN   ||
const _: () = assert!(ERROR_SEALED == 1 && CORE_SEALED == 1 && INT_ERROR_STATIC_ASSERTS == 6);                     // ==| || [A.1] SLD_PIN   ||
const _: () = assert!(TRYTE5_TRUNK_MIN == 243 && TRYTE5_TRUNK_MAX == 255);                                         // ==| || [A.1] T5_PIN    ||
const _: () = assert!(std::mem::size_of::<IntErrorFlightCard>() == 12);                                            // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(std::mem::size_of::<IntErrorProofSheet>() == 16);                                            // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (IntErrorStatus::Proceed as i8) == 1 && (IntErrorStatus::Await as i8) == 0                                       // | || [A.1] T4_POS    ||
        && (IntErrorStatus::Rollback as i8) == -1 && (IntErrorStatus::Halt as i8) == -2                              // | || [A.1] T4_NEG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Suite Self-Audit) | Z=0 RUNTIME PROBE ]-------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `int_error_self_audit` verifying Rung-1 `error_self_audit` & Stage-2 Clean Water Filter gate.  | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guards against running Stage-3 integration over a broken Stage-2 unit screen.                       | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive check consumed 1x by `int_error_proof_sheet` and Block 4 `#[test]` verification.    | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Suite Self-Audit & Stage-2 Gate Probe ([MIN/REQ]) ]------------------------------------------------ | || [A.2.1] PROBE   ||
// || | - - [ Group A.2.1.a: Upstream Self-Audit & Stage-2 Gate Check ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Executes non-destructive Tier-3 suite self-audit across Rung-1 `error` and Stage-2 filter gate.
 *
 * # Errors
 * Returns `Err("[E-TEST-0903] ...")` if upstream self-audit fails, or `Err("[E-TEST-0902] ...")`
 * if the Stage-2 Clean Water Filter gate declines advancement.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn int_error_self_audit() -> Result<(), &'static str> {                                                          // | || [A.2] SELF      ||
    if error_self_audit().is_err() {                                                                                 // | || [A.2] SA_UP     ||
        return Err("[E-TEST-0903] integrated::error failed: src/error self-audit failed");                           // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_UPE    ||
    if !verify_stage2_error_filter_gate() {                                                                          // | || [A.2] SA_SG     ||
        return Err("[E-TEST-0902] integrated::error failed: Stage-2 error filter gate declined");                    // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_SGE    ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `int_error_triad_gate` (`Catch`/`Throw`/`Tripwire`) + 4-Signal Quad & `DAR_MAP`.               | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) when suite self-audit trips before reporting Stage-3 readiness upward.        | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `int_error_self_audit()` first, then returns `eval_int_error_oracle()`.                   | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Suite Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------ | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the Tier-3 `integrated::error` Signal Triad gate returning [`IntErrorStatus`].
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] TG_MU     ||
pub fn int_error_triad_gate() -> IntErrorStatus {                                                                    // | || [A.3] TRIAD_FN  ||
    if int_error_self_audit().is_err() {                                                                             // | || [A.3] GATE_WIRE ||
        return IntErrorStatus::Halt;                                                                                 // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    eval_int_error_oracle()                                                                                        // ==| || [A.3] EVAL_RET  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Integrated Error Signal Semantics                   | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_0x0002@R20 | A.2=stage2_gate@R10 | A.3=triad_gate@R15 | A.4=four_sec_tests@R5                | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Live Four-Section Integrated Error Tests | Z=0 INT_TESTS ]------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Executes 4 canonical Stage-3 `#[test]` cases proving DAR aggregation, log I/O & Mode A/B codes.     | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Proves Rung-1 diagnostics flow intact into Rung-3 `CheckReport` and scratch disk logs cleanly.      | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Executed directly via `cargo test --test integrated_tests error::` with zero test leaks outside B4. | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Integrated Error Test Functions ([STD]) ]--------------------------------------------- | || [A.4.1] UNIT_FNS||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[test]                                                                                                              // | || [A.4] T1_ATTR   ||
fn test_int_error_sec1_always_pass_dar_report_and_disk_logs() {                                                      // | || [A.4] SEC1_PASS ||
    assert!(verify_stage2_error_filter_gate());                                                                      // | || [A.4] T1_SG     ||
    let rep = build_integrated_dar_report();                                                                         // | || [A.4] T1_RP     ||
    let meta = OmniDiagCode::error(DiagDomain::Metadata, 101);                                                       // | || [A.4] T1_MT     ||
    assert_report_has_code(&rep, meta, "integrated_error_meta");                                                     // | || [A.4] T1_CD     ||
    assert!(rep.first_dar_ticket(meta).is_some());                                                                   // | || [A.4] T1_TK     ||
    assert_eq!(rep.error_count(), 1);                                                                                // | || [A.4] T1_EC     ||
    assert_eq!(rep.warning_count(), 1);                                                                              // | || [A.4] T1_WC     ||
    let g = TempDirGuard::new("int_error_logs");                                                                     // | || [A.4] T1_G      ||
    let (ascii_log, json_log) = write_report_logs_to_scratch(&g, &rep);                                              // | || [A.4] T1_LG     ||
    assert!(ascii_log.contains("E-META-0101") && ascii_log.contains("W-BODY-0310"));                                 // | || [A.4] T1_AS     ||
    assert!(json_log.contains("\"tryte5\":251") && json_log.contains("\"tryte5\":245"));                             // | || [A.4] T1_JS     ||
}                                                                                                                    // | || [A.4] T1_END    ||
#[test]                                                                                                              // | || [A.4] T2_ATTR   ||
fn test_int_error_sec2_never_fail_monotone_meet_and_escape() {                                                       // | || [A.4] SEC2_FAIL ||
    let mut rep = build_integrated_dar_report();                                                                     // | || [A.4] T2_RP     ||
    assert_eq!(rep.verdict(), T4Verdict::Rollback);                                                                  // | || [A.4] T2_V1     ||
    rep.push_warn(Path::new("src/late.rs"), Some(9), "trailing advisory never masks rollback");                      // | || [A.4] T2_PW     ||
    assert_eq!(rep.verdict(), T4Verdict::Rollback);                                                                  // | || [A.4] T2_V2     ||
    let bad_ps = codes_proof_sheet(Some(&sample_corrupted_tryte5_code()));                                           // | || [A.4] T2_BP     ||
    assert_proof_withheld(bad_ps.earned_baton, bad_ps.validity, "bad_t5");                                           // | || [A.4] T2_BW     ||
    let escaped = escape_json_ascii("line\"1\\\n\tctrl");                                                            // | || [A.4] T2_ES     ||
    assert!(!escaped.contains('\n') && escaped.contains("\\\"") && escaped.contains("\\n"));                         // | || [A.4] T2_EC     ||
}                                                                                                                    // | || [A.4] T2_END    ||
#[test]                                                                                                              // | || [A.4] T3_ATTR   ||
fn test_int_error_sec3_invariants_build_codes_and_mode_parity() {                                                    // | || [A.4] SEC3_INV  ||
    let active = active_build_mode_diag();                                                                           // | || [A.4] T3_BM     ||
    if is_local_cipher_available() {                                                                                 // | || [A.4] T3_MA     ||
        assert_eq!(active, DIAG_BUILD_MODA_PROCEED);                                                                 // | || [A.4] T3_MA1    ||
    } else {                                                                                                         // | || [A.4] T3_MB     ||
        assert_eq!(active, DIAG_BUILD_MODB_AWAIT);                                                                   // | || [A.4] T3_MB1    ||
    }                                                                                                                // | || [A.4] T3_ME     ||
    for code in [                                                                                                    // | || [A.4] T3_L0     ||
        DIAG_BUILD_MODA_PROCEED, DIAG_BUILD_MODB_AWAIT, DIAG_BUILD_BAD_SUFFIX,                                       // | || [A.4] T3_L1     ||
        DIAG_BUILD_DIR_COLLIDE, DIAG_BUILD_PATH_TRAVERSAL, DIAG_BUILD_PREFLIGHT_HALT,                                // | || [A.4] T3_L2     ||
    ] {                                                                                                              // | || [A.4] T3_L3     ||
        assert!(code.is_valid(), "build code must stay valid: {}", code.format_tag());                               // | || [A.4] T3_L4     ||
    }                                                                                                                // | || [A.4] T3_LE     ||
    assert_eq!(INT_ERROR_MODULE_ID, "omnicode.track7.validator.omnicheck.tests.integrated.error");                   // | || [A.4] T3_ID     ||
}                                                                                                                    // | || [A.4] T3_END    ||
#[test]                                                                                                              // | || [A.4] T4_ATTR   ||
fn test_int_error_sec4_emergence_receipt_proof_and_readiness() {                                                     // | || [A.4] SEC4_EMER ||
    let rcpt = int_error_filter_receipt();                                                                           // | || [A.4] T4_RC     ||
    assert_eq!(rcpt.tier_rank, FILTER_TIER_INTEGRATED);                                                              // | || [A.4] T4_TR     ||
    assert_eq!(rcpt.earned_baton, INT_ERROR_BATON_BIT);                                                              // | || [A.4] T4_BT     ||
    assert!(can_advance_filter_stage(&rcpt, FILTER_TIER_SYSTEM));                                                    // | || [A.4] T4_ADV    ||
    let ps = int_error_proof_sheet();                                                                                // | || [A.4] T4_PS     ||
    let card = int_error_flight_card();                                                                              // | || [A.4] T4_FC     ||
    assert_proof_released(ps.earned_baton, ps.validity, ps.t4_verdict, "int_error_proof");                           // | || [A.4] T4_PR     ||
    assert_eq!(int_error_triad_gate(), IntErrorStatus::Proceed);                                                     // | || [A.4] T4_TG     ||
    assert_eq!(project_int_error_double_rail(&card), "CLEAR:PROCEED");                                               // | || [A.4] T4_DR     ||
    assert_eq!(commit_int_error_verdict(&card), Ok(INT_ERROR_BATON_BIT));                                            // | || [A.4] T4_CM     ||
    assert!(is_int_error_ready() && int_error_status() == "READY");                                                  // | || [A.4] T4_RDY    ||
}                                                                                                                    // | || [A.4] T4_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Tier-3 Error Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]--------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `IntErrorProofSheet` evaluating Sec 1..Sec 4 once (`1x`) + `0x0002` relay.          | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Hands Block 5 one verified Stage-3 POD without repeating upstream error checks per query.           | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `C.1` (`int_error_flight_card`) & `C.4` (`commit_int_error_verdict`).        | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Integrated Error Proof Sheet Synthesizer ([STD]) ]----------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `int_error_proof_sheet` & Baton Interlock ] - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates Tier-3 `integrated::error` criteria once (`1x`) into [`IntErrorProofSheet`].
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn int_error_proof_sheet() -> IntErrorProofSheet {                                                               // | || [A.5] FN_PS     ||
    let sec1: i8 = if INT_ERROR_REV == 5 && ERROR_SEALED == 1 && CORE_SEALED == 1                                    // | || [A.5] PS_S1A    ||
        && verify_stage2_error_filter_gate()                                                                         // | || [A.5] PS_S1B    ||
    {                                                                                                                // | || [A.5] PS_S1C    ||
        1                                                                                                            // | || [A.5] PS_S1D    ||
    } else {                                                                                                         // | || [A.5] PS_S1E    ||
        -2                                                                                                           // | || [A.5] PS_S1F    ||
    };                                                                                                               // | || [A.5] PS_S1     ||
    let sec2: i8 = if int_error_self_audit().is_ok() { 1 } else { -2 };                                              // | || [A.5] PS_S2     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 {                                                                         // | || [A.5] PS_S3A    ||
        eval_int_error_oracle() as i8                                                                                // | || [A.5] PS_S3B    ||
    } else {                                                                                                         // | || [A.5] PS_S3C    ||
        IntErrorStatus::Halt as i8                                                                                   // | || [A.5] PS_S3D    ||
    };                                                                                                               // | || [A.5] PS_S3E    ||
    let sec4: i8 = if sec1 > 0 && sec2 > 0 && sec3 >= 0 && INT_ERROR_SEALED == 1 {                                   // | || [A.5] PS_S4A    ||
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
        903                                                                                                          // | || [A.5] PS_E3     ||
    } else {                                                                                                         // | || [A.5] PS_E4     ||
        902                                                                                                          // | || [A.5] PS_E5     ||
    };                                                                                                               // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (INT_ERROR_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                  // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    IntErrorProofSheet {                                                                                             // | || [A.5] PS_LIT    ||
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
// ||   : For Everyday Builders: Runs all four check groups automatically so error-log pipelines stay trustworthy.      : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pins 6 static calipers, `int_error_self_audit`, Signal Triad, 4 `#[test]` cases  : || [A.6] INTERMED  ||
// ||   :   & executable `int_error_proof_sheet` inside Block 4 certifying Stage-3 error integration (`0x0002`).        : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Tier-3 `rust_unit_suite` proving `error <-> core` DAR flow,    : || [A.6] ENGINE    ||
// ||   :   scratch JSONL persistence, Mode A/B build code parity, and Stage-4 `FILTER_TIER_SYSTEM` handoff readiness.  : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Suite Readiness : `int_error_flight_card`, `is_int_error_ready` & status port.      | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors  : Live Double-Rail & Tryte5 projectors + 4 safe-stop exits.         | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Suite Seal      : `INT_ERROR_MODULE_ID`, `INT_ERROR_SEALED` & Block 4 A.5 ref.      | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate     : `can_commit_int_error`, `commit_int_error_verdict` & contract.    | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd  : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Suite Flight Card & Readiness Port (`main()` [OMITTED]) | Z=0 EXEC ]---------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Populates 12B `IntErrorFlightCard` & publishes `is_int_error_ready` & `int_error_status`.           | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives `tests/integrated/main.rs` one O(1) readiness port for Stage-3 error integration (`0x0002`).  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Block 4 `int_error_proof_sheet()` once (`1x`) without repeating upstream checks.          | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Suite Flight Card & Readiness Handshake ([MIN/REQ]) ]---------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Rollup & Status Port ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * Populates a 12-byte stack [`IntErrorFlightCard`] from [`int_error_proof_sheet`] (`1x`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn int_error_flight_card() -> IntErrorFlightCard {                                                               // | || [C.1] FN_FC     ||
    let ps = int_error_proof_sheet();                                                                                // | || [C.1] FC_PS     ||
    IntErrorFlightCard {                                                                                             // | || [C.1] FC_LIT    ||
        static_asserts: INT_ERROR_STATIC_ASSERTS,                                                                    // | || [C.1] FC_SA     ||
        unit_tests: INT_ERROR_TEST_COUNT,                                                                            // | || [C.1] FC_UT     ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        sections: INT_ERROR_SECTIONS,                                                                                // | || [C.1] FC_SEC    ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `integrated::error` earns its Stage-3 baton (`0x0002`).
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_int_error_ready() -> bool {                                                                                // | || [C.1] FN_RDY    ||
    int_error_proof_sheet().earned_baton != 0                                                                        // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for Tier-3 error integration diagnostics.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn int_error_status() -> &'static str {                                                                          // | || [C.1] FN_STS    ||
    if is_int_error_ready() { "READY" } else { "UNAVAILABLE" }                                                       // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || | NOTE (Test Harness): Custom `fn main()` is intentionally [OMITTED]; `cargo test` drives Block 4 `#[test]`s.     | || [C.1] OMIT_NOTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Live Double-Rail DAR Projectors | Z=0 PROJECT ]--------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `IntErrorFlightCard` onto 4 safe-stop T4 exits, Double-Rail labels & Tryte5 octets.        | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `error <-> core` DAR integration faults legible before Tier-4 binary tests execute.           | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors reverse-walk `Closing <-- Audit <-- Rung 1/3` onto `CLEAR/THROW/TRIP`.             | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live Projectors ([MIN/REQ]) ]----------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Reverse-Walk Rails & Projection Functions ] - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Stage-3 error pipeline earns baton `0x0002`, 8 links -> Tier-4 system gate open )   | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Integrated error suite resting calmly at Tryte5 245 pending review )                | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( DAR meet or log pipeline fault -> `E-TEST-0901/0902` back to failing seam )         | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken caliper or upstream self-audit halts closed at `E-TEST-0903` Tryte5 243 )    | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects an [`IntErrorFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` label.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_int_error_double_rail(card: &IntErrorFlightCard) -> &'static str {                              // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (IntErrorStatus::Halt as i8) {                                        // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (IntErrorStatus::Rollback as i8) {                                                    // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (IntErrorStatus::Await as i8) {                                                       // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects an [`IntErrorFlightCard`] onto its Tryte5 sentinel octet (`243..=246`).
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_int_error_tryte5(card: &IntErrorFlightCard) -> u8 {                                             // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= (IntErrorStatus::Halt as i8) {                                        // | || [C.2] PT5_H     ||
        Tryte5Trunk::Halt.as_u8()                                                                                    // | || [C.2] PT5_HR    ||
    } else if card.micro_si == (IntErrorStatus::Rollback as i8) {                                                    // | || [C.2] PT5_R     ||
        Tryte5Trunk::Rollback.as_u8()                                                                                // | || [C.2] PT5_RR    ||
    } else if card.micro_si == (IntErrorStatus::Await as i8) {                                                       // | || [C.2] PT5_A     ||
        Tryte5Trunk::Await.as_u8()                                                                                   // | || [C.2] PT5_AR    ||
    } else {                                                                                                         // | || [C.2] PT5_P     ||
        Tryte5Trunk::Proceed.as_u8()                                                                               // ==| || [C.2] PT5_PR    ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Suite Identity Seal & Earned Baton | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `INT_ERROR_MODULE_ID` matching Block 1 `@id` and `INT_ERROR_SEALED` baton (`1`).          | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Lets `tests/integrated/main.rs` anchor Rung-1 Stage-3 integration at compile time (`0x0002`).       | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Suite Identity Constant & Baton Pin ([MIN/REQ]) ]-------------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Suite ID & Seal Baton ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/** Canonical dot-separated identity matching Block 1 `@id` for `tests.integrated.error`. */                         // | || [C.3] DOC_ID    ||
pub const INT_ERROR_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.tests.integrated.error";                  // | || [C.3] SEAL_ID   ||
/** Earned compile-time verification baton certifying Tier-3 error integration closure (`1`). */                     // | || [C.3] DOC_SLD   ||
pub const INT_ERROR_SEALED: u32 = 1;                                                                               // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Suite Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in `const fn` (`can_commit_int_error` & `commit_int_error_verdict`).            | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases Rung-1 Stage-3 baton `0x0002` ONLY when all 4 sections clear with zero padding drift.      | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_int_error` checks 12B POD pins; `commit_int_error_verdict` emits `Ok(0x0002)`.          | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Stage-3 Baton Emitter ([STD]) ]--------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On Predicate & Atomic Stage-3 Error Gate ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release Stage-3 `0x0002`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_int_error(card: &IntErrorFlightCard) -> bool {                                               // | || [C.4] FN_CAN    ||
    INT_ERROR_SEALED == 1                                                                                            // | || [C.4] CAN_SLD   ||
        && !INT_ERROR_MODULE_ID.is_empty()                                                                           // | || [C.4] CAN_ID    ||
        && card.static_asserts == INT_ERROR_STATIC_ASSERTS                                                           // | || [C.4] CAN_SA    ||
        && card.unit_tests == INT_ERROR_TEST_COUNT                                                                   // | || [C.4] CAN_UT    ||
        && card.sections == INT_ERROR_SECTIONS                                                                       // | || [C.4] CAN_SEC   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (IntErrorStatus::Await as i8)                                                            // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_int_error`] before releasing Stage-3 baton `0x0002`.
 *
 * # Errors
 * Returns `Err("E-TEST-0903")` on halt or `Err("E-TEST-0901")` on rollback.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_int_error_verdict(                                                                               // | || [C.4] FN_CMT0   ||
    card: &IntErrorFlightCard,                                                                                       // | || [C.4] FN_CMT1   ||
) -> Result<u32, &'static str> {                                                                                     // | || [C.4] FN_CMT    ||
    if !can_commit_int_error(card) {                                                                                 // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (IntErrorStatus::Halt as i8) {                                    // | || [C.4] CMT_H     ||
            return Err("E-TEST-0903");                                                                               // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        return Err("E-TEST-0901");                                                                                   // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(INT_ERROR_BATON_BIT)                                                                                        // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to DAR triage.         | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.unit_test | archetype=rust_test_suite | role=unit_test_suite               | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=test_harness | flight_card=true | readiness_probe=true | module_id=true            | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms error diagnostics, repair cards & saved logs work cleanly across modules.     : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Feeds 12B `IntErrorFlightCard` from Block 4 `A.5` (`1x`), projects               : || [C.5] INTERMED  ||
// ||   :   Double-Rail/Tryte5 & releases Stage-3 baton `0x0002` (`8` coded links) cleanly toward `system_tests`.       : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Tier-3 Clean Water Filter error integration closing `error <-> core`    : || [C.5] ENGINE    ||
// ||   :   DAR flow and Mode A/B build code parity with ALGO-02 V2 3rd key witness ahead of Tier-4 binary trials.      : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Stage-3 `error <-> core` pipeline earns `0x0002` (`8` links); Tier-4 open. : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Integrated error suite pauses calmly at Tryte5 245 without mutating disks. : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : DAR meet or log pipeline drift routes back via `E-TEST-0901/0902`.         : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken caliper or upstream self-audit halts closed via `E-TEST-0903`.      : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Exodus 8:1 (open:WEB) [C7.10[--0-0]]                                                     : || [C.5] 3RD_KEY   ||
// ||   :   "Yahweh spoke to Moses, Go in to Pharaoh, and tell him, "This is what Yahweh says,                          : || [C.5] 3RD_TXT   ||
// ||   :    'Let my people go, that they may serve me."                                                                : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
