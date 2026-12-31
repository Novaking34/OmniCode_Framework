// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Tier-4 Error System E2E Suite (`0x0002`)| [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, Tier-4 live binary chassis & seams.       | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust System-Test Identity ] - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omnicheck/tests/system/error/mod.rs                                                    | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.tests.system.error                                           | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Verification Floor - Tier-4 System Live Error & JSON Telemetry Suite (`0x0002`)          | || [M.2] LAYER     ||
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
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Process Seams ([MIN/REQ]) ]--------------------------------- | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Track 7 Verification Floor (`system_tests` Stage-4 Error Subprocess Suite)              | || [M.4] SYSTEM    ||
// || | @role          Spawn Live `omnicheck`/`omnitool` Binaries Proving Self-Audit, JSON & Verbosity Polarity         | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Tier-4 System Suite)                              | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(P) compiled CLI subprocess verification (`0x0002` Stage-4 error baton)                         | || [M.5] SCALE     ||
// || | @format        rust_vault_unit_test                                                                             | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 (subprocess) | IDEAL=4 (4-sec suite) | MAX=16B CleanWaterFilterReceipt    | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests class:rust_metadata.unit_test schema_tier:standard                                  | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         spawns: omnicheck & omnitool | mounted_by: tests/system/main.rs | uses: common                   | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Gates Sec 1 on Stage-3 Clean Water Filter receipt before spawning live CLI subprocesses.      | || [M.6] INVAR 2   ||
// || |                3. Uses read-only repo checks and isolated `TempDirGuard` traps with zero workspace mutation.    | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Numbers 35:30                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "Whoso killeth any person, the murderer shall be put to death by the mouth of witnesses: but one witness    : || [Z:-1] KJV_TXT  ||
// ||   :    shall not testify against any person to cause him to die."                                                 : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web John 8:18                                                                                      : || [Z:-1] WEB (+1) ||
// ||   :   "I am one who testifies about myself, and the Father who sent me testifies about me."                       : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C20.15[--0+-]] (Numbers 35:30) | [C108.155[0++-+]] (John 8:18) dual-witness coordinates       : || [Z:-1] ANCHOR   ||
// ||   : @principle     Live compiled binaries testify via POSIX exit codes, JSON verdicts, and self-audit witnesses   : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:e9e136304b15bbf03cc28ffc:49dd3443b6dccc4a7abecc2c2e20ec4fe5faeb5d62fdac6b      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Runs the real `omnicheck` and `omnitool` programs to prove self-audit, JSON reports, : || [M.8] HUMAN     ||
// ||   :     bad-argument rejections, and quiet/verbose/summary output flags behave honestly from the shell.           : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Spawns compiled binaries via `common::run_bin`, verifying `self-audit`, JSON   : || [M.8] INTERMED  ||
// ||   :     error verdicts on `TempDirGuard` faults, and `-q`/`-v`/`-s` polarity while emitting Stage-4 `0x0002`.     : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Tier-4 Clean Water Filter error E2E suite gating on Stage-3           : || [M.8] ENGINE    ||
// ||   :     `screen_stage3_error_baseline()` and certifying real OS exit codes (`0`/`1`) and JSON T4 telemetry.       : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.unit_test | modules=10 | tags=24 | seal=V2 | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, system-suite ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Tier-4 Error System Harness       | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Suite Doc | O.2 Imports | O.3 Pins | O.4 Card & Proof | O.5 Model | O.6 Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Tier-4 Error System Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.unit_test : External Tier-4 system suite spawning live `omnicheck`/`omnitool` binaries. | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Suite Rustdoc       : Multi-line `/*! ... */` header with `[T/I/E-TEST-1000..1003]`.       | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Crate Public Imports: Curated imports from `common` and `omnicheck::error`.                | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Vector & Rung Pins  : Rev 5, `0x0002` baton, Stage-4 tier, 4 sections & 6 static asserts.  | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Status & Proof PODs : `SysErrorStatus`, 12B FlightCard & 16B ProofSheet.                   | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Suite Multi-Line Rustdoc & Tier-4 Error Diagnostics | Z=0 THRESHOLD ]----------------------------------+ || [O.1] SUITE_DOC ||
// || | DOC: WHAT - Documents the Tier-4 `system::error` live CLI subprocess suite (`[T/I/E-TEST-1000..1003]`).         | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives `cargo doc` and DAR agents exact process-boundary contracts before spawning executables.      | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A `/*! ... */` multi-line doc block cleanly inside `O.1.1`.                           | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Suite Documentation ([MIN/REQ]) ]------------------------------------------------ | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Suite Scope, Diagnostic Codes & Stage-3 Clean Water Filter Gate ] - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Tier-4 System E2E suite spawning compiled `omnicheck` & `omnitool` error-telemetry commands.
 *
 * # Diagnostic & DAR Suite Codes
 * - `[T-TEST-1000 | Tryte5 246/0xF6 Proceed    | +1:PROCEED]`: Live CLI self-audit & JSON ok.
 * - `[I-TEST-1000 | Tryte5 245/0xF5 Await      | 0:AWAIT   ]`: Subprocess suite at standby.
 * - `[E-TEST-1001 | Tryte5 244/0xF4 Rollback   | -1:ROLLBACK]`: Live CLI exit or output drift.
 * - `[E-TEST-1002 | Tryte5 251/0xFB TrapParity | -1:ROLLBACK]`: Stage-3 filter gate declined.
 * - `[E-TEST-1003 | Tryte5 243/0xF3 Halt       | NULL:HALT ]`: Suite self-audit or caliper halt.
 *
 * # Clean Water Filter Stage-4 Gate
 * Gates Sec 1 on `screen_stage3_error_baseline()` and emits a Stage-4 receipt (`0x0002`) closing
 * Rung-1 `error` end-to-end verification across real OS processes.
 */                                                                                                                  // | || [O.1] DOC_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-Dep Public Crate Import Firewall | Z=0 FIREWALL ]-------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits `crate::common` subprocess harness and `omnicheck::error` seals/trunks.                      | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Tier-4 error process checks strictly scoped to live binary runs and Stage-3 baseline gates.   | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports confined strictly to `O.2.1` with zero leakage into Blocks 3, 4, or 5.       | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Workbench Subprocess & Error Seal Bindings ([MIN/REQ]) ]------------------------------------------- | || [O.2.1] TARGET  ||
