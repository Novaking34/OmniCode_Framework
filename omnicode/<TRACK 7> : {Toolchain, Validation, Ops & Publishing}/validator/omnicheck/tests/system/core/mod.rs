// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Tier-4 Core System E2E Suite (`0x0008`) | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/tests/system/core/mod.rs                                                     | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.tests.system.core                                            | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Verification Floor - Tier-4 System Live Core Scope & Telemetry Suite (`0x0008`)          | || [M.2] LAYER     ||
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
// || | @system        OmniCode Track 7 Verification Floor (`system_tests` Stage-4 Core Subprocess Suite)               | || [M.4] SYSTEM    ||
// || | @role          Spawn Live `omnicheck rust` in `--block` & Whole-File Modes Proving `[META..CLOSING]` Telemetry  | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Tier-4 System Suite)                              | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(P) compiled CLI block-unit & whole-file scope audit (`0x0008` Stage-4 core baton)              | || [M.5] SCALE     ||
// || | @format        rust_vault_unit_test                                                                             | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 (block) | IDEAL=4 (4-sec suite) | MAX=16B CleanWaterFilterReceipt         | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests class:rust_metadata.unit_test schema_tier:standard                                  | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         spawns: omnicheck rust over templates/rust & src/core.rs | mounted_by: system/main.rs            | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Gates Sec 1 on Stage-3 Clean Water Filter receipt before running live CLI scope checks.       | || [M.6] INVAR 2   ||
// || |                3. Verifies both `--block` template blocks and whole-file `+1:STANDARD` with zero repo mutation. | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Job 41:23                                                                                      : || [Z:-1] KJV (0)  ||
// ||   :   "The flakes of his flesh are joined together: they are firm in themselves; they cannot be moved."           : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Hebrews 3:4                                                                                    : || [Z:-1] WEB (+1) ||
// ||   :   "For every house is built by someone; but he who built all things is God."                                  : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C57.60[-+-+-]] (Job 41:23) | [C123.110[00--+]] (Hebrews 3:4) dual-witness coordinates         : || [Z:-1] ANCHOR   ||
// ||   : @principle     Firmly joined blocks verify individually via --block and together via whole-file core audits   : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:f90969de8a1a639129246b02:59592c81ebbabb0373df24ccc2da96781be0c0da1b29d8a6      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Runs the real `omnicheck rust` command on standalone template blocks and whole Rust  : || [M.8] HUMAN     ||
// ||   :     files to prove single-block and whole-file checks both pass cleanly while catching CRLF and order faults. : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Spawns `omnicheck rust --block -v` on `validator/templates/rust/` blocks and   : || [M.8] INTERMED  ||
// ||   :     `omnicheck rust -v` on `src/core.rs`, asserting `[META..CLOSING]` tier telemetry & Stage-4 `0x0008`.      : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Tier-4 Clean Water Filter core E2E suite gating on Stage-3            : || [M.8] ENGINE    ||
// ||   :     `screen_stage3_core_baseline()` and proving `ScopeMode::Block` vs `Whole` parity from live OS processes.  : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.unit_test | modules=10 | tags=24 | seal=V2 | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, system-suite ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Tier-4 Core System Harness        | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Suite Doc | O.2 Imports | O.3 Pins | O.4 Card & Proof | O.5 Model | O.6 Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Tier-4 Core System Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.unit_test : External Tier-4 system suite spawning `omnicheck rust` in `--block` & whole.| || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Suite Rustdoc       : Multi-line `/*! ... */` header with `[T/I/E-TEST-1020..1023]`.       | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Crate Public Imports: Curated imports from `common`, `core`, `common`, and `error`.        | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Vector & Rung Pins  : Rev 5, `0x0008` baton, Stage-4 tier, 4 sections & 6 static asserts.  | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Status & Proof PODs : `SysCoreStatus`, 12B FlightCard & 16B ProofSheet.                    | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Suite Multi-Line Rustdoc & Tier-4 Core Diagnostics | Z=0 THRESHOLD ]-----------------------------------+ || [O.1] SUITE_DOC ||
// || | DOC: WHAT - Documents the Tier-4 `system::core` live CLI `--block` & whole-file suite (`[T/I/E-TEST-1020..23]`).| || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives `cargo doc` and DAR agents exact process contracts for live `ScopeMode` verification.         | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A `/*! ... */` multi-line doc block cleanly inside `O.1.1`.                           | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Suite Documentation ([MIN/REQ]) ]------------------------------------------------ | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Suite Scope, Diagnostic Codes & Stage-3 Clean Water Filter Gate ] - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Tier-4 System E2E suite spawning compiled `omnicheck rust` across `--block` and whole-file modes.
 *
 * # Diagnostic & DAR Suite Codes
 * - `[T-TEST-1020 | Tryte5 246/0xF6 Proceed    | +1:PROCEED]`: Live `--block` & whole-file ok.
 * - `[I-TEST-1020 | Tryte5 245/0xF5 Await      | 0:AWAIT   ]`: Subprocess suite at standby.
 * - `[E-TEST-1021 | Tryte5 244/0xF4 Rollback   | -1:ROLLBACK]`: Live scope check or trap drift.
 * - `[E-TEST-1022 | Tryte5 251/0xFB TrapParity | -1:ROLLBACK]`: Stage-3 filter gate declined.
 * - `[E-TEST-1023 | Tryte5 243/0xF3 Halt       | NULL:HALT ]`: Suite self-audit or caliper halt.
 *
 * # Clean Water Filter Stage-4 Gate
 * Gates Sec 1 on `screen_stage3_core_baseline()` and emits a Stage-4 receipt (`0x0008`) closing
 * Rung-3 `core` scope and `[META..CLOSING]` telemetry verification across real OS processes.
 */                                                                                                                  // | || [O.1] DOC_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-Dep Public Crate Import Firewall | Z=0 FIREWALL ]-------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits `crate::common` subprocess harness and Rung `1..3` seals (`error`, `common`, `core`).        | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Tier-4 core process checks strictly scoped to live binary runs and Stage-3 baseline gates.    | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports confined strictly to `O.2.1` with zero leakage into Blocks 3, 4, or 5.       | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Workbench Subprocess & Core Seal Bindings ([MIN/REQ]) ]-------------------------------------------- | || [O.2.1] TARGET  ||