// || | - - [ Group O.2.1.a: Stage-3 Gate, `run_bin` & Rung-1 Error Seals ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use crate::common::{                                                                                                 // | || [O.2] USE_W0    ||
    CleanWaterFilterReceipt, FILTER_TIER_SYSTEM, TempDirGuard, assert_proof_released,                                // | || [O.2] USE_W1    ||
    can_advance_filter_stage, make_filter_receipt, resolve_bin, run_bin, sample_non_ascii_bytes,                     // | || [O.2] USE_W2    ||
    screen_stage3_error_baseline,                                                                                    // | || [O.2] USE_W3    ||
};                                                                                                                   // | || [O.2] USE_WE    ||
use omnicheck::error::{ERROR_CRATE_BATON_RUNG1, ERROR_SEALED, Tryte5Trunk, error_self_audit};                      // ==| || [O.2] USE_ER    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Suite Revision, Baton & Quota Pins | Z=0 PINS ]----------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, Stage-4 error baton `0x0002`, 6 links, 4 sections, 4 tests & 6 static asserts.         | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Tier-4 error subprocess constants aligned with `tests/system/main.rs` (`0x003E`).             | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified statically in Block 4 `A.1` before any live CLI subprocess spawns.                         | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Baton & 4-Section Test Quotas ([MIN/REQ]) ]---------------------------------------------- | || [O.3.1] VECTORS ||
// || | - - [ Group O.3.1.a: Tier-4 Error System Suite Constants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/** Tier-4 `system::error` suite ABI revision pin (`Rev 5`). */                                                      // | || [O.3] DOC_REV   ||
pub const SYS_ERROR_REV: u32 = 5;                                                                                  // ==| || [PIN] REV=5     ||
/** Rung-1 baton bit certified by this Tier-4 system suite (`0x0002`). */                                            // | || [O.3] DOC_BTN   ||
pub const SYS_ERROR_BATON_BIT: u32 = ERROR_CRATE_BATON_RUNG1;                                                      // ==| || [PIN] BTN=0002  ||
/** Coded diagnostic links verified by this Stage-4 error subprocess suite (`6`). */                                 // | || [O.3] DOC_LNK   ||
pub const SYS_ERROR_DIAG_LINKS: u16 = 6;                                                                           // ==| || [PIN] LINKS=6   ||
/** Count of canonical ontological sections (`4`). */                                                                // | || [O.3] DOC_SEC   ||
pub const SYS_ERROR_SECTIONS: u8 = 4;                                                                              // ==| || [PIN] SECS=4    ||
/** Count of live `#[test]` functions hosted in Block 4 `A.4` (`4`). */                                              // | || [O.3] DOC_TST   ||
pub const SYS_ERROR_TEST_COUNT: u32 = 4;                                                                           // ==| || [PIN] TESTS=4   ||
/** Count of compile-time static calipers pinned in Block 4 `A.1` (`6`). */                                          // | || [O.3] DOC_SA    ||
pub const SYS_ERROR_STATIC_ASSERTS: u32 = 6;                                                                       // ==| || [PIN] ASSRT=6   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Quad-State Status, 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]-----------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `SysErrorStatus`, 12B `SysErrorFlightCard` & 16B `SysErrorProofSheet` PODs.                 | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Provides uniform stack-only C-ABI telemetry for Tier-4 error subprocess readiness.                  | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(i8)]` enum + `#[repr(C)]` zero-padding PODs pinned statically in Block 4 `A.1`.             | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: System Error Status Enum & Proof PODs ([STD]) ]---------------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: SysErrorStatus, 12B Flight Card & 16B Proof Sheet ] - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/** Quad-state T4 outcome for the Tier-4 `system::error` verification suite (`+1/0/-1/-2`). */                       // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum SysErrorStatus {                                                                                            // | || [O.4] ST_DEF    ||
    /** Live CLI self-audit, JSON, fault exit & Stage-3 gate cleared (`+1:PROCEED`). */                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Suite resting calmly at standby (`0:AWAIT`). */                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** Live binary output, exit code or filter receipt drifted (`-1:ROLLBACK`). */                                  // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Caliper or self-audit tripwire fired (`NULL:HALT`). */                                                       // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/** Fixed 12-byte `#[repr(C)]` zero-padding Tier-4 Error System Flight Card POD. */                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct SysErrorFlightCard {                                                                                      // | || [O.4] FC_DEF    ||
    /** Count of static assertions pinned in Block 4 (`6`). */                                                       // | || [O.4] FC_F1     ||
    pub static_asserts: u32,                                                                                         // | || [POD] ASSERTS   ||
    /** Count of live `#[test]` functions hosted in Block 4 (`4`). */                                                // | || [O.4] FC_F2     ||
    pub unit_tests: u32,                                                                                             // | || [POD] TESTS     ||
    /** Macro CPI- rail ground clarity (`+1` clear, `-2` trip). */                                                   // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /** Micro -SI rail verdict (`+1/0/-1/-2` matching [`SysErrorStatus`]). */                                        // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /** Ontological sections exercised (`4`). */                                                                     // | || [O.4] FC_F5     ||
    pub sections: u8,                                                                                                // | || [POD] SECS      ||
    /** Explicit zero alignment tail locking exact 12-byte ABI size (`0`). */                                        // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/** Fixed 16-byte `#[repr(C)]` zero-padding Tier-4 Error System Proof Sheet POD. */                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct SysErrorProofSheet {                                                                                      // | || [O.4] PS_DEF    ||
    /** Earned Stage-4 baton `(0x0002 << 16) | (sound << 8) | mask`, or `0` on failure. */                           // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Bitmask of satisfied Block 4 criteria (`0x000F` when all 4 pass). */                                         // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MASK   ||
    /** DAR escalation subcode (`0` none, `1002` rollback, `1003` halt). */                                          // | || [O.4] PS_F3     ||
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
// ||   : For Everyday Builders: Runs the actual CLI binaries so error codes and JSON outputs are proven end to end.    : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Locks `SYS_ERROR_BATON_BIT = 0x0002`, `run_bin` imports, and 12B/16B PODs        : || [O.5] INTERMED  ||
// ||   :   ahead of Block 3 live subprocess probes and Block 4 four-section `#[test]` verifications.                   : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Tier-4 Clean Water Filter error leaf chaining Stage-3 baseline gates    : || [O.5] ENGINE    ||
// ||   :   into live OS process telemetry (`self-audit`, `-f=json`, `-q/-v/-s`, non-zero exits) with zero mutation.    : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.unit_test | zero_deps=true | zero_unsafe=true | repr_c=true                : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Live Error CLI Probes & Stage-4 Oracle    | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Self-Audit & JSON | [B.2] Fault & Verbosity | [B.3] Oracle | [B.4] WHY/Gate  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] rust_body.unit_test : Compiled CLI error-telemetry probes & Stage-4 Clean Water Filter oracle.        | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Self-Audit & JSON: `run_live_self_audit_and_json` spawning `omnicheck` & `omnitool`.         | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Fault/Verbosity  : `run_fault_json_and_bad_arg` & `run_verbosity_polarity_probes`.           | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Stage-4 Oracle   : `verify_stage3_error_filter_gate`, `sys_error_filter_receipt` & eval.     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY : Strict zero-`#[test]` Body boundary + `@body_contract`.                   | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Live `omnicheck self-audit` & `omnitool -f=json` Probes | Z=0 LIVE_CLI ]----------------------+ || [B.1] CLI_PROBES||
// || | DOC: WHAT - Spawns compiled `omnicheck self-audit` and `omnitool check -f=json self-audit`.                     | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Confirms both compiled executables exit `0` and emit clean T4 `+1:PROCEED` telemetry.               | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Invokes `common::run_bin` from `omnicode/` returning `(code, stdout, stderr)` tuples cleanly.       | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Live Self-Audit & JSON Subprocess Probes ([MIN/REQ]) ]--------------------------------------------  | || [B.1.1] CLI_FNS ||
// || | - - [ Group B.1.1.a: `omnicheck self-audit` & `omnitool check -f=json self-audit` ] - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Spawns live `omnicheck self-audit` and `omnitool check -f=json self-audit`.
 *
 * Returns `((omni_code, omni_stdout), (tool_code, tool_stdout))`.
 */                                                                                                                  // | || [B.1] DOC_SA    ||