// || | - - [ Group O.2.1.a: Stage-3 Gate, `run_bin` & Rung-1..3 Seals ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use crate::common::{                                                                                                 // | || [O.2] USE_W0    ||
    CleanWaterFilterReceipt, FILTER_TIER_SYSTEM, TempDirGuard, assert_proof_released,                                // | || [O.2] USE_W1    ||
    can_advance_filter_stage, make_filter_receipt, manifest_dir, run_bin, sample_crlf_bytes,                         // | || [O.2] USE_W2    ||
    screen_stage3_core_baseline, track7_dir,                                                                         // | || [O.2] USE_W3    ||
};                                                                                                                   // | || [O.2] USE_WE    ||
use omnicheck::common::COMMON_SEALED;                                                                                // | || [O.2] USE_CM    ||
use omnicheck::core::{CORE_BATON_RUNG3, CORE_SEALED, core_self_audit};                                               // | || [O.2] USE_CR    ||
use omnicheck::error::{ERROR_SEALED, Tryte5Trunk};                                                                 // ==| || [O.2] USE_ER    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Suite Revision, Baton & Quota Pins | Z=0 PINS ]----------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, Stage-4 core baton `0x0008`, 6 links, 4 sections, 4 tests & 6 static asserts.          | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Tier-4 core subprocess constants aligned with `tests/system/main.rs` (`0x003E`).              | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified statically in Block 4 `A.1` before any live CLI subprocess spawns.                         | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Baton & 4-Section Test Quotas ([MIN/REQ]) ]---------------------------------------------- | || [O.3.1] VECTORS ||
// || | - - [ Group O.3.1.a: Tier-4 Core System Suite Constants ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/** Tier-4 `system::core` suite ABI revision pin (`Rev 5`). */                                                       // | || [O.3] DOC_REV   ||
pub const SYS_CORE_REV: u32 = 5;                                                                                   // ==| || [PIN] REV=5     ||
/** Rung-3 baton bit certified by this Tier-4 system suite (`0x0008`). */                                            // | || [O.3] DOC_BTN   ||
pub const SYS_CORE_BATON_BIT: u32 = CORE_BATON_RUNG3;                                                              // ==| || [PIN] BTN=0008  ||
/** Coded diagnostic links verified by this Stage-4 core subprocess suite (`6`). */                                  // | || [O.3] DOC_LNK   ||
pub const SYS_CORE_DIAG_LINKS: u16 = 6;                                                                            // ==| || [PIN] LINKS=6   ||
/** Count of canonical ontological sections (`4`). */                                                                // | || [O.3] DOC_SEC   ||
pub const SYS_CORE_SECTIONS: u8 = 4;                                                                               // ==| || [PIN] SECS=4    ||
/** Count of live `#[test]` functions hosted in Block 4 `A.4` (`4`). */                                              // | || [O.3] DOC_TST   ||
pub const SYS_CORE_TEST_COUNT: u32 = 4;                                                                            // ==| || [PIN] TESTS=4   ||
/** Count of compile-time static calipers pinned in Block 4 `A.1` (`6`). */                                          // | || [O.3] DOC_SA    ||
pub const SYS_CORE_STATIC_ASSERTS: u32 = 6;                                                                        // ==| || [PIN] ASSRT=6   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Quad-State Status, 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]-----------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `SysCoreStatus`, 12B `SysCoreFlightCard` & 16B `SysCoreProofSheet` PODs.                    | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Provides uniform stack-only C-ABI telemetry for Tier-4 core subprocess readiness.                   | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(i8)]` enum + `#[repr(C)]` zero-padding PODs pinned statically in Block 4 `A.1`.             | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: System Core Status Enum & Proof PODs ([STD]) ]----------------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: SysCoreStatus, 12B Flight Card & 16B Proof Sheet ] - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/** Quad-state T4 outcome for the Tier-4 `system::core` verification suite (`+1/0/-1/-2`). */                        // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum SysCoreStatus {                                                                                             // | || [O.4] ST_DEF    ||
    /** Live `--block` & whole-file CLI checks and Stage-3 gate cleared (`+1:PROCEED`). */                           // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Suite resting calmly at standby (`0:AWAIT`). */                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** Live scope audit, fault trap or filter receipt drifted (`-1:ROLLBACK`). */                                   // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Caliper or self-audit tripwire fired (`NULL:HALT`). */                                                       // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/** Fixed 12-byte `#[repr(C)]` zero-padding Tier-4 Core System Flight Card POD. */                                   // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct SysCoreFlightCard {                                                                                       // | || [O.4] FC_DEF    ||
    /** Count of static assertions pinned in Block 4 (`6`). */                                                       // | || [O.4] FC_F1     ||
    pub static_asserts: u32,                                                                                         // | || [POD] ASSERTS   ||
    /** Count of live `#[test]` functions hosted in Block 4 (`4`). */                                                // | || [O.4] FC_F2     ||
    pub unit_tests: u32,                                                                                             // | || [POD] TESTS     ||
    /** Macro CPI- rail ground clarity (`+1` clear, `-2` trip). */                                                   // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /** Micro -SI rail verdict (`+1/0/-1/-2` matching [`SysCoreStatus`]). */                                         // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /** Ontological sections exercised (`4`). */                                                                     // | || [O.4] FC_F5     ||
    pub sections: u8,                                                                                                // | || [POD] SECS      ||
    /** Explicit zero alignment tail locking exact 12-byte ABI size (`0`). */                                        // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/** Fixed 16-byte `#[repr(C)]` zero-padding Tier-4 Core System Proof Sheet POD. */                                   // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct SysCoreProofSheet {                                                                                       // | || [O.4] PS_DEF    ||
    /** Earned Stage-4 baton `(0x0008 << 16) | (sound << 8) | mask`, or `0` on failure. */                           // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Bitmask of satisfied Block 4 criteria (`0x000F` when all 4 pass). */                                         // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MASK   ||
    /** DAR escalation subcode (`0` none, `1022` rollback, `1023` halt). */                                          // | || [O.4] PS_F3     ||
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
// ||   : For Everyday Builders: Proves both single-block and whole-file Rust checks work from the real shell binary.   : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Locks `SYS_CORE_BATON_BIT = 0x0008`, `run_bin` imports, and 12B/16B PODs         : || [O.5] INTERMED  ||
// ||   :   ahead of Block 3 live `--block`/whole probes and Block 4 four-section `#[test]` verifications.              : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Tier-4 Clean Water Filter core leaf chaining Stage-3 baseline gates     : || [O.5] ENGINE    ||
// ||   :   into live OS `omnicheck rust` scope & `[META..CLOSING]` summary telemetry with zero repo mutation.          : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.unit_test | zero_deps=true | zero_unsafe=true | repr_c=true                : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Live Core Scope CLI Probes & Oracle       | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Block & Whole | [B.2] Scope Traps | [B.3] Oracle | [B.4] WHY/Gate            || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] rust_body.unit_test : Compiled `omnicheck rust` `--block` & whole-file probes + Stage-4 oracle.       | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Block & Whole    : `run_live_block_and_whole_rust` on templates/rust & `src/core.rs`.        | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Scope Traps      : `run_core_cli_fault_traps` (CRLF & out-of-order block traps).             | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Stage-4 Oracle   : `verify_stage3_core_filter_gate`, `sys_core_filter_receipt` & eval.       | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY : Strict zero-`#[test]` Body boundary + `@body_contract`.                   | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Live `--block` Template & Whole-File `src/core.rs` CLI Probes | Z=0 LIVE_CLI ]----------------+ || [B.1] CLI_PROBES||
// || | DOC: WHAT - Spawns `omnicheck rust --block -v` on `metadata_block.rs`/`opening_block.rs` & whole `src/core.rs`. | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Confirms real OS execution validates both single-block templates and whole-file `+1:STANDARD` cores.| || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Passes live Track 7 template and source paths directly into `common::run_bin`.                      | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Live Block-Scope & Whole-File Rust Subprocess Probes ([MIN/REQ]) ]--------------------------------  | || [B.1.1] CLI_FNS ||
// || | - - [ Group B.1.1.a: `metadata_block.rs`, `opening_block.rs` (`--block`) & `src/core.rs` (`whole`) ] - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Spawns `omnicheck rust --block -v` on live Rust template blocks and `rust -v` on `src/core.rs`.
 *
 * Returns `((meta_code, meta_out), (open_code, open_out), (core_code, core_out))`.
 */                                                                                                                  // | || [B.1] DOC_BW    ||
#[must_use]                                                                                                          // | || [B.1] MU_BW     ||
pub fn run_live_block_and_whole_rust() -> ((i32, String), (i32, String), (i32, String)) {                            // | || [B.1] FN_BW     ||
    let tpl = track7_dir().join("validator/templates/rust");                                                         // | || [B.1] BW_TPL    ||
    let meta = tpl.join("metadata_block.rs").display().to_string();                                                  // | || [B.1] BW_MT     ||
    let open = tpl.join("opening_block.rs").display().to_string();                                                   // | || [B.1] BW_OP     ||
    let core_src = manifest_dir().join("src/core.rs").display().to_string();                                         // | || [B.1] BW_CR     ||
    let (c1, o1, _) = run_bin("omnicheck", &["rust", "--block", "-v", &meta]);                                       // | || [B.1] BW_1      ||
    let (c2, o2, _) = run_bin("omnicheck", &["rust", "--block", "-v", &open]);                                       // | || [B.1] BW_2      ||
    let (c3, o3, _) = run_bin("omnicheck", &["rust", "-v", &core_src]);                                              // | || [B.1] BW_3      ||
    ((c1, o1), (c2, o2), (c3, o3))                                                                                   // | || [B.1] BW_RET    ||
}                                                                                                                    // | || [B.1] FN_BWE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Hostile CRLF & Out-of-Order Block CLI Traps | Z=0 FAULT_CLI ]-------------------------------+ || [B.2] FAULTS    ||
// || | DOC: WHAT - Spawns `omnicheck rust` against CRLF and out-of-order block traps inside `TempDirGuard`.            | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms compiled whole-file hygiene traps exit `1` and emit `-1:ROLLBACK` verdicts cleanly.        | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Writes two temporary scratch `.rs` files and returns `(crlf_code, crlf_out, order_code, order_out)`.| || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Live CRLF & Out-of-Order Block Subprocess Traps ([MIN/REQ]) ]-------------------------------------  | || [B.2.1] FLT_FNS ||
// || | - - [ Group B.2.1.a: Windows CRLF & Swapped Block-Order CLI Checks ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Spawns `omnicheck rust` against CRLF and out-of-order block scratch files in `dir`.
 */                                                                                                                  // | || [B.2] DOC_FT    ||