#[must_use]                                                                                                          // | || [B.1] MU_SA     ||
pub fn run_live_self_audit_and_json() -> ((i32, String), (i32, String)) {                                            // | || [B.1] FN_SA     ||
    let (c1, o1, _) = run_bin("omnicheck", &["self-audit"]);                                                         // | || [B.1] SA_1      ||
    let (c2, o2, _) = run_bin("omnitool", &["check", "-f=json", "self-audit"]);                                      // | || [B.1] SA_2      ||
    ((c1, o1), (c2, o2))                                                                                             // | || [B.1] SA_RET    ||
}                                                                                                                    // | || [B.1] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Hostile CLI Fault JSON, Bad Args & Verbosity Polarity Probes | Z=0 FAULT_CLI ]--------------+ || [B.2] FAULTS    ||
// || | DOC: WHAT - Spawns bad-arg rejection, `-f=json` fault file rollback & `-q`/`-v`/`-s` polarity checks.           | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves compiled error handling fails closed on unknown flags & reports JSON `-1:ROLLBACK`.          | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Writes one isolated non-ASCII `.rs` file in `TempDirGuard` and inspects live process exit codes.    | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Fault JSON, Unknown Flag & Polarity Subprocess Probes ([MIN/REQ]) ]-------------------------------  | || [B.2.1] FLT_FNS ||
// || | - - [ Group B.2.1.a: Unknown Flag Trap, JSON Fault Verdict & `-q/-v/-s` Polarity ] - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Spawns unknown-command rejection and `-f=json` on a non-ASCII scratch file in `dir`.
 *
 * Returns `(bad_arg_exit_code, fault_json_exit_code, fault_json_stdout)`.
 */                                                                                                                  // | || [B.2] DOC_FJ    ||
#[must_use]                                                                                                          // | || [B.2] MU_FJ     ||
pub fn run_fault_json_and_bad_arg(dir: &TempDirGuard) -> (i32, i32, String) {                                        // | || [B.2] FN_FJ     ||
    let (bad_code, _, _) = run_bin("omnicheck", &["--unknown-nonexistent-flag"]);                                    // | || [B.2] FJ_BAD    ||
    let fault_path = dir.write("fault_non_ascii.rs", sample_non_ascii_bytes());                                      // | || [B.2] FJ_WR     ||
    let fp = fault_path.display().to_string();                                                                       // | || [B.2] FJ_FP     ||
    let (flt_code, flt_out, _) = run_bin("omnicheck", &["-f=json", "rust", &fp]);                                    // | || [B.2] FJ_RUN    ||
    (bad_code, flt_code, flt_out)                                                                                    // | || [B.2] FJ_RET    ||
}                                                                                                                    // | || [B.2] FN_FJE    ||
/**
 * Spawns `omnicheck` in `-q` (quiet), `-s` (summary), and `-v` (verbose) on `.cargo/config.toml`.
 *
 * # Arguments
 * None (targets live `omnicode/.cargo/config.toml` from `omnicode/`).
 *
 * # Returns
 * `((quiet_code, quiet_out), (summary_code, summary_out), (verbose_code, verbose_out))`.
 *
 * # Panics & Invariants
 * Panics only if spawning the compiled `omnicheck` binary fails; keeps polarity checks fast
 * without repeating full 169-file `self-audit` sweeps three extra times.
 *
 * # Diagnostic & DAR Codes
 * - Verifies clean `+1:PROCEED` verbosity scaling (`0` errors across `-q`, `-s`, and `-v`).
 */                                                                                                                  // | || [B.2] DOC_VP    ||
#[must_use]                                                                                                          // | || [B.2] MU_VP     ||
pub fn run_verbosity_polarity_probes() -> ((i32, String), (i32, String), (i32, String)) {                            // | || [B.2] FN_VP     ||
    let (cq, oq, _) = run_bin("omnicheck", &["-q", "toml", ".cargo/config.toml"]);                                   // | || [B.2] VP_Q      ||
    let (cs, os, _) = run_bin("omnicheck", &["-s", "toml", ".cargo/config.toml"]);                                   // | || [B.2] VP_S      ||
    let (cv, ov, _) = run_bin("omnicheck", &["-v", "toml", ".cargo/config.toml"]);                                   // | || [B.2] VP_V      ||
    ((cq, oq), (cs, os), (cv, ov))                                                                                   // | || [B.2] VP_RET    ||
}                                                                                                                    // | || [B.2] FN_VPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Stage-3 Gate, Stage-4 Receipt & Status Oracle | Z=0 ORACLE ]----------------------------------+ || [B.3] ORACLE    ||
// || | DOC: WHAT - Verifies Stage-3 filter gate, emits Stage-4 `CleanWaterFilterReceipt` (`0x0002`) & evals status.    | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Connects Stage-3 (`integrated`) cleanly into Stage-4 (`system`) Clean Water Filter capstone.        | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Gates `s1` on `screen_stage3_error_baseline()` and confirms compiled binaries exist on disk.        | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Stage-3 Gate, Stage-4 Receipt Synthesizer & Oracle ([MIN/REQ]) ]----------------------------------- | || [B.3.1] ORACLE_F||
// || | - - [ Group B.3.1.a: Clean Water Filter Stage-4 Error Receipt (`0x0002`) ] - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/** Returns `true` when Stage-3 error screen cleanly clears advancement into Stage-4. */                             // | || [B.3] DOC_SG    ||
#[must_use]                                                                                                          // | || [B.3] MU_SG     ||
pub fn verify_stage3_error_filter_gate() -> bool {                                                                   // | || [B.3] FN_SG     ||
    let prev = screen_stage3_error_baseline();                                                                       // | || [B.3] SG_PR     ||
    can_advance_filter_stage(&prev, FILTER_TIER_SYSTEM)                                                              // | || [B.3] SG_RET    ||
}                                                                                                                    // | || [B.3] FN_SGE    ||
/** Synthesizes the Stage-4 Clean Water Filter receipt for `system::error` (`0x0002`). */                            // | || [B.3] DOC_FR    ||
#[must_use]                                                                                                          // | || [B.3] MU_FR     ||
pub fn sys_error_filter_receipt() -> CleanWaterFilterReceipt {                                                       // | || [B.3] FN_FR     ||
    let s1 = if verify_stage3_error_filter_gate() { 1 } else { -1 };                                                 // | || [B.3] FR_S1     ||
    let bins_ok = resolve_bin("omnicheck").is_file() && resolve_bin("omnitool").is_file();                           // | || [B.3] FR_BN     ||
    let s2 = if bins_ok { 1 } else { -1 };                                                                           // | || [B.3] FR_S2     ||
    let s3 = if error_self_audit().is_ok() { 1 } else { -1 };                                                        // | || [B.3] FR_S3     ||
    let s4 = if ERROR_SEALED == 1 && bins_ok { 1 } else { -1 };                                                      // | || [B.3] FR_S4     ||
    make_filter_receipt(                                                                                             // | || [B.3] FR_M0     ||
        FILTER_TIER_SYSTEM,                                                                                          // | || [B.3] FR_M1     ||
        0x0007,                                                                                                      // | || [B.3] FR_M2     ||
        SYS_ERROR_DIAG_LINKS,                                                                                        // | || [B.3] FR_M3     ||
        SYS_ERROR_BATON_BIT,                                                                                         // | || [B.3] FR_M4     ||
        s1,                                                                                                          // | || [B.3] FR_M5     ||
        s2,                                                                                                          // | || [B.3] FR_M6     ||
        s3,                                                                                                          // | || [B.3] FR_M7     ||
        s4,                                                                                                          // | || [B.3] FR_M8     ||
    )                                                                                                                // | || [B.3] FR_ME     ||
}                                                                                                                    // | || [B.3] FN_FRE    ||
/** Evaluates the Stage-4 error system oracle into [`SysErrorStatus`]. */                                            // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub fn eval_sys_error_oracle() -> SysErrorStatus {                                                                   // | || [B.3] FN_EV     ||
    let rcpt = sys_error_filter_receipt();                                                                           // | || [B.3] EV_RC     ||
    if rcpt.tier_rank != FILTER_TIER_SYSTEM || rcpt.reserved != 0 {                                                  // | || [B.3] EV_H      ||
        SysErrorStatus::Halt                                                                                         // | || [B.3] EV_HR     ||
    } else if rcpt.t4_verdict == 1 && rcpt.earned_baton == SYS_ERROR_BATON_BIT {                                     // | || [B.3] EV_P      ||
        SysErrorStatus::Proceed                                                                                    // ==| || [B.3] EV_PR     ||
    } else {                                                                                                         // | || [B.3] EV_R      ||
        SysErrorStatus::Rollback                                                                                     // | || [B.3] EV_RR     ||
    }                                                                                                                // | || [B.3] EV_E      ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Runs the actual CLI executables so exit codes and output modes are proven live.        : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Keeps `run_bin` subprocess probes (`self-audit`, `-f=json`, `-q/-s/-v`) and      : || [B.4] INTERMED  ||