#[must_use]                                                                                                          // | || [B.2] MU_FT     ||
pub fn run_core_cli_fault_traps(dir: &TempDirGuard) -> ((i32, String), (i32, String)) {                              // | || [B.2] FN_FT     ||
    let p_crlf = dir.write("sys_crlf.rs", sample_crlf_bytes());                                                      // | || [B.2] FT_CR     ||
    let bad_ord = b"// BLOCK 1:\n// BLOCK 3:\n// BLOCK 2:\n// BLOCK 4:\n// BLOCK 5:\n";                              // | || [B.2] FT_OR0    ||
    let p_ord = dir.write("sys_bad_order.rs", bad_ord);                                                              // | || [B.2] FT_OR     ||
    let (c1, o1, _) = run_bin("omnicheck", &["rust", &p_crlf.display().to_string()]);                                // | || [B.2] FT_R1     ||
    let (c2, o2, _) = run_bin("omnicheck", &["rust", &p_ord.display().to_string()]);                                 // | || [B.2] FT_R2     ||
    ((c1, o1), (c2, o2))                                                                                             // | || [B.2] FT_RET    ||
}                                                                                                                    // | || [B.2] FN_FTE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Stage-3 Gate, Stage-4 Receipt & Status Oracle | Z=0 ORACLE ]----------------------------------+ || [B.3] ORACLE    ||
// || | DOC: WHAT - Verifies Stage-3 filter gate, emits Stage-4 `CleanWaterFilterReceipt` (`0x0008`) & evals status.    | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Connects Stage-3 (`integrated`) cleanly into Stage-4 (`system`) Clean Water Filter capstone.        | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Gates `s1` on `screen_stage3_core_baseline()` and confirms live template blocks & `src/core.rs`.    | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Stage-3 Gate, Stage-4 Receipt Synthesizer & Oracle ([MIN/REQ]) ]----------------------------------- | || [B.3.1] ORACLE_F||
// || | - - [ Group B.3.1.a: Clean Water Filter Stage-4 Core Receipt (`0x0008`) ] - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/** Returns `true` when Stage-3 core screen cleanly clears advancement into Stage-4. */                              // | || [B.3] DOC_SG    ||
#[must_use]                                                                                                          // | || [B.3] MU_SG     ||
pub fn verify_stage3_core_filter_gate() -> bool {                                                                    // | || [B.3] FN_SG     ||
    let prev = screen_stage3_core_baseline();                                                                        // | || [B.3] SG_PR     ||
    can_advance_filter_stage(&prev, FILTER_TIER_SYSTEM)                                                              // | || [B.3] SG_RET    ||
}                                                                                                                    // | || [B.3] FN_SGE    ||
/** Synthesizes the Stage-4 Clean Water Filter receipt for `system::core` (`0x0008`). */                             // | || [B.3] DOC_FR    ||
#[must_use]                                                                                                          // | || [B.3] MU_FR     ||
pub fn sys_core_filter_receipt() -> CleanWaterFilterReceipt {                                                        // | || [B.3] FN_FR     ||
    let s1 = if verify_stage3_core_filter_gate() { 1 } else { -1 };                                                  // | || [B.3] FR_S1     ||
    let files_ok = track7_dir().join("validator/templates/rust/metadata_block.rs").is_file()                         // | || [B.3] FR_F0     ||
        && manifest_dir().join("src/core.rs").is_file();                                                             // | || [B.3] FR_F1     ||
    let s2 = if files_ok { 1 } else { -1 };                                                                          // | || [B.3] FR_S2     ||
    let s3 = if core_self_audit().is_ok() { 1 } else { -1 };                                                         // | || [B.3] FR_S3     ||
    let s4 = if CORE_SEALED == 1 && files_ok { 1 } else { -1 };                                                      // | || [B.3] FR_S4     ||
    make_filter_receipt(                                                                                             // | || [B.3] FR_M0     ||
        FILTER_TIER_SYSTEM,                                                                                          // | || [B.3] FR_M1     ||
        0x0001,                                                                                                      // | || [B.3] FR_M2     ||
        SYS_CORE_DIAG_LINKS,                                                                                         // | || [B.3] FR_M3     ||
        SYS_CORE_BATON_BIT,                                                                                          // | || [B.3] FR_M4     ||
        s1,                                                                                                          // | || [B.3] FR_M5     ||
        s2,                                                                                                          // | || [B.3] FR_M6     ||
        s3,                                                                                                          // | || [B.3] FR_M7     ||
        s4,                                                                                                          // | || [B.3] FR_M8     ||
    )                                                                                                                // | || [B.3] FR_ME     ||
}                                                                                                                    // | || [B.3] FN_FRE    ||
/** Evaluates the Stage-4 core system oracle into [`SysCoreStatus`]. */                                              // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub fn eval_sys_core_oracle() -> SysCoreStatus {                                                                     // | || [B.3] FN_EV     ||
    let rcpt = sys_core_filter_receipt();                                                                            // | || [B.3] EV_RC     ||
    if rcpt.tier_rank != FILTER_TIER_SYSTEM || rcpt.reserved != 0 {                                                  // | || [B.3] EV_H      ||
        SysCoreStatus::Halt                                                                                          // | || [B.3] EV_HR     ||
    } else if rcpt.t4_verdict == 1 && rcpt.earned_baton == SYS_CORE_BATON_BIT {                                      // | || [B.3] EV_P      ||
        SysCoreStatus::Proceed                                                                                     // ==| || [B.3] EV_PR     ||
    } else {                                                                                                         // | || [B.3] EV_R      ||
        SysCoreStatus::Rollback                                                                                      // | || [B.3] EV_RR     ||
    }                                                                                                                // | || [B.3] EV_E      ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Runs `omnicheck rust` on template blocks and `src/core.rs` from the real binary.       : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Keeps live `--block`/whole-file probes, CRLF/order traps & Stage-4 receipt       : || [B.4] INTERMED  ||
// ||   :   synthesis cleanly inside Block 3 so Block 4 owns every `#[test]` attribute (`no_leak=true`).                : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Tier-4 `rust_body.unit_test` proving live `ScopeMode::Block`   : || [B.4] ENGINE    ||
// ||   :   and whole-file `[META..CLOSING]` telemetry and Stage-4 Clean Water Filter closure (`0x0008`).               : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.unit_test | archetype=verification_probe | subsystems=3 | zero_deps=true       : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri                                                : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTRACT++||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Core System QA Bench    | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Core System 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]-----------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.unit_test : Stage-4 live `--block`/whole bench, Signal Triad, 4 `#[test]`s & Proof Sheet.  | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 compile-time calipers pinning Rev 5, `0x0008`, seals & 12B/16B PODs.       | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `sys_core_self_audit` verifying Rung-3 `core_self_audit` & Stage-3 gate.     | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `sys_core_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP`.              | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Sys Tests   : 4 live `#[test]` functions proving `--block`, `src/core.rs` & fault traps.   | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable 1x `sys_core_proof_sheet` (16B POD, earned baton `0x0008`).       | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`archetype=rust_unit_suite`).          | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED (`0x0008`) | 0:AWAIT | -1:ROLLBACK (`E-TEST-1021/1022`) | NULL:HALT (`E-TEST-1023`).   | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (6 Compile-Time Calipers) | Z=0 CALIBERS ]----------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 6 compile-time calipers for Rev 5, `0x0008`, Rung `1..3` seals & 12B/16B POD sizes.           | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Fails compilation immediately if lower-rung seals or Stage-4 POD sizes ever drift.                  | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluated at zero runtime cost by `rustc` before any live subprocess test runs.                     | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Seal, Baton & POD Calipers ([MIN/REQ]) ]---------------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Compile-Time Tier-4 Core System Invariants ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(                                                                                               // | || [A.1] REV_0     ||
    SYS_CORE_REV == 5 && SYS_CORE_BATON_BIT == 0x0008                                                                // | || [A.1] REV_1     ||
        && SYS_CORE_SECTIONS == 4 && SYS_CORE_TEST_COUNT == 4                                                        // | || [A.1] REV_2     ||
);                                                                                                                 // ==| || [A.1] REV_PIN   ||
const _: () = assert!(                                                                                               // | || [A.1] SLD_0     ||
    ERROR_SEALED == 1 && COMMON_SEALED == 1 && CORE_SEALED == 1 && SYS_CORE_STATIC_ASSERTS == 6                      // | || [A.1] SLD_1     ||
);                                                                                                                 // ==| || [A.1] SLD_PIN   ||
const _: () = assert!(SYS_CORE_DIAG_LINKS == 6 && FILTER_TIER_SYSTEM == 4);                                        // ==| || [A.1] LNK_PIN   ||
const _: () = assert!(std::mem::size_of::<SysCoreFlightCard>() == 12);                                             // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(std::mem::size_of::<SysCoreProofSheet>() == 16);                                             // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (SysCoreStatus::Proceed as i8) == 1 && (SysCoreStatus::Await as i8) == 0                                         // | || [A.1] T4_POS    ||
        && (SysCoreStatus::Rollback as i8) == -1 && (SysCoreStatus::Halt as i8) == -2                                // | || [A.1] T4_NEG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Suite Self-Audit) | Z=0 RUNTIME PROBE ]-------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `sys_core_self_audit` verifying Rung-3 `core_self_audit` & Stage-3 Clean Water gate.           | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guards against running Stage-4 scope checks over a broken Stage-3 integrated baseline.              | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive check consumed 1x by `sys_core_proof_sheet` and Block 4 `#[test]` verification.     | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Suite Self-Audit & Stage-3 Gate Probe ([MIN/REQ]) ]------------------------------------------------ | || [A.2.1] PROBE   ||