// ||   :   Stage-4 receipt synthesis cleanly inside Block 3 so Block 4 owns every `#[test]` (`no_leak=true`).          : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Tier-4 `rust_body.unit_test` proving live OS process exit      : || [B.4] ENGINE    ||
// ||   :   boundaries, JSON T4 telemetry, and Stage-4 Clean Water Filter closure (`0x0002`).                           : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.unit_test | archetype=verification_probe | subsystems=3 | zero_deps=true       : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri                                                : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTRACT++||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Error System QA Bench   | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Error System 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]----------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.unit_test : Stage-4 live error CLI bench, Signal Triad, 4 `#[test]`s & 16B Proof Sheet.    | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 compile-time calipers pinning Rev 5, `0x0002`, seals & 12B/16B PODs.       | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `sys_error_self_audit` verifying Rung-1 `error_self_audit` & Stage-3 gate.   | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `sys_error_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP`.             | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Sys Tests   : 4 live `#[test]` functions proving `self-audit`, JSON, fault & `-q/-s/-v`.   | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable 1x `sys_error_proof_sheet` (16B POD, earned baton `0x0002`).      | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`archetype=rust_unit_suite`).          | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED (`0x0002`) | 0:AWAIT | -1:ROLLBACK (`E-TEST-1001/1002`) | NULL:HALT (`E-TEST-1003`).   | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (6 Compile-Time Calipers) | Z=0 CALIBERS ]----------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 6 compile-time calipers for Rev 5, `0x0002`, seals, links & 12B/16B POD sizes.                | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Fails compilation immediately if Rung-1 seal or Stage-4 POD sizes ever drift.                       | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluated at zero runtime cost by `rustc` before any live subprocess test runs.                     | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Seal, Baton & POD Calipers ([MIN/REQ]) ]---------------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Compile-Time Tier-4 Error System Invariants ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(                                                                                               // | || [A.1] REV_0     ||
    SYS_ERROR_REV == 5 && SYS_ERROR_BATON_BIT == 0x0002                                                              // | || [A.1] REV_1     ||
        && SYS_ERROR_SECTIONS == 4 && SYS_ERROR_TEST_COUNT == 4                                                      // | || [A.1] REV_2     ||
);                                                                                                                 // ==| || [A.1] REV_PIN   ||
const _: () = assert!(ERROR_SEALED == 1 && SYS_ERROR_STATIC_ASSERTS == 6);                                         // ==| || [A.1] SLD_PIN   ||
const _: () = assert!(SYS_ERROR_DIAG_LINKS == 6 && FILTER_TIER_SYSTEM == 4);                                       // ==| || [A.1] LNK_PIN   ||
const _: () = assert!(std::mem::size_of::<SysErrorFlightCard>() == 12);                                            // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(std::mem::size_of::<SysErrorProofSheet>() == 16);                                            // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (SysErrorStatus::Proceed as i8) == 1 && (SysErrorStatus::Await as i8) == 0                                       // | || [A.1] T4_POS    ||
        && (SysErrorStatus::Rollback as i8) == -1 && (SysErrorStatus::Halt as i8) == -2                              // | || [A.1] T4_NEG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Suite Self-Audit) | Z=0 RUNTIME PROBE ]-------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `sys_error_self_audit` verifying Rung-1 `error_self_audit` & Stage-3 Clean Water gate.         | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guards against running Stage-4 subprocesses over a broken Stage-3 integrated baseline.              | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive check consumed 1x by `sys_error_proof_sheet` and Block 4 `#[test]` verification.    | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Suite Self-Audit & Stage-3 Gate Probe ([MIN/REQ]) ]------------------------------------------------ | || [A.2.1] PROBE   ||
// || | - - [ Group A.2.1.a: Upstream Self-Audit & Stage-3 Gate Check ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Executes non-destructive Tier-4 suite self-audit across Rung-1 `error` and Stage-3 filter gate.
 *
 * # Errors
 * Returns `Err("[E-TEST-1003] ...")` if upstream self-audit fails, or `Err("[E-TEST-1002] ...")`
 * if the Stage-3 Clean Water Filter gate declines advancement.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn sys_error_self_audit() -> Result<(), &'static str> {                                                          // | || [A.2] SELF      ||
    if error_self_audit().is_err() {                                                                                 // | || [A.2] SA_UP     ||
        return Err("[E-TEST-1003] system::error self-audit failed: src/error self-audit failed");                    // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_UPE    ||
    if !verify_stage3_error_filter_gate() {                                                                          // | || [A.2] SA_SG     ||
        return Err("[E-TEST-1002] system::error failed: Stage-3 error filter gate declined");                        // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_SGE    ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `sys_error_triad_gate` (`Catch`/`Throw`/`Tripwire`) + 4-Signal Quad & `DAR_MAP`.               | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) when suite self-audit trips before reporting Stage-4 readiness upward.        | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `sys_error_self_audit()` first, then returns `eval_sys_error_oracle()`.                   | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Suite Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------ | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/** Runs the Tier-4 `system::error` Signal Triad gate returning [`SysErrorStatus`]. */                               // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] TG_MU     ||
pub fn sys_error_triad_gate() -> SysErrorStatus {                                                                    // | || [A.3] TRIAD_FN  ||
    if sys_error_self_audit().is_err() {                                                                             // | || [A.3] GATE_WIRE ||
        return SysErrorStatus::Halt;                                                                                 // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    eval_sys_error_oracle()                                                                                        // ==| || [A.3] EVAL_RET  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State System Error Signal Semantics                       | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_0x0002@R20 | A.2=stage3_gate@R10 | A.3=triad_gate@R15 | A.4=four_sec_tests@R5                | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Live Four-Section System Error Tests | Z=0 SYS_TESTS ]----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Executes 4 live Stage-4 `#[test]` cases spawning `omnicheck` & `omnitool` error commands.           | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Proves real compiled binaries emit honest POSIX exit codes, JSON T4 telemetry & verbosity levels.   | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Executed via `cargo test --test system_tests error::` with zero test leaks outside Block 4.         | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section System Error Test Functions ([STD]) ]------------------------------------------------- | || [A.4.1] UNIT_FNS||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[test]                                                                                                              // | || [A.4] T1_ATTR   ||
fn test_sys_error_sec1_always_pass_live_self_audit_and_json() {                                                      // | || [A.4] SEC1_PASS ||
    assert!(verify_stage3_error_filter_gate());                                                                      // | || [A.4] T1_SG     ||
    let ((c1, o1), (c2, o2)) = run_live_self_audit_and_json();                                                       // | || [A.4] T1_RN     ||
    assert_eq!(c1, 0);                                                                                               // | || [A.4] T1_C1     ||
    assert!(o1.contains("OMNICHECK [self-audit]") && o1.contains("VERDICT: +1:PROCEED"));                            // | || [A.4] T1_O1     ||
    assert_eq!(c2, 0);                                                                                               // | || [A.4] T1_C2     ||
    assert!(o2.contains("\"label\":\"self-audit\"") && o2.contains("\"verdict\":\"+1:PROCEED\""));                   // | || [A.4] T1_O2     ||
}                                                                                                                    // | || [A.4] T1_END    ||
#[test]                                                                                                              // | || [A.4] T2_ATTR   ||
fn test_sys_error_sec2_never_fail_bad_arg_and_fault_json() {                                                         // | || [A.4] SEC2_FAIL ||
    let g = TempDirGuard::new("sys_error_fault");                                                                    // | || [A.4] T2_G      ||
    let (bad_code, flt_code, flt_out) = run_fault_json_and_bad_arg(&g);                                              // | || [A.4] T2_RN     ||
    assert_ne!(bad_code, 0);                                                                                         // | || [A.4] T2_BD     ||
    assert_eq!(flt_code, 1);                                                                                         // | || [A.4] T2_FC     ||
    assert!(flt_out.contains("\"verdict\":\"-1:ROLLBACK\"") && flt_out.contains("\"errors\":"));                     // | || [A.4] T2_FO     ||
}                                                                                                                    // | || [A.4] T2_END    ||
#[test]                                                                                                              // | || [A.4] T3_ATTR   ||
fn test_sys_error_sec3_invariants_verbosity_polarity() {                                                             // | || [A.4] SEC3_INV  ||
    let ((cq, oq), (cs, os), (cv, ov)) = run_verbosity_polarity_probes();                                            // | || [A.4] T3_RN     ||
    assert_eq!(cq, 0);                                                                                               // | || [A.4] T3_CQ     ||
    assert_eq!(cs, 0);                                                                                               // | || [A.4] T3_CS     ||
    assert_eq!(cv, 0);                                                                                               // | || [A.4] T3_CV     ||
    assert!(oq.contains("VERDICT: +1:PROCEED") && !oq.contains("[META]"));                                           // | || [A.4] T3_OQ     ||
    assert!(                                                                                                         // | || [A.4] T3_OS0    ||
        os.contains("[META]") && os.contains("[CLOSING]") && os.contains("VERDICT: +1:PROCEED"),                     // | || [A.4] T3_OS1    ||
    );                                                                                                               // | || [A.4] T3_OS     ||
    assert!(ov.len() >= os.len() && os.len() > oq.len());                                                            // | || [A.4] T3_LEN    ||
    assert_eq!(SYS_ERROR_MODULE_ID, "omnicode.track7.validator.omnicheck.tests.system.error");                       // | || [A.4] T3_ID     ||
}                                                                                                                    // | || [A.4] T3_END    ||
#[test]                                                                                                              // | || [A.4] T4_ATTR   ||
fn test_sys_error_sec4_emergence_receipt_proof_and_readiness() {                                                     // | || [A.4] SEC4_EMER ||
    let rcpt = sys_error_filter_receipt();                                                                           // | || [A.4] T4_RC     ||
    assert_eq!(rcpt.tier_rank, FILTER_TIER_SYSTEM);                                                                  // | || [A.4] T4_TR     ||
    assert_eq!(rcpt.earned_baton, SYS_ERROR_BATON_BIT);                                                              // | || [A.4] T4_BT     ||
    let ps = sys_error_proof_sheet();                                                                                // | || [A.4] T4_PS     ||
    let card = sys_error_flight_card();                                                                              // | || [A.4] T4_FC     ||
    assert_proof_released(ps.earned_baton, ps.validity, ps.t4_verdict, "sys_error_proof");                           // | || [A.4] T4_PR     ||
    assert_eq!(sys_error_triad_gate(), SysErrorStatus::Proceed);                                                     // | || [A.4] T4_TG     ||
    assert_eq!(project_sys_error_double_rail(&card), "CLEAR:PROCEED");                                               // | || [A.4] T4_DR     ||
    assert_eq!(commit_sys_error_verdict(&card), Ok(SYS_ERROR_BATON_BIT));                                            // | || [A.4] T4_CM     ||
    assert!(is_sys_error_ready() && sys_error_status() == "READY");                                                  // | || [A.4] T4_RDY    ||
}                                                                                                                    // | || [A.4] T4_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Tier-4 Error Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]--------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `SysErrorProofSheet` evaluating Sec 1..Sec 4 once (`1x`) + `0x0002` relay.          | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Hands Block 5 one verified Stage-4 POD without respawning subprocesses per readiness query.         | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `C.1` (`sys_error_flight_card`) & `C.4` (`commit_sys_error_verdict`).        | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound System Error Proof Sheet Synthesizer ([STD]) ]--------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `sys_error_proof_sheet` & Baton Interlock ] - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/** Evaluates Tier-4 `system::error` criteria once (`1x`) into [`SysErrorProofSheet`]. */                            // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn sys_error_proof_sheet() -> SysErrorProofSheet {                                                               // | || [A.5] FN_PS     ||
    let sec1: i8 = if SYS_ERROR_REV == 5 && ERROR_SEALED == 1 && verify_stage3_error_filter_gate() {                 // | || [A.5] PS_S1A    ||
        1                                                                                                            // | || [A.5] PS_S1B    ||
    } else {                                                                                                         // | || [A.5] PS_S1C    ||
        -2                                                                                                           // | || [A.5] PS_S1D    ||
    };                                                                                                               // | || [A.5] PS_S1     ||
    let sec2: i8 = if sys_error_self_audit().is_ok() { 1 } else { -2 };                                              // | || [A.5] PS_S2     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 {                                                                         // | || [A.5] PS_S3A    ||
        eval_sys_error_oracle() as i8                                                                                // | || [A.5] PS_S3B    ||
    } else {                                                                                                         // | || [A.5] PS_S3C    ||
        SysErrorStatus::Halt as i8                                                                                   // | || [A.5] PS_S3D    ||
    };                                                                                                               // | || [A.5] PS_S3E    ||
    let sec4: i8 = if sec1 > 0 && sec2 > 0 && sec3 >= 0 && SYS_ERROR_SEALED == 1 {                                   // | || [A.5] PS_S4A    ||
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
        1003                                                                                                         // | || [A.5] PS_E3     ||
    } else {                                                                                                         // | || [A.5] PS_E4     ||
        1002                                                                                                         // | || [A.5] PS_E5     ||
    };                                                                                                               // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (SYS_ERROR_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                  // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    SysErrorProofSheet {                                                                                             // | || [A.5] PS_LIT    ||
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
// ||   : For Everyday Builders: Spawns the real binaries so exit codes, JSON reports & flags are proven end to end.    : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pins 6 static calipers, `sys_error_self_audit`, Signal Triad, 4 `#[test]` cases  : || [A.6] INTERMED  ||
// ||   :   & executable `sys_error_proof_sheet` inside Block 4 certifying Stage-4 error CLI behavior (`0x0002`).       : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Tier-4 `rust_unit_suite` closing Clean Water Filter Stage-4    : || [A.6] ENGINE    ||
// ||   :   error verification across compiled `omnicheck`/`omnitool` subprocesses with zero workspace mutation.        : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Suite Readiness : `sys_error_flight_card`, `is_sys_error_ready` & status port.      | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors  : Live Double-Rail & Tryte5 projectors + 4 safe-stop exits.         | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Suite Seal      : `SYS_ERROR_MODULE_ID`, `SYS_ERROR_SEALED` & Block 4 A.5 ref.      | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate     : `can_commit_sys_error`, `commit_sys_error_verdict` & contract.    | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd  : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Suite Flight Card & Readiness Port (`main()` [OMITTED]) | Z=0 EXEC ]---------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Populates 12B `SysErrorFlightCard` & publishes `is_sys_error_ready` & `sys_error_status`.           | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives `tests/system/main.rs` one O(1) readiness port for Stage-4 error E2E verification (`0x0002`). | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Block 4 `sys_error_proof_sheet()` once (`1x`) without respawning subprocesses.            | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Suite Flight Card & Readiness Handshake ([MIN/REQ]) ]---------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Rollup & Status Port ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/** Populates a 12-byte stack [`SysErrorFlightCard`] from [`sys_error_proof_sheet`] (`1x`). */                       // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn sys_error_flight_card() -> SysErrorFlightCard {                                                               // | || [C.1] FN_FC     ||
    let ps = sys_error_proof_sheet();                                                                                // | || [C.1] FC_PS     ||
    SysErrorFlightCard {                                                                                             // | || [C.1] FC_LIT    ||
        static_asserts: SYS_ERROR_STATIC_ASSERTS,                                                                    // | || [C.1] FC_SA     ||
        unit_tests: SYS_ERROR_TEST_COUNT,                                                                            // | || [C.1] FC_UT     ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        sections: SYS_ERROR_SECTIONS,                                                                                // | || [C.1] FC_SEC    ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/** Returns `true` when `system::error` earns its Stage-4 baton (`0x0002`). */                                       // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_sys_error_ready() -> bool {                                                                                // | || [C.1] FN_RDY    ||
    sys_error_proof_sheet().earned_baton != 0                                                                        // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/** Returns `"READY"` or `"UNAVAILABLE"` for Tier-4 error system diagnostics. */                                     // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn sys_error_status() -> &'static str {                                                                          // | || [C.1] FN_STS    ||
    if is_sys_error_ready() { "READY" } else { "UNAVAILABLE" }                                                       // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || | NOTE (Test Harness): Custom `fn main()` is intentionally [OMITTED]; `cargo test` drives Block 4 `#[test]`s.     | || [C.1] OMIT_NOTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Live Double-Rail DAR Projectors | Z=0 PROJECT ]--------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `SysErrorFlightCard` onto 4 safe-stop T4 exits, Double-Rail labels & Tryte5 octets.        | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps live CLI exit/JSON telemetry faults legible for DAR triage across real OS boundaries.         | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors reverse-walk `Closing <-- Audit <-- Live Binary` onto `CLEAR/THROW/TRIP`.          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live Projectors ([MIN/REQ]) ]----------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Reverse-Walk Rails & Projection Functions ] - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Stage-4 live error CLI suite earns baton `0x0002`, 6 links -> Filter closed )       | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( System error suite resting calmly at Tryte5 245 pending review )                    | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Live CLI exit/JSON drift -> `E-TEST-1001/1002` back to failing executable )         | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken caliper or upstream self-audit halts closed at `E-TEST-1003` Tryte5 243 )    | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/** Projects a [`SysErrorFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` label. */                        // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_sys_error_double_rail(card: &SysErrorFlightCard) -> &'static str {                              // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (SysErrorStatus::Halt as i8) {                                        // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (SysErrorStatus::Rollback as i8) {                                                    // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (SysErrorStatus::Await as i8) {                                                       // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/** Projects a [`SysErrorFlightCard`] onto its Tryte5 sentinel octet (`243..=246`). */                               // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_sys_error_tryte5(card: &SysErrorFlightCard) -> u8 {                                             // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= (SysErrorStatus::Halt as i8) {                                        // | || [C.2] PT5_H     ||
        Tryte5Trunk::Halt.as_u8()                                                                                    // | || [C.2] PT5_HR    ||
    } else if card.micro_si == (SysErrorStatus::Rollback as i8) {                                                    // | || [C.2] PT5_R     ||
        Tryte5Trunk::Rollback.as_u8()                                                                                // | || [C.2] PT5_RR    ||
    } else if card.micro_si == (SysErrorStatus::Await as i8) {                                                       // | || [C.2] PT5_A     ||
        Tryte5Trunk::Await.as_u8()                                                                                   // | || [C.2] PT5_AR    ||
    } else {                                                                                                         // | || [C.2] PT5_P     ||
        Tryte5Trunk::Proceed.as_u8()                                                                               // ==| || [C.2] PT5_PR    ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Suite Identity Seal & Earned Baton | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `SYS_ERROR_MODULE_ID` matching Block 1 `@id` and `SYS_ERROR_SEALED` baton (`1`).          | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Lets `tests/system/main.rs` anchor Rung-1 Stage-4 E2E verification at compile time (`0x0002`).      | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Suite Identity Constant & Baton Pin ([MIN/REQ]) ]-------------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Suite ID & Seal Baton ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/** Canonical dot-separated identity matching Block 1 `@id` for `tests.system.error`. */                             // | || [C.3] DOC_ID    ||
pub const SYS_ERROR_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.tests.system.error";                      // | || [C.3] SEAL_ID   ||
/** Earned compile-time verification baton certifying Tier-4 error system closure (`1`). */                          // | || [C.3] DOC_SLD   ||
pub const SYS_ERROR_SEALED: u32 = 1;                                                                               // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Suite Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in `const fn` (`can_commit_sys_error` & `commit_sys_error_verdict`).            | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases Rung-1 Stage-4 baton `0x0002` ONLY when all 4 sections clear with zero padding drift.      | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_sys_error` checks 12B POD pins; `commit_sys_error_verdict` emits `Ok(0x0002)`.          | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Stage-4 Baton Emitter ([STD]) ]--------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On Predicate & Atomic Stage-4 Error Gate ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/** Pure `const` Commit Law predicate verifying whether `card` may release Stage-4 `0x0002`. */                      // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_sys_error(card: &SysErrorFlightCard) -> bool {                                               // | || [C.4] FN_CAN    ||
    SYS_ERROR_SEALED == 1                                                                                            // | || [C.4] CAN_SLD   ||
        && !SYS_ERROR_MODULE_ID.is_empty()                                                                           // | || [C.4] CAN_ID    ||
        && card.static_asserts == SYS_ERROR_STATIC_ASSERTS                                                           // | || [C.4] CAN_SA    ||
        && card.unit_tests == SYS_ERROR_TEST_COUNT                                                                   // | || [C.4] CAN_UT    ||
        && card.sections == SYS_ERROR_SECTIONS                                                                       // | || [C.4] CAN_SEC   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (SysErrorStatus::Await as i8)                                                            // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_sys_error`] before releasing Stage-4 baton `0x0002`.
 *
 * # Errors
 * Returns `Err("E-TEST-1003")` on halt or `Err("E-TEST-1001")` on rollback.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_sys_error_verdict(                                                                               // | || [C.4] FN_CMT0   ||
    card: &SysErrorFlightCard,                                                                                       // | || [C.4] FN_CMT1   ||
) -> Result<u32, &'static str> {                                                                                     // | || [C.4] FN_CMT    ||
    if !can_commit_sys_error(card) {                                                                                 // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (SysErrorStatus::Halt as i8) {                                    // | || [C.4] CMT_H     ||
            return Err("E-TEST-1003");                                                                               // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        return Err("E-TEST-1001");                                                                                   // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(SYS_ERROR_BATON_BIT)                                                                                        // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to DAR triage.         | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.unit_test | archetype=rust_test_suite | role=unit_test_suite               | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=test_harness | flight_card=true | readiness_probe=true | module_id=true            | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms real `omnicheck`/`omnitool` commands return honest codes and JSON telemetry.  : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Feeds 12B `SysErrorFlightCard` from Block 4 `A.5` (`1x`), projects               : || [C.5] INTERMED  ||
// ||   :   Double-Rail/Tryte5 & releases Stage-4 baton `0x0002` (`6` coded links) into `tests/system/main.rs`.         : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Tier-4 Clean Water Filter error E2E closure across real OS binaries     : || [C.5] ENGINE    ||
// ||   :   (`self-audit`, `-f=json`, `-q/-s/-v`, fault exit `1`) sealed with ALGO-02 V2 3rd key witness.               : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Stage-4 error E2E suite earns `0x0002` (`6` links); Clean Water complete.  : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : System error suite pauses calmly at Tryte5 245 without mutating repo.      : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Live CLI exit/JSON drift routes back via `E-TEST-1001/1002`.               : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken caliper or upstream self-audit halts closed via `E-TEST-1003`.      : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Jeremiah 9:11 (open:WEB) [C78.236[+++-+]]                                                : || [C.5] 3RD_KEY   ||
// ||   :   "I will make Jerusalem heaps, a dwelling place of jackals; and I will make the cities of                    : || [C.5] 3RD_TXT   ||
// ||   :    Judah a desolation, without inhabitant."                                                                   : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