// || | - - [ Group A.2.1.a: Upstream Self-Audit & Stage-3 Gate Check ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Executes non-destructive Tier-4 suite self-audit across Rung-3 `core` and Stage-3 filter gate.
 *
 * # Errors
 * Returns `Err("[E-TEST-1023] ...")` if upstream self-audit fails, or `Err("[E-TEST-1022] ...")`
 * if the Stage-3 Clean Water Filter gate declines advancement.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn sys_core_self_audit() -> Result<(), &'static str> {                                                           // | || [A.2] SELF      ||
    if core_self_audit().is_err() {                                                                                  // | || [A.2] SA_UP     ||
        return Err("[E-TEST-1023] system::core self-audit failed: src/core self-audit failed");                      // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_UPE    ||
    if !verify_stage3_core_filter_gate() {                                                                           // | || [A.2] SA_SG     ||
        return Err("[E-TEST-1022] system::core failed: Stage-3 core filter gate declined");                          // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_SGE    ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `sys_core_triad_gate` (`Catch`/`Throw`/`Tripwire`) + 4-Signal Quad & `DAR_MAP`.                | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) when suite self-audit trips before reporting Stage-4 readiness upward.        | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `sys_core_self_audit()` first, then returns `eval_sys_core_oracle()`.                     | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Suite Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------ | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/** Runs the Tier-4 `system::core` Signal Triad gate returning [`SysCoreStatus`]. */                                 // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] TG_MU     ||
pub fn sys_core_triad_gate() -> SysCoreStatus {                                                                      // | || [A.3] TRIAD_FN  ||
    if sys_core_self_audit().is_err() {                                                                              // | || [A.3] GATE_WIRE ||
        return SysCoreStatus::Halt;                                                                                  // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    eval_sys_core_oracle()                                                                                         // ==| || [A.3] EVAL_RET  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State System Core Signal Semantics                        | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_0x0008@R20 | A.2=stage3_gate@R10 | A.3=triad_gate@R15 | A.4=four_sec_tests@R5                | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Live Four-Section System Core Tests | Z=0 SYS_TESTS ]-----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Executes 4 live Stage-4 `#[test]` cases proving `--block`, `src/core.rs` & fault traps.             | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms real CLI binaries validate standalone template blocks and whole-file `+1:STANDARD` cores.  | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Executed via `cargo test --test system_tests core::` with zero test leaks outside Block 4.          | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section System Core Test Functions ([STD]) ]-------------------------------------------------- | || [A.4.1] UNIT_FNS||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[test]                                                                                                              // | || [A.4] T1_ATTR   ||
fn test_sys_core_sec1_always_pass_block_templates_and_whole_core() {                                                 // | || [A.4] SEC1_PASS ||
    assert!(verify_stage3_core_filter_gate());                                                                       // | || [A.4] T1_SG     ||
    let ((cm, om), (co, oo), (cc, oc)) = run_live_block_and_whole_rust();                                            // | || [A.4] T1_RN     ||
    assert_eq!(cm, 0);                                                                                               // | || [A.4] T1_CM     ||
    assert!(om.contains("scope=block") && om.contains("[META] standard=1"));                                         // | || [A.4] T1_OM     ||
    assert_eq!(co, 0);                                                                                               // | || [A.4] T1_CO     ||
    assert!(oo.contains("scope=block") && oo.contains("[OPEN] standard=1"));                                         // | || [A.4] T1_OO     ||
    assert_eq!(cc, 0);                                                                                               // | || [A.4] T1_CC     ||
    assert!(                                                                                                         // | || [A.4] T1_OC0    ||
        oc.contains("scope=whole")                                                                                   // | || [A.4] T1_OC1    ||
            && oc.contains("OMNICHECK [rust] checked=1 errors=0 VERDICT: +1:PROCEED"),                               // | || [A.4] T1_OC2    ||
    );                                                                                                               // | || [A.4] T1_OC     ||
}                                                                                                                    // | || [A.4] T1_END    ||
#[test]                                                                                                              // | || [A.4] T2_ATTR   ||
fn test_sys_core_sec2_never_fail_crlf_and_out_of_order_traps() {                                                     // | || [A.4] SEC2_FAIL ||
    let g = TempDirGuard::new("sys_core_traps");                                                                     // | || [A.4] T2_G      ||
    let ((c1, o1), (c2, o2)) = run_core_cli_fault_traps(&g);                                                         // | || [A.4] T2_RN     ||
    assert_eq!(c1, 1);                                                                                               // | || [A.4] T2_C1     ||
    assert!(o1.contains("VERDICT: -1:ROLLBACK"));                                                                    // | || [A.4] T2_O1     ||
    assert_eq!(c2, 1);                                                                                               // | || [A.4] T2_C2     ||
    assert!(o2.contains("VERDICT: -1:ROLLBACK"));                                                                    // | || [A.4] T2_O2     ||
}                                                                                                                    // | || [A.4] T2_END    ||
#[test]                                                                                                              // | || [A.4] T3_ATTR   ||
fn test_sys_core_sec3_invariants_five_block_standard_telemetry() {                                                   // | || [A.4] SEC3_INV  ||
    let (_, _, (cc, oc)) = run_live_block_and_whole_rust();                                                          // | || [A.4] T3_RN     ||
    assert_eq!(cc, 0);                                                                                               // | || [A.4] T3_CC     ||
    for hdr in [                                                                                                     // | || [A.4] T3_L0     ||
        "[META] standard=1", "[OPEN] standard=1", "[BODY] standard=1",                                               // | || [A.4] T3_L1     ||
        "[AUDIT] standard=1", "[CLOSING] standard=1",                                                                // | || [A.4] T3_L2     ||
    ] {                                                                                                              // | || [A.4] T3_L3     ||
        assert!(oc.contains(hdr), "missing tier summary line: {hdr}");                                               // | || [A.4] T3_L4     ||
    }                                                                                                                // | || [A.4] T3_LE     ||
    assert_eq!(SYS_CORE_MODULE_ID, "omnicode.track7.validator.omnicheck.tests.system.core");                         // | || [A.4] T3_ID     ||
}                                                                                                                    // | || [A.4] T3_END    ||
#[test]                                                                                                              // | || [A.4] T4_ATTR   ||
fn test_sys_core_sec4_emergence_receipt_proof_and_readiness() {                                                      // | || [A.4] SEC4_EMER ||
    let rcpt = sys_core_filter_receipt();                                                                            // | || [A.4] T4_RC     ||
    assert_eq!(rcpt.tier_rank, FILTER_TIER_SYSTEM);                                                                  // | || [A.4] T4_TR     ||
    assert_eq!(rcpt.earned_baton, SYS_CORE_BATON_BIT);                                                               // | || [A.4] T4_BT     ||
    let ps = sys_core_proof_sheet();                                                                                 // | || [A.4] T4_PS     ||
    let card = sys_core_flight_card();                                                                               // | || [A.4] T4_FC     ||
    assert_proof_released(ps.earned_baton, ps.validity, ps.t4_verdict, "sys_core_proof");                            // | || [A.4] T4_PR     ||
    assert_eq!(sys_core_triad_gate(), SysCoreStatus::Proceed);                                                       // | || [A.4] T4_TG     ||
    assert_eq!(project_sys_core_double_rail(&card), "CLEAR:PROCEED");                                                // | || [A.4] T4_DR     ||
    assert_eq!(commit_sys_core_verdict(&card), Ok(SYS_CORE_BATON_BIT));                                              // | || [A.4] T4_CM     ||
    assert!(is_sys_core_ready() && sys_core_status() == "READY");                                                    // | || [A.4] T4_RDY    ||
}                                                                                                                    // | || [A.4] T4_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Tier-4 Core Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `SysCoreProofSheet` evaluating Sec 1..Sec 4 once (`1x`) + `0x0008` relay.           | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Hands Block 5 one verified Stage-4 POD without respawning subprocesses per readiness query.         | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `C.1` (`sys_core_flight_card`) & `C.4` (`commit_sys_core_verdict`).          | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound System Core Proof Sheet Synthesizer ([STD]) ]---------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `sys_core_proof_sheet` & Baton Interlock ] - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/** Evaluates Tier-4 `system::core` criteria once (`1x`) into [`SysCoreProofSheet`]. */                              // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn sys_core_proof_sheet() -> SysCoreProofSheet {                                                                 // | || [A.5] FN_PS     ||
    let sec1: i8 = if SYS_CORE_REV == 5 && ERROR_SEALED == 1 && COMMON_SEALED == 1                                   // | || [A.5] PS_S1A    ||
        && CORE_SEALED == 1 && verify_stage3_core_filter_gate()                                                      // | || [A.5] PS_S1B    ||
    {                                                                                                                // | || [A.5] PS_S1C    ||
        1                                                                                                            // | || [A.5] PS_S1D    ||
    } else {                                                                                                         // | || [A.5] PS_S1E    ||
        -2                                                                                                           // | || [A.5] PS_S1F    ||
    };                                                                                                               // | || [A.5] PS_S1     ||
    let sec2: i8 = if sys_core_self_audit().is_ok() { 1 } else { -2 };                                               // | || [A.5] PS_S2     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 {                                                                         // | || [A.5] PS_S3A    ||
        eval_sys_core_oracle() as i8                                                                                 // | || [A.5] PS_S3B    ||
    } else {                                                                                                         // | || [A.5] PS_S3C    ||
        SysCoreStatus::Halt as i8                                                                                    // | || [A.5] PS_S3D    ||
    };                                                                                                               // | || [A.5] PS_S3E    ||
    let sec4: i8 = if sec1 > 0 && sec2 > 0 && sec3 >= 0 && SYS_CORE_SEALED == 1 { 1 } else { sec3 };                 // | || [A.5] PS_S4     ||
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
        1023                                                                                                         // | || [A.5] PS_E3     ||
    } else {                                                                                                         // | || [A.5] PS_E4     ||
        1022                                                                                                         // | || [A.5] PS_E5     ||
    };                                                                                                               // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (SYS_CORE_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                   // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    SysCoreProofSheet {                                                                                              // | || [A.5] PS_LIT    ||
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
// ||   : For Everyday Builders: Confirms single-block and whole-file Rust checks pass live from the real CLI binary.   : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pins 6 static calipers, `sys_core_self_audit`, Signal Triad, 4 `#[test]` cases   : || [A.6] INTERMED  ||
// ||   :   & executable `sys_core_proof_sheet` inside Block 4 certifying Stage-4 core CLI behavior (`0x0008`).         : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Tier-4 `rust_unit_suite` closing Clean Water Filter Stage-4    : || [A.6] ENGINE    ||
// ||   :   core verification across `--block` template blocks, whole `src/core.rs`, and CRLF/order traps.              : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Suite Readiness : `sys_core_flight_card`, `is_sys_core_ready` & status port.        | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors  : Live Double-Rail & Tryte5 projectors + 4 safe-stop exits.         | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Suite Seal      : `SYS_CORE_MODULE_ID`, `SYS_CORE_SEALED` & Block 4 A.5 ref.        | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate     : `can_commit_sys_core`, `commit_sys_core_verdict` & contract.      | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd  : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Suite Flight Card & Readiness Port (`main()` [OMITTED]) | Z=0 EXEC ]---------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Populates 12B `SysCoreFlightCard` & publishes `is_sys_core_ready` & `sys_core_status`.              | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives `tests/system/main.rs` one O(1) readiness port for Stage-4 core E2E verification (`0x0008`).  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Block 4 `sys_core_proof_sheet()` once (`1x`) without respawning subprocesses.             | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Suite Flight Card & Readiness Handshake ([MIN/REQ]) ]---------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Rollup & Status Port ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/** Populates a 12-byte stack [`SysCoreFlightCard`] from [`sys_core_proof_sheet`] (`1x`). */                         // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn sys_core_flight_card() -> SysCoreFlightCard {                                                                 // | || [C.1] FN_FC     ||
    let ps = sys_core_proof_sheet();                                                                                 // | || [C.1] FC_PS     ||
    SysCoreFlightCard {                                                                                              // | || [C.1] FC_LIT    ||
        static_asserts: SYS_CORE_STATIC_ASSERTS,                                                                     // | || [C.1] FC_SA     ||
        unit_tests: SYS_CORE_TEST_COUNT,                                                                             // | || [C.1] FC_UT     ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        sections: SYS_CORE_SECTIONS,                                                                                 // | || [C.1] FC_SEC    ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/** Returns `true` when `system::core` earns its Stage-4 baton (`0x0008`). */                                        // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_sys_core_ready() -> bool {                                                                                 // | || [C.1] FN_RDY    ||
    sys_core_proof_sheet().earned_baton != 0                                                                         // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/** Returns `"READY"` or `"UNAVAILABLE"` for Tier-4 core system diagnostics. */                                      // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn sys_core_status() -> &'static str {                                                                           // | || [C.1] FN_STS    ||
    if is_sys_core_ready() { "READY" } else { "UNAVAILABLE" }                                                        // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || | NOTE (Test Harness): Custom `fn main()` is intentionally [OMITTED]; `cargo test` drives Block 4 `#[test]`s.     | || [C.1] OMIT_NOTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Live Double-Rail DAR Projectors | Z=0 PROJECT ]--------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `SysCoreFlightCard` onto 4 safe-stop T4 exits, Double-Rail labels & Tryte5 octets.         | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `--block` & whole-file CLI scope faults legible for DAR triage across real OS boundaries.     | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors reverse-walk `Closing <-- Audit <-- Live Binary` onto `CLEAR/THROW/TRIP`.          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live Projectors ([MIN/REQ]) ]----------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Reverse-Walk Rails & Projection Functions ] - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Stage-4 `--block`/whole CLI suite earns baton `0x0008`, 6 links -> Filter closed )  | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( System core suite resting calmly at Tryte5 245 pending review )                     | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Scope check or trap drift -> `E-TEST-1021/1022` back to failing executable )        | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken caliper or upstream self-audit halts closed at `E-TEST-1023` Tryte5 243 )    | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/** Projects a [`SysCoreFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` label. */                         // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_sys_core_double_rail(card: &SysCoreFlightCard) -> &'static str {                                // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (SysCoreStatus::Halt as i8) {                                         // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (SysCoreStatus::Rollback as i8) {                                                     // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (SysCoreStatus::Await as i8) {                                                        // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/** Projects a [`SysCoreFlightCard`] onto its Tryte5 sentinel octet (`243..=246`). */                                // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_sys_core_tryte5(card: &SysCoreFlightCard) -> u8 {                                               // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= (SysCoreStatus::Halt as i8) {                                         // | || [C.2] PT5_H     ||
        Tryte5Trunk::Halt.as_u8()                                                                                    // | || [C.2] PT5_HR    ||
    } else if card.micro_si == (SysCoreStatus::Rollback as i8) {                                                     // | || [C.2] PT5_R     ||
        Tryte5Trunk::Rollback.as_u8()                                                                                // | || [C.2] PT5_RR    ||
    } else if card.micro_si == (SysCoreStatus::Await as i8) {                                                        // | || [C.2] PT5_A     ||
        Tryte5Trunk::Await.as_u8()                                                                                   // | || [C.2] PT5_AR    ||
    } else {                                                                                                         // | || [C.2] PT5_P     ||
        Tryte5Trunk::Proceed.as_u8()                                                                               // ==| || [C.2] PT5_PR    ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Suite Identity Seal & Earned Baton | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `SYS_CORE_MODULE_ID` matching Block 1 `@id` and `SYS_CORE_SEALED` baton (`1`).            | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Lets `tests/system/main.rs` anchor Rung-3 Stage-4 E2E verification at compile time (`0x0008`).      | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Suite Identity Constant & Baton Pin ([MIN/REQ]) ]-------------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Suite ID & Seal Baton ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/** Canonical dot-separated identity matching Block 1 `@id` for `tests.system.core`. */                              // | || [C.3] DOC_ID    ||
pub const SYS_CORE_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.tests.system.core";                        // | || [C.3] SEAL_ID   ||
/** Earned compile-time verification baton certifying Tier-4 core system closure (`1`). */                           // | || [C.3] DOC_SLD   ||
pub const SYS_CORE_SEALED: u32 = 1;                                                                                // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Suite Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in `const fn` (`can_commit_sys_core` & `commit_sys_core_verdict`).              | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases Rung-3 Stage-4 baton `0x0008` ONLY when all 4 sections clear with zero padding drift.      | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_sys_core` checks 12B POD pins; `commit_sys_core_verdict` emits `Ok(0x0008)`.            | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Stage-4 Baton Emitter ([STD]) ]--------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On Predicate & Atomic Stage-4 Core Gate ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
/** Pure `const` Commit Law predicate verifying whether `card` may release Stage-4 `0x0008`. */                      // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_sys_core(card: &SysCoreFlightCard) -> bool {                                                 // | || [C.4] FN_CAN    ||
    SYS_CORE_SEALED == 1                                                                                             // | || [C.4] CAN_SLD   ||
        && !SYS_CORE_MODULE_ID.is_empty()                                                                            // | || [C.4] CAN_ID    ||
        && card.static_asserts == SYS_CORE_STATIC_ASSERTS                                                            // | || [C.4] CAN_SA    ||
        && card.unit_tests == SYS_CORE_TEST_COUNT                                                                    // | || [C.4] CAN_UT    ||
        && card.sections == SYS_CORE_SECTIONS                                                                        // | || [C.4] CAN_SEC   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (SysCoreStatus::Await as i8)                                                             // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_sys_core`] before releasing Stage-4 baton `0x0008`.
 *
 * # Errors
 * Returns `Err("E-TEST-1023")` on halt or `Err("E-TEST-1021")` on rollback.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_sys_core_verdict(                                                                                // | || [C.4] FN_CMT0   ||
    card: &SysCoreFlightCard,                                                                                        // | || [C.4] FN_CMT1   ||
) -> Result<u32, &'static str> {                                                                                     // | || [C.4] FN_CMT    ||
    if !can_commit_sys_core(card) {                                                                                  // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (SysCoreStatus::Halt as i8) {                                     // | || [C.4] CMT_H     ||
            return Err("E-TEST-1023");                                                                               // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        return Err("E-TEST-1021");                                                                                   // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(SYS_CORE_BATON_BIT)                                                                                         // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to DAR triage.         | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.unit_test | archetype=rust_test_suite | role=unit_test_suite               | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=test_harness | flight_card=true | readiness_probe=true | module_id=true            | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms single-block and whole-file Rust checks work from the real shell binary.      : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Feeds 12B `SysCoreFlightCard` from Block 4 `A.5` (`1x`), projects                : || [C.5] INTERMED  ||
// ||   :   Double-Rail/Tryte5 & releases Stage-4 baton `0x0008` (`6` coded links) into `tests/system/main.rs`.         : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Tier-4 Clean Water Filter core E2E closure across `--block` template    : || [C.5] ENGINE    ||
// ||   :   blocks, whole `src/core.rs`, and CRLF/order traps sealed with ALGO-02 V2 3rd key witness.                   : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Stage-4 core E2E suite earns `0x0008` (`6` links); Clean Water complete.   : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : System core suite pauses calmly at Tryte5 245 without mutating repo.       : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Live scope check or trap drift routes back via `E-TEST-1021/1022`.         : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken caliper or upstream self-audit halts closed via `E-TEST-1023`.      : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Ecclesiastes 1:15 (open:WEB) [C71.81[0----]]                                             : || [C.5] 3RD_KEY   ||
// ||   :   "That which is crooked can't be made straight; and that which is lacking can't be counted."                 : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
