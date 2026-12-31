// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Shared Test Workspace & Subprocess Leaf | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, std-only test harness chassis & seams.    | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Unit-Test Identity ] - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omnicheck/tests/common/workspace.rs                                                    | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.tests.common.workspace                                       | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Verification Floor - Shared Workspace Paths, RAII TempDir & Binary Runner Leaf           | || [M.2] LAYER     ||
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
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Test Workbench Seams ([MIN/REQ]) ]-------------------------- | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Track 7 Verification Floor (`omnicheck` + `omnitool`)                                   | || [M.4] SYSTEM    ||
// || | @role          Resolve Repo Anchors, Guard RAII TempDirs & Spawn Binaries Across All 4 Verification Tiers       | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Shared Test Workspace Leaf)                       | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(1) path anchors + atomic collision-free RAII temp dirs + subprocess capture                    | || [M.5] SCALE     ||
// || | @format        rust_vault_unit_test                                                                             | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 (anchor) | IDEAL=4 (4 test tiers) | MAX=16B ProofSheet                    | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests class:rust_metadata.unit_test schema_tier:standard                                  | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: tests/common/mod.rs | used_by: functional, unit, integrated, system test binaries        | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Zero external test crates; `TempDirGuard` removes scratch directories deterministically.      | || [M.6] INVAR 2   ||
// || |                3. Zero `#[test]` attributes in shared helper leaves so test binaries never duplicate runs.      | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 1 Chronicles 29:4                                                                              : || [Z:-1] KJV (0)  ||
// ||   :   "Even three thousand talents of gold, of the gold of Ophir, and seven thousand talents of refined silver,   : || [Z:-1] KJV_TXT  ||
// ||   :    to overlay the walls of the houses withal:"                                                                : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web 1 Peter 5:12                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "Through Silvanus, our faithful brother, as I consider him, I have written to you briefly, exhorting, and   : || [Z:-1] WEB_TXT  ||
// ||   :    testifying that this is the true grace of God in which you stand."                                         : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C45.233[++0++]] (1 Chronicles 29:4) | [C125.113[00-0+]] (1 Peter 5:12) dual-witness coords    : || [Z:-1] ANCHOR   ||
// ||   : @principle     Clean scratch rooms and faithful path anchors keep every test tier steady and isolated         : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:2402dc7ee9fab76100718a79:4ce9e6a59b70eeabb1c469e11f4d6b530edb3fb1b346c21f      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Finds repo folders, makes tidy temporary folders that clean themselves up, and       : || [M.8] HUMAN     ||
// ||   :     runs `omnicheck` and `omnitool` commands cleanly so tests focus strictly on verifying behavior.           : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Houses `manifest_dir`, `track7_dir`, `omnicode_root`, `track0_dir`,            : || [M.8] INTERMED  ||
// ||   :     `rules_dir`, `TempDirGuard`, `resolve_bin`, and `run_bin` cleanly beneath `tests/common/mod.rs`.          : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Shared workbench leaf (`0x01`, `E-TEST-0011..0013`) keeping           : || [M.8] ENGINE    ||
// ||   :     filesystem and process I/O completely out of `tests/common/mod.rs` so the hub remains zero-heap.          : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.unit_test | modules=10 | tags=24 | seal=V2 | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, unit-test ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.         : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Workspace Paths & Guard Ontology  | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Imports | O.3 Pins | O.4 Guard & PODs | O.5 Model | O.6 Gate      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Workspace Leaf Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.unit_test : Shared test path resolver, RAII scratch dir & subprocess launcher leaf.     | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Leaf Rustdoc & Allow : Closed `/*! ... */` docs + `#![allow(dead_code)]` for 4 binaries.   | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Zero-Dep Firewall    : Strictly `std::{fs,path,process,sync}` + `omnicheck::error`.        | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Pins & Diag Codes    : Rev 5, baton `0x01`, `TEMP_SEQ` counter & `DIAG_TEST_WORKSPACE_*`.  | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Guard & Proof PODs   : `TempDirGuard`, `WorkspaceStatus`, 12B Card & 16B ProofSheet.       | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Leaf Multi-Line Rustdoc & Dead-Code Allowance | Z=0 THRESHOLD ]----------------------------------------+ || [O.1] SUITE_DOC ||
// || | DOC: WHAT - Documents shared repo anchor resolution, RAII temp dirs & subprocess launching across 4 test tiers. | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Shared test helpers compile into 4 Cargo test binaries that each use a subset of exported helpers.  | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses Option A multi-line `/*! ... */` plus `#![allow(dead_code)]` cleanly inside `O.1.1`.           | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Documentation & Allow Latch ([MIN/REQ]) ]---------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Module Documentation & Diagnostic Code Map ] - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Shared Track 7 test workspace path resolvers, RAII scratch directories & subprocess runners.
 *
 * # Diagnostic & DAR Codes
 * - `[E-AUDT-0011 | Tryte5 248/0xF8 TrapBus  | -1:ROLLBACK]`: Expected Track 7 anchor missing.
 * - `[E-AUDT-0012 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Temp workspace or binary error.
 * - `[E-AUDT-0013 | Tryte5 243/0xF3 Halt     | NULL:HALT  ]`: Workspace self-audit tripwire.
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
#![allow(dead_code)]                                                                                               // ==| || [PIN] ALLOW_DC  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-Dep Standard & Diagnostic Import Firewall | Z=0 FIREWALL ]----------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits strictly `std` filesystem/process/atomic primitives and `omnicheck::error` diagnostic types. | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Zero external dev-dependencies keep offline `cargo test` builds fast, reproducible, and self-owned. | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports confined strictly to `O.2.1` with zero leakage into Blocks 3, 4, or 5.       | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library & Rung-1 Diagnostic Bindings ([MIN/REQ]) ]---------------------------------------- | || [O.2.1] TARGET  ||
// || | - - [ Group O.2.1.a: Std FS/Process/Atomic & OmniDiagCode Imports ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::fs;                                                                                                         // | || [O.2] USE_FS    ||
use std::path::{Path, PathBuf};                                                                                      // | || [O.2] USE_PATH  ||
use std::process::{self, Command};                                                                                   // | || [O.2] USE_PROC  ||
use std::sync::atomic::{AtomicUsize, Ordering};                                                                      // | || [O.2] USE_ATM   ||
use omnicheck::error::{DiagDomain, DiagLevel, OmniDiagCode, Tryte5Trunk};                                          // ==| || [O.2] USE_ERR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Workspace Pins, Sequence Counter & Codes | Z=0 PINS ]----------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x01`, atomic `TEMP_SEQ` counter & `DIAG_TEST_WORKSPACE_*` codes.          | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Process-unique suffixes prevent concurrent test threads from colliding on scratch directories.      | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified statically by Block 4 `A.1` const calipers before Block 5 readiness checks run.            | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Baton Bit, Atomic Sequence & Diagnostic Codes ([MIN/REQ]) ]------------------------------ | || [O.3.1] VECTORS ||
// || | - - [ Group O.3.1.a: Workspace Pins & E-AUDT-0011..0013 Codes ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/** Shared test workspace leaf ABI revision pin (`Rev 5`). */                                                        // | || [O.3] DOC_REV   ||
pub const WORKSPACE_REV: u32 = 5;                                                                                  // ==| || [PIN] REV=5     ||
/** Earned child baton bit for `tests::common::workspace` (`0x01`). */                                               // | || [O.3] DOC_BTN   ||
pub const WORKSPACE_BATON_BIT: u32 = 0x01;                                                                         // ==| || [PIN] BATON=01  ||
/** Process-wide monotonic suffix guaranteeing collision-free scratch directories. */                                // | || [O.3] DOC_SEQ   ||
static TEMP_SEQ: AtomicUsize = AtomicUsize::new(1);                                                                  // | || [O.3] SEQ_DEF   ||
/** Diagnostic code `[E-AUDT-0011 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]` for missing anchor. */                   // | || [O.3] DOC_D1    ||
pub const DIAG_TEST_WORKSPACE_MISSING: OmniDiagCode =                                                                // | || [O.3] D1_DEF    ||
    OmniDiagCode::with_trunk(DiagLevel::Error, DiagDomain::Audit, 11, Tryte5Trunk::TrapBus);                         // | || [PIN] E_0011    ||
/** Diagnostic code `[E-AUDT-0012 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]` for temp/bin fault. */                  // | || [O.3] DOC_D2    ||
pub const DIAG_TEST_WORKSPACE_IO: OmniDiagCode =                                                                     // | || [O.3] D2_DEF    ||
    OmniDiagCode::with_trunk(DiagLevel::Error, DiagDomain::Audit, 12, Tryte5Trunk::Rollback);                        // | || [PIN] E_0012    ||
/** Diagnostic code `[E-AUDT-0013 | Tryte5 243/0xF3 Halt | NULL:HALT]` for workspace self-audit. */                  // | || [O.3] DOC_D3    ||
pub const DIAG_TEST_WORKSPACE_SELF_AUDIT: OmniDiagCode =                                                             // | || [O.3] D3_DEF    ||
    OmniDiagCode::with_trunk(DiagLevel::Error, DiagDomain::Audit, 13, Tryte5Trunk::Halt);                          // ==| || [PIN] E_0013    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: RAII TempDirGuard, WorkspaceStatus, 12B Card & 16B Proof Sheet | Z=0 ONTOLOGY ]------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `TempDirGuard`, `WorkspaceStatus`, 12B `WorkspaceFlightCard` & 16B `WorkspaceProofSheet`.   | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Declares RAII temp directory ownership and exact C-ABI POD records cleanly before Block 3 impls.    | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(i8)]` enum + `#[repr(C)]` zero-padding PODs pinned statically in Block 4 `A.1`.             | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: RAII Scratch Directory Handle & Status PODs ([STD]) ]---------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: TempDirGuard, WorkspaceStatus, 12B Flight Card & 16B Proof Sheet ] - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/** Owned scratch directory automatically removed on [`Drop`]. */                                                    // | || [O.4] DOC_TDG   ||
pub struct TempDirGuard {                                                                                            // | || [O.4] TDG_DEF   ||
    /** Absolute filesystem path to the isolated scratch workspace root. */                                          // | || [O.4] TDG_F1    ||
    path: PathBuf,                                                                                                   // | || [O.4] TDG_PTH   ||
}                                                                                                                    // | || [O.4] TDG_END   ||
/** Quad-state T4 outcome for `tests::common::workspace` verification (`+1/0/-1/-2`). */                             // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum WorkspaceStatus {                                                                                           // | || [O.4] ST_DEF    ||
    /** Repo anchors (`track.toml`, `validator/rules/`) exist cleanly (`+1:PROCEED`). */                             // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Partial or non-binary workspace check resting cleanly (`0:AWAIT`). */                                        // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** Expected workspace directory or binary missing (`-1:ROLLBACK`). */                                           // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Workspace self-audit or Rev 5 caliper tripped fail-closed (`NULL:HALT`). */                                  // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/** Fixed 12-byte `#[repr(C)]` zero-padding Workspace Flight Card POD. */                                            // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct WorkspaceFlightCard {                                                                                     // | || [O.4] FC_DEF    ||
    /** Count of static assertions pinned in Block 4 (`5`). */                                                       // | || [O.4] FC_F1     ||
    pub static_asserts: u32,                                                                                         // | || [POD] ASSERTS   ||
    /** Earned child baton bit (`WORKSPACE_BATON_BIT == 0x01` when ready, else `0`). */                              // | || [O.4] FC_F2     ||
    pub baton_bit: u32,                                                                                              // | || [POD] BATON     ||
    /** Macro CPI- rail ground clarity (`+1` clear, `-2` trip). */                                                   // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /** Micro -SI rail workspace status (`+1`, `0`, `-1`, `-2`). */                                                  // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /** Track 0 aligned Tryte5 sentinel trunk byte (`243..=255`). */                                                 // | || [O.4] FC_F5     ||
    pub tryte5_trunk: u8,                                                                                            // | || [POD] TRUNK     ||
    /** Explicit zero alignment pad byte locking exact 12-byte ABI size. */                                          // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/** Fixed 16-byte `#[repr(C)]` zero-padding Workspace Proof Sheet POD synthesized in Block 4. */                     // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct WorkspaceProofSheet {                                                                                     // | || [O.4] PS_DEF    ||
    /** Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`). */                                     // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold). */                               // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else DAR subcode (`11..=13`). */                                                            // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 static calipers verdict (`+1` or `-2`). */                                                         // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 self-audit verdict (`+1` or `-2`). */                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 live anchor probe verdict (`+1`, `0`, `-1`, or `-2`). */                                           // | || [O.4] PS_F6     ||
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
// ||   : For Everyday Builders: Keeps path helpers and self-cleaning temp folders tidy in one reusable workbench leaf. : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Declares `TempDirGuard`, `TEMP_SEQ`, and 12B/16B PODs before Block 3 implements  : || [O.5] INTERMED  ||
// ||   :   repo path resolution and `Command::new` binary spawning across all 4 Cargo integration test binaries.       : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep test-workbench leaf (`0x01`) pinning `E-AUDT-0011..0013` and   : || [O.5] ENGINE    ||
// ||   :   12B/16B `#[repr(C)]` PODs with `#![allow(dead_code)]` for multi-binary Cargo test compilation.              : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.unit_test | zero_deps=true | zero_unsafe=true | repr_c=true                : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Path Anchors, RAII TempDir & Bin Runners  | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Path Anchors | [B.2] Guard & Runner | [B.3] Status Eval | [B.4] WHY/Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] rust_body.unit_test : Workspace path resolvers, RAII scratch dir & binary subprocess runners.         | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Path Anchors     : `manifest_dir`, `track7_dir`, `omnicode_root`, `track0_dir`, `rules_dir`. | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Guard & Runner   : `TempDirGuard` (RAII `Drop`), `resolve_bin` & `run_bin` subprocess tool.  | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Status Evaluator : `eval_workspace_status` & `workspace_diag_for_status` (`E-AUDT-0011..13`).| || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY : Strict zero-`#[test]` Body boundary + `@body_contract`.                   | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Canonical Clean-Room Workspace Path Resolvers | Z=0 PATH_ANCHORS ]----------------------------+ || [B.1] PATHS     ||
// || | DOC: WHAT - Resolves `manifest_dir`, `track7_dir`, `omnicode_root`, `track0_dir`, and `rules_dir`.              | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Anchors every test tier off `CARGO_MANIFEST_DIR` so tests pass from any working directory.          | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Deterministic `PathBuf` parent climbs without environment guesswork or hardcoded home paths.        | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Clean-Room Track & Rule Path Resolvers ([MIN/REQ]) ]----------------------------------------------- | || [B.1.1] PATH_FN ||
// || | - - [ Group B.1.1.a: Manifest, Track 7, Root, Track 0 & Rules Anchors ] - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Returns the Cargo manifest directory of `omnicheck` (`validator/omnicheck`).
 */                                                                                                                  // | || [B.1] DOC_MD    ||
#[must_use]                                                                                                          // | || [B.1] MU_MD     ||
pub fn manifest_dir() -> PathBuf {                                                                                   // | || [B.1] FN_MD     ||
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))                                                                        // | || [B.1] MD_RET    ||
}                                                                                                                    // | || [B.1] FN_MDE    ||
/**
 * Discovers the clean-room `omnicode/` workspace root across env, manifest, and cwd ancestors.
 *
 * # Arguments
 * None (inspects `OMNICODE_WORKSPACE_ROOT`, `CARGO_MANIFEST_DIR`, and `std::env::current_dir`).
 *
 * # Returns
 * `Some(PathBuf)` pointing to the `omnicode/` directory holding Track 0 and Track 7, else `None`.
 */                                                                                                                  // | || [B.1] DOC_DSC   ||
fn discover_omnicode_root() -> Option<PathBuf> {                                                                     // | || [B.1] FN_DSC    ||
    let t7_rel = "<TRACK 7> : {Toolchain, Validation, Ops & Publishing}/track.toml";                                 // | || [B.1] DSC_T7    ||
    let t0_rel = "<TRACK 0> : {Silicon, Boot & Hardware Probes}";                                                    // | || [B.1] DSC_T0    ||
    let seeds = [                                                                                                    // | || [B.1] DSC_S0    ||
        std::env::var_os("OMNICODE_WORKSPACE_ROOT").map(PathBuf::from),                                              // | || [B.1] DSC_S1    ||
        Some(manifest_dir()),                                                                                        // | || [B.1] DSC_S2    ||
        std::env::current_dir().ok(),                                                                                // | || [B.1] DSC_S3    ||
    ];                                                                                                               // | || [B.1] DSC_SE    ||
    for seed in seeds.into_iter().flatten() {                                                                        // | || [B.1] DSC_L0    ||
        for anc in seed.ancestors() {                                                                                // | || [B.1] DSC_L1    ||
            if anc.join(t7_rel).is_file() && anc.join(t0_rel).is_dir() {                                             // | || [B.1] DSC_C1    ||
                return Some(anc.to_path_buf());                                                                      // | || [B.1] DSC_R1    ||
            }                                                                                                        // | || [B.1] DSC_E1    ||
            let nested = anc.join("omnicode");                                                                       // | || [B.1] DSC_N0    ||
            if nested.join(t7_rel).is_file() && nested.join(t0_rel).is_dir() {                                       // | || [B.1] DSC_C2    ||
                return Some(nested);                                                                                 // | || [B.1] DSC_R2    ||
            }                                                                                                        // | || [B.1] DSC_E2    ||
        }                                                                                                            // | || [B.1] DSC_LE1   ||
    }                                                                                                                // | || [B.1] DSC_LE0   ||
    None                                                                                                             // | || [B.1] DSC_NONE  ||
}                                                                                                                    // | || [B.1] FN_DSCE   ||
/**
 * Returns the Track 7 root directory containing `track.toml` and `TRACK.adoc`.
 */                                                                                                                  // | || [B.1] DOC_T7    ||
#[must_use]                                                                                                          // | || [B.1] MU_T7     ||
pub fn track7_dir() -> PathBuf {                                                                                     // | || [B.1] FN_T7     ||
    if let Some(local) = manifest_dir().parent().and_then(Path::parent) {                                            // | || [B.1] T7_L0     ||
        if local.join("track.toml").is_file() {                                                                      // | || [B.1] T7_L1     ||
            return local.to_path_buf();                                                                              // | || [B.1] T7_L2     ||
        }                                                                                                            // | || [B.1] T7_L3     ||
    }                                                                                                                // | || [B.1] T7_LE     ||
    omnicode_root().join("<TRACK 7> : {Toolchain, Validation, Ops & Publishing}")                                    // | || [B.1] T7_RET    ||
}                                                                                                                    // | || [B.1] FN_T7E    ||
/**
 * Returns the clean-room `omnicode/` workspace root directory.
 */                                                                                                                  // | || [B.1] DOC_OR    ||
#[must_use]                                                                                                          // | || [B.1] MU_OR     ||
pub fn omnicode_root() -> PathBuf {                                                                                  // | || [B.1] FN_OR     ||
    let t0_rel = "<TRACK 0> : {Silicon, Boot & Hardware Probes}";                                                    // | || [B.1] OR_T0     ||
    let parent_root = manifest_dir()                                                                                 // | || [B.1] OR_P0     ||
        .parent()                                                                                                    // | || [B.1] OR_P1     ||
        .and_then(Path::parent)                                                                                      // | || [B.1] OR_P2     ||
        .and_then(Path::parent)                                                                                      // | || [B.1] OR_P3     ||
        .map(Path::to_path_buf);                                                                                     // | || [B.1] OR_P4     ||
    if let Some(ref p) = parent_root {                                                                               // | || [B.1] OR_C0     ||
        if p.join(t0_rel).is_dir() {                                                                                 // | || [B.1] OR_C1     ||
            return p.clone();                                                                                        // | || [B.1] OR_C2     ||
        }                                                                                                            // | || [B.1] OR_C3     ||
    }                                                                                                                // | || [B.1] OR_CE     ||
    if let Some(found) = discover_omnicode_root() {                                                                  // | || [B.1] OR_D0     ||
        return found;                                                                                                // | || [B.1] OR_D1     ||
    }                                                                                                                // | || [B.1] OR_DE     ||
    parent_root.expect("Track 7 root must sit inside omnicode/")                                                     // | || [B.1] OR_RET    ||
}                                                                                                                    // | || [B.1] FN_ORE    ||
/**
 * Returns the Track 0 root directory (`<TRACK 0> : {Silicon, Boot & Hardware Probes}`).
 */                                                                                                                  // | || [B.1] DOC_T0    ||
#[must_use]                                                                                                          // | || [B.1] MU_T0     ||
pub fn track0_dir() -> PathBuf {                                                                                     // | || [B.1] FN_T0     ||
    omnicode_root().join("<TRACK 0> : {Silicon, Boot & Hardware Probes}")                                            // | || [B.1] T0_RET    ||
}                                                                                                                    // | || [B.1] FN_T0E    ||
/**
 * Returns the Track 7 rule contract directory (`validator/rules`).
 */                                                                                                                  // | || [B.1] DOC_RL    ||
#[must_use]                                                                                                          // | || [B.1] MU_RL     ||
pub fn rules_dir() -> PathBuf {                                                                                      // | || [B.1] FN_RL     ||
    let local = manifest_dir().join("../rules");                                                                     // | || [B.1] RL_LOC    ||
    if local.is_dir() {                                                                                              // | || [B.1] RL_C0     ||
        return local;                                                                                                // | || [B.1] RL_C1     ||
    }                                                                                                                // | || [B.1] RL_CE     ||
    track7_dir().join("validator/rules")                                                                             // | || [B.1] RL_RET    ||
}                                                                                                                    // | || [B.1] FN_RLE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> RAII TempDirGuard & Subprocess Binary Runners | Z=0 WORKSPACE_IO ]--------------------------+ || [B.2] GUARD_IO  ||
// || | DOC: WHAT - Implements leak-free `TempDirGuard` (`new`, `path`, `write`, `Drop`), `resolve_bin`, and `run_bin`. | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Isolates scratch fixtures per test case and cleans temp directories automatically even on panic.    | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Uses `TEMP_SEQ` + PID suffixes for uniqueness and `Command::new` from `omnicode_root()`.            | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: TempDirGuard Methods, Drop & Binary Invocation ([MIN/REQ]) ]--------------------------------------- | || [B.2.1] IO_FNS  ||
// || | - - [ Group B.2.1.a: Collision-Free Scratch Workspace & CLI Runner ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
impl TempDirGuard {                                                                                                  // | || [B.2] IMPL_TD   ||
    /**
     * Creates an isolated scratch directory under `std::env::temp_dir()`.
     *
     * # Panics
     * Panics with `[E-AUDT-0012]` context if the OS refuses scratch directory creation.
     */                                                                                                              // | || [B.2] DOC_NEW   ||
    #[must_use]                                                                                                      // | || [B.2] MU_NEW    ||
    pub fn new(tag: &str) -> Self {                                                                                  // | || [B.2] FN_NEW    ||
        let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);                                                          // | || [B.2] NEW_SEQ   ||
        let name = format!("omnicheck_test_{tag}_{}_{seq}", process::id());                                          // | || [B.2] NEW_NM    ||
        let dir = std::env::temp_dir().join(name);                                                                   // | || [B.2] NEW_DIR   ||
        let _ = fs::remove_dir_all(&dir);                                                                            // | || [B.2] NEW_RM    ||
        fs::create_dir_all(&dir).unwrap_or_else(|e| {                                                                // | || [B.2] NEW_MK0   ||
            panic!("[{}] scratch dir create failed: {e}", DIAG_TEST_WORKSPACE_IO)                                    // | || [B.2] NEW_MK1   ||
        });                                                                                                          // | || [B.2] NEW_MK2   ||
        Self { path: dir }                                                                                           // | || [B.2] NEW_RET   ||
    }                                                                                                                // | || [B.2] FN_NEWE   ||
    /**
     * Returns the filesystem path to the isolated scratch workspace root.
     */                                                                                                              // | || [B.2] DOC_PTH   ||
    #[must_use]                                                                                                      // | || [B.2] MU_PTH    ||
    pub fn path(&self) -> &Path {                                                                                    // | || [B.2] FN_PTH    ||
        &self.path                                                                                                   // | || [B.2] PTH_RET   ||
    }                                                                                                                // | || [B.2] FN_PTHE   ||
    /**
     * Writes `content` to relative path `rel` inside the scratch directory and returns its path.
     *
     * # Panics
     * Panics with `[E-AUDT-0012]` context if parent creation or file write fails.
     */                                                                                                              // | || [B.2] DOC_WR    ||
    pub fn write(&self, rel: &str, content: &[u8]) -> PathBuf {                                                      // | || [B.2] FN_WR     ||
        let target = self.path.join(rel);                                                                            // | || [B.2] WR_TGT    ||
        if let Some(parent) = target.parent() {                                                                      // | || [B.2] WR_P0     ||
            fs::create_dir_all(parent).unwrap_or_else(|e| {                                                          // | || [B.2] WR_P1     ||
                panic!("[{}] fixture parent dir failed: {e}", DIAG_TEST_WORKSPACE_IO)                                // | || [B.2] WR_P2     ||
            });                                                                                                      // | || [B.2] WR_P3     ||
        }                                                                                                            // | || [B.2] WR_PE     ||
        fs::write(&target, content).unwrap_or_else(|e| {                                                             // | || [B.2] WR_W0     ||
            panic!("[{}] scratch write failed: {e}", DIAG_TEST_WORKSPACE_IO)                                         // | || [B.2] WR_W1     ||
        });                                                                                                          // | || [B.2] WR_W2     ||
        target                                                                                                       // | || [B.2] WR_RET    ||
    }                                                                                                                // | || [B.2] FN_WRE    ||
}                                                                                                                    // | || [B.2] IMPL_TDE  ||
impl Drop for TempDirGuard {                                                                                         // | || [B.2] IMPL_DRP  ||
    /** Removes the temporary scratch directory tree cleanly when the guard drops. */                                // | || [B.2] DOC_DRP   ||
    fn drop(&mut self) {                                                                                             // | || [B.2] FN_DRP    ||
        let _ = fs::remove_dir_all(&self.path);                                                                      // | || [B.2] DRP_RM    ||
    }                                                                                                                // | || [B.2] FN_DRPE   ||
}                                                                                                                    // | || [B.2] IMPL_DE   ||
/**
 * Resolves the compiled debug/release executable path for `omnicheck` or `omnitool`.
 *
 * Checks `CARGO_BIN_EXE_<name>`, `CARGO_TARGET_DIR`, active test-binary sibling target directories,
 * and finally `omnicode_root()/target/{debug,release}` so isolated Mode B runs use Mode B bins.
 */                                                                                                                  // | || [B.2] DOC_RB    ||
#[must_use]                                                                                                          // | || [B.2] MU_RB     ||
pub fn resolve_bin(name: &str) -> PathBuf {                                                                          // | || [B.2] FN_RB     ||
    let env_key = format!("CARGO_BIN_EXE_{name}");                                                                   // | || [B.2] RB_KEY    ||
    if let Ok(val) = std::env::var(&env_key) {                                                                       // | || [B.2] RB_E0     ||
        let p = PathBuf::from(val);                                                                                  // | || [B.2] RB_E1     ||
        if p.is_file() {                                                                                             // | || [B.2] RB_E2     ||
            return p;                                                                                                // | || [B.2] RB_E3     ||
        }                                                                                                            // | || [B.2] RB_E4     ||
    }                                                                                                                // | || [B.2] RB_EE     ||
    if let Ok(tdir) = std::env::var("CARGO_TARGET_DIR") {                                                            // | || [B.2] RB_T0     ||
        let base = PathBuf::from(tdir);                                                                              // | || [B.2] RB_T1     ||
        for sub in ["debug", "release"] {                                                                            // | || [B.2] RB_T2     ||
            let cand = base.join(sub).join(name);                                                                    // | || [B.2] RB_T3     ||
            if cand.is_file() {                                                                                      // | || [B.2] RB_T4     ||
                return cand;                                                                                         // | || [B.2] RB_T5     ||
            }                                                                                                        // | || [B.2] RB_T6     ||
        }                                                                                                            // | || [B.2] RB_T7     ||
    }                                                                                                                // | || [B.2] RB_TE     ||
    if let Ok(exe) = std::env::current_exe() {                                                                       // | || [B.2] RB_X0     ||
        if let Some(dir) = exe.parent() {                                                                            // | || [B.2] RB_X1     ||
            let sib = dir.join(name);                                                                                // | || [B.2] RB_X2     ||
            if sib.is_file() {                                                                                       // | || [B.2] RB_X3     ||
                return sib;                                                                                          // | || [B.2] RB_X4     ||
            }                                                                                                        // | || [B.2] RB_X5     ||
            if let Some(up) = dir.parent() {                                                                         // | || [B.2] RB_X6     ||
                let up_bin = up.join(name);                                                                          // | || [B.2] RB_X7     ||
                if up_bin.is_file() {                                                                                // | || [B.2] RB_X8     ||
                    return up_bin;                                                                                   // | || [B.2] RB_X9     ||
                }                                                                                                    // | || [B.2] RB_XA     ||
            }                                                                                                        // | || [B.2] RB_XB     ||
        }                                                                                                            // | || [B.2] RB_XC     ||
    }                                                                                                                // | || [B.2] RB_XE     ||
    let debug_fallback = omnicode_root().join("target/debug").join(name);                                            // | || [B.2] RB_DBG    ||
    if debug_fallback.is_file() {                                                                                    // | || [B.2] RB_D0     ||
        return debug_fallback;                                                                                       // | || [B.2] RB_D1     ||
    }                                                                                                                // | || [B.2] RB_DE     ||
    omnicode_root().join("target/release").join(name)                                                                // | || [B.2] RB_REL    ||
}                                                                                                                    // | || [B.2] FN_RBE    ||
/**
 * Spawns `bin_name` with `args` from `omnicode/` and returns `(exit_code, stdout, stderr)`.
 *
 * # Panics
 * Panics with `[E-AUDT-0012]` context if spawning the resolved executable fails.
 */                                                                                                                  // | || [B.2] DOC_RUN   ||
#[must_use]                                                                                                          // | || [B.2] MU_RUN    ||
pub fn run_bin(bin_name: &str, args: &[&str]) -> (i32, String, String) {                                             // | || [B.2] FN_RUN    ||
    let bin = resolve_bin(bin_name);                                                                                 // | || [B.2] RUN_BIN   ||
    let out = Command::new(&bin)                                                                                     // | || [B.2] RUN_C0    ||
        .current_dir(omnicode_root())                                                                                // | || [B.2] RUN_C1    ||
        .args(args)                                                                                                  // | || [B.2] RUN_C2    ||
        .output()                                                                                                    // | || [B.2] RUN_C3    ||
        .unwrap_or_else(|e| {                                                                                        // | || [B.2] RUN_C4    ||
            panic!("[{}] failed spawning {}: {e}", DIAG_TEST_WORKSPACE_IO, bin.display())                            // | || [B.2] RUN_C5    ||
        });                                                                                                          // | || [B.2] RUN_CE    ||
    let code = out.status.code().unwrap_or(-1);                                                                      // | || [B.2] RUN_CD    ||
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();                                                  // | || [B.2] RUN_OUT   ||
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();                                                  // | || [B.2] RUN_ERR   ||
    (code, stdout, stderr)                                                                                           // | || [B.2] RUN_RET   ||
}                                                                                                                    // | || [B.2] FN_RUNE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Deterministic Workspace Anchor Evaluator | Z=0 ORACLE ]---------------------------------------+ || [B.3] ORACLE    ||
// || | DOC: WHAT - Evaluates live workspace anchors into `WorkspaceStatus` and maps faults onto `E-AUDT-0011..0013`.   | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps filesystem checks non-panicking inside Block 3 so Block 4/5 can report clean T4 verdicts.     | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - `eval_workspace_status` checks `track.toml` + `validator/rules/`; diag mapper is pure `const fn`.   | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Anchor Status Evaluator & Diagnostic Code Mapper ([MIN/REQ]) ]------------------------------------- | || [B.3.1] ORACLE_F||
// || | - - [ Group B.3.1.a: Quad-State Anchor Check & DAR Code Selector ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Evaluates live Track 7 workspace anchors (`track.toml` & `validator/rules/`) into status.
 *
 * # Diagnostic & DAR Codes
 * - Missing anchor -> `WorkspaceStatus::Rollback` (`[E-AUDT-0011 | Tryte5 248/0xF8 TrapBus]`)
 * - Revision drift -> `WorkspaceStatus::Halt` (`[E-AUDT-0013 | Tryte5 243/0xF3 Halt]`)
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub fn eval_workspace_status() -> WorkspaceStatus {                                                                  // | || [B.3] FN_EV     ||
    if WORKSPACE_REV != 5 || WORKSPACE_BATON_BIT != 0x01 {                                                           // | || [B.3] EV_REV    ||
        return WorkspaceStatus::Halt;                                                                                // | || [B.3] EV_HALT   ||
    }                                                                                                                // | || [B.3] EV_REVE   ||
    if !track7_dir().join("track.toml").is_file() || !rules_dir().is_dir() {                                         // | || [B.3] EV_CHK    ||
        return WorkspaceStatus::Rollback;                                                                            // | || [B.3] EV_RB     ||
    }                                                                                                                // | || [B.3] EV_CHKE   ||
    WorkspaceStatus::Proceed                                                                                       // ==| || [B.3] EV_OK     ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
/**
 * Maps a [`WorkspaceStatus`] onto its canonical [`OmniDiagCode`] (`E-AUDT-0011` or `0013`).
 */                                                                                                                  // | || [B.3] DOC_DG    ||
#[must_use]                                                                                                          // | || [B.3] MU_DG     ||
pub const fn workspace_diag_for_status(status: WorkspaceStatus) -> Option<OmniDiagCode> {                            // | || [B.3] FN_DG     ||
    match status {                                                                                                   // | || [B.3] DG_M      ||
        WorkspaceStatus::Proceed | WorkspaceStatus::Await => None,                                                   // | || [B.3] DG_NONE   ||
        WorkspaceStatus::Rollback => Some(DIAG_TEST_WORKSPACE_MISSING),                                              // | || [B.3] DG_RB     ||
        WorkspaceStatus::Halt => Some(DIAG_TEST_WORKSPACE_SELF_AUDIT),                                               // | || [B.3] DG_H      ||
    }                                                                                                                // | || [B.3] DG_ME     ||
}                                                                                                                    // | || [B.3] FN_DGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Finds repo folders, makes self-cleaning scratch rooms, and runs CLI commands cleanly.  : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Isolates all `PathBuf`, `fs`, and `Command` workspace logic inside `workspace.rs`: || [B.4] INTERMED  ||
// ||   :   so `tests/common/mod.rs` remains a pure zero-heap orchestrator across all 4 Cargo integration test binaries.: || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep, zero-unsafe std-only workbench leaf (`0x01`) tagging every    : || [B.4] ENGINE    ||
// ||   :   OS or anchor fault with `E-AUDT-0011..0013` while preserving strict `no_leak=true` separation from Block 4. : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.unit_test | archetype=verification_probe | subsystems=3 | zero_deps=true       : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri                                                : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTRACT++||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Workspace Leaf QA Bench | [Z:+1] QA      || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Workspace Leaf 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]--------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.unit_test : Shared test workspace bench, Signal Triad & 16B Proof Sheet (`unit_tests=0`).  | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 5 compile-time const assertions pinning Rev 5, baton `0x01`, 12B/16B PODs.   | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `workspace_self_audit` checking repo anchors & `E-AUDT-0011..0013` validity. | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `workspace_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP` pointers.    | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Shared Gate : `workspace_emerge_check` (`#[test]` [OMITTED] to avoid 4-binary duplication).| || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable 1x `workspace_proof_sheet` (16B POD, earned baton `0x01` relay).  | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`archetype=rust_unit_suite`).          | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (standby) | -1:ROLLBACK (E-AUDT-0011) | NULL:HALT (E-AUDT-0013).             | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (5 Compile-Time Workspace Calipers) | Z=0 CALIBERS ]------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 5 compile-time `const _: () = assert!` calipers for Rev 5, baton `0x01`, codes & 12B/16B PODs.| || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents shared workspace ABI drift or broken diagnostic subcodes from compiling silently.          | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluated at zero runtime cost by `rustc` across all 4 Cargo integration test binaries.             | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Revision, Diagnostic & POD Layout Calipers ([MIN/REQ]) ]------------------------------------ | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Five Compile-Time Workspace Invariants ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(WORKSPACE_REV == 5 && WORKSPACE_BATON_BIT == 0x01);                                          // ==| || [A.1] REV_PIN   ||
const _: () = assert!(                                                                                               // | || [A.1] COD_0     ||
    DIAG_TEST_WORKSPACE_MISSING.is_valid()                                                                           // | || [A.1] COD_1     ||
        && DIAG_TEST_WORKSPACE_IO.is_valid()                                                                         // | || [A.1] COD_2     ||
        && DIAG_TEST_WORKSPACE_SELF_AUDIT.is_valid()                                                                 // | || [A.1] COD_3     ||
);                                                                                                                 // ==| || [A.1] COD_PIN   ||
const _: () = assert!(core::mem::size_of::<WorkspaceFlightCard>() == 12);                                          // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<WorkspaceProofSheet>() == 16);                                          // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (WorkspaceStatus::Proceed as i8) == 1 && (WorkspaceStatus::Await as i8) == 0                                     // | || [A.1] T4_POS    ||
        && (WorkspaceStatus::Rollback as i8) == -1 && (WorkspaceStatus::Halt as i8) == -2                            // | || [A.1] T4_NEG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Workspace Self-Audit) | Z=0 RUNTIME PROBE ]---------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Verifies repo anchors (`track.toml`, `validator/rules/`) and diagnostic fault mapping hold true.    | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Stops test suites early with a clear `E-AUDT-0011`/`0013` error if workspace layout ever drifts.    | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive check shared by `workspace_triad_gate` and `workspace_proof_sheet`.                 | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Workspace Anchor & Diagnostic Self-Audit ([MIN/REQ]) ]--------------------------------------------- | || [A.2.1] PROBE   ||
// || | - - [ Group A.2.1.a: Live Anchor & Fault-Mapping Verification ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Executes non-destructive workspace anchor & diagnostic mapping self-audit.
 *
 * # Errors
 * Returns `Err("[E-AUDT-0011] ...")` or `Err("[E-AUDT-0013] ...")` if anchors or mappings drift.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn workspace_self_audit() -> Result<(), &'static str> {                                                          // | || [A.2] SELF      ||
    if !matches!(eval_workspace_status(), WorkspaceStatus::Proceed) {                                                // | || [A.2] SA_ANC    ||
        return Err("[E-AUDT-0011] Track 7 root or validator/rules missing");                                         // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_ANCE   ||
    if workspace_diag_for_status(WorkspaceStatus::Rollback) != Some(DIAG_TEST_WORKSPACE_MISSING)                     // | || [A.2] SA_M1     ||
        || workspace_diag_for_status(WorkspaceStatus::Halt) != Some(DIAG_TEST_WORKSPACE_SELF_AUDIT)                  // | || [A.2] SA_M2     ||
        || workspace_diag_for_status(WorkspaceStatus::Proceed).is_some()                                             // | || [A.2] SA_M3     ||
    {                                                                                                                // | || [A.2] SA_MB     ||
        return Err("[E-AUDT-0013] workspace diagnostic code mapping drifted");                                       // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_ME     ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `workspace_triad_gate` (`Catch`/`Throw`/`Tripwire`) and maps 4-Signal Quad + O(1) `DAR_MAP`.   | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) if workspace self-audit drifts before returning live anchor status.           | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Runs `workspace_self_audit()` first, then returns live `eval_workspace_status()`.                   | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Workspace Signal Triad Gate & DAR Coordinates ([STD]) ]-------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the workspace Signal Triad gate returning [`WorkspaceStatus`].
 *
 * # Diagnostic & DAR Codes
 * - Self-audit failure -> `WorkspaceStatus::Halt` (`[E-AUDT-0013 | Tryte5 243/0xF3 Halt]`)
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] TG_MU     ||
pub fn workspace_triad_gate() -> WorkspaceStatus {                                                                   // | || [A.3] TRIAD_FN  ||
    if workspace_self_audit().is_err() {                                                                             // | || [A.3] GATE_WIRE ||
        return WorkspaceStatus::Halt;                                                                                // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    eval_workspace_status()                                                                                        // ==| || [A.3] EVAL_RET  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Workspace Workbench Signal Semantics                | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_pins@R20 | A.2=repo_anchors@R10 | A.3=workspace_triad_gate@R15 | A.4=emerge_check@R5         | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Shared Helper Emergence Gate (`#[test]` [OMITTED]) | Z=0 SHARED_PROBE ]-----------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Provides non-`#[test]` `workspace_emerge_check()` verifying path anchors and module identity.       | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Placing `#[test]` inside `tests/common/` duplicates runs across all 4 Cargo test binaries.          | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Executed via `workspace_proof_sheet` and Tier-1/Tier-2 suites while keeping `unit_tests=0` clean.   | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Non-Duplicating Shared Workbench Emergence Probe ([STD]) ]----------------------------------------- | || [A.4.1] EMER_FN ||
// || | - - [ Group A.4.1.a: Anchor Path & Identity Sanity Check ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
/**
 * Verifies workspace anchors (`omnicode_root`, `track0_dir`, `rules_dir`) and identity closure.
 */                                                                                                                  // | || [A.4] DOC_EM    ||
#[must_use]                                                                                                          // | || [A.4] MU_EM     ||
pub fn workspace_emerge_check() -> bool {                                                                            // | || [A.4] FN_EM     ||
    WORKSPACE_SEALED == 1                                                                                            // | || [A.4] EM_0      ||
        && !WORKSPACE_MODULE_ID.is_empty()                                                                           // | || [A.4] EM_1      ||
        && omnicode_root().is_dir()                                                                                  // | || [A.4] EM_2      ||
        && track0_dir().is_dir()                                                                                     // | || [A.4] EM_3      ||
        && rules_dir().is_dir()                                                                                    // ==| || [A.4] EM_4      ||
}                                                                                                                    // | || [A.4] FN_EME    ||
// || | NOTE (Shared Workbench): `#[test]` is intentionally [OMITTED] in `tests/common/` (`unit_tests=0`).              | || [A.4] OMIT_NOTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Workspace Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]-----------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `WorkspaceProofSheet` evaluating Sec 1..Sec 4 once (`1x`) and releasing `0x01`.     | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `tests/common/mod.rs` collect child workbench readiness in O(1) without duplicate FS probes.   | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `workspace_flight_card`, `is_workspace_ready` & `tests/common/mod.rs`.       | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Workspace Proof Sheet Synthesizer ([STD]) ]------------------------------------------ | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `workspace_proof_sheet` & Baton Interlock ] - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates workspace criteria once (`1x`) and synthesizes a 16-byte [`WorkspaceProofSheet`].
 *
 * Releases `earned_baton != 0` carrying `WORKSPACE_BATON_BIT` (`0x01`) strictly when `validity > 0`
 * and `t4_verdict >= 0`. Withholds `0` and stamps `escalation_code` (`11` or `13`) on any fault.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn workspace_proof_sheet(live_probe: bool) -> WorkspaceProofSheet {                                              // | || [A.5] FN_PS     ||
    let sec1: i8 = if WORKSPACE_REV == 5 && core::mem::size_of::<WorkspaceProofSheet>() == 16 {                      // | || [A.5] PS_S1A    ||
        1                                                                                                            // | || [A.5] PS_S1B    ||
    } else {                                                                                                         // | || [A.5] PS_S1C    ||
        -2                                                                                                           // | || [A.5] PS_S1D    ||
    };                                                                                                               // | || [A.5] PS_S1E    ||
    let sec2: i8 = if workspace_self_audit().is_ok() { 1 } else { -2 };                                              // | || [A.5] PS_S2     ||
    let sec3: i8 = if !live_probe {                                                                                  // | || [A.5] PS_S3A    ||
        WorkspaceStatus::Rollback as i8                                                                              // | || [A.5] PS_S3B    ||
    } else if sec1 > 0 && sec2 > 0 {                                                                                 // | || [A.5] PS_S3C    ||
        eval_workspace_status() as i8                                                                                // | || [A.5] PS_S3D    ||
    } else {                                                                                                         // | || [A.5] PS_S3E    ||
        WorkspaceStatus::Halt as i8                                                                                  // | || [A.5] PS_S3F    ||
    };                                                                                                               // | || [A.5] PS_S3G    ||
    let sec4: i8 = if sec1 > 0 && sec2 > 0 && sec3 >= 0 && workspace_emerge_check() {                                // | || [A.5] PS_S4A    ||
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
        DIAG_TEST_WORKSPACE_SELF_AUDIT.subcode                                                                       // | || [A.5] PS_E3     ||
    } else {                                                                                                         // | || [A.5] PS_E4     ||
        DIAG_TEST_WORKSPACE_MISSING.subcode                                                                          // | || [A.5] PS_E5     ||
    };                                                                                                               // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (WORKSPACE_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                  // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    WorkspaceProofSheet {                                                                                            // | || [A.5] PS_LIT    ||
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
// ||   : For Everyday Builders: Confirms repo folders exist and error tags work before any test tier starts running.   : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Houses 5 static calipers, `workspace_self_audit`, Signal Triad, non-duplicating  : || [A.6] INTERMED  ||
// ||   :   emergence check (`unit_tests=0`) & 16B `workspace_proof_sheet` cleanly inside Block 4.                      : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep shared workbench audit bench (`0x01`) releasing `0x01` baton   : || [A.6] ENGINE    ||
// ||   :   strictly on live anchor parity without duplicating `#[test]` cases across 4 Cargo integration binaries.     : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.unit_test | archetype=rust_unit_suite | domain=tests | subsystems=3          : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=5 | self_audit=true             : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ unit_tests=0 | live_assertions=true | proof_sheet=true | dar_table=true | dar_cell=true      : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ signal_triad=true | t4_tripwires=true | bounds_checked=true | non_destructive=true           : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=5 | groups=5                : || [A.6] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.unit_test | role=unit_test_suite | AUDIT --> CLOSING) | Z=0 PORT ]---+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Readiness Port  : `workspace_flight_card`, `is_workspace_ready`, `workspace_status`.| || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors  : Live Double-Rail / Tryte5 projectors + 4 safe-stop positions.     | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Leaf Seal       : `WORKSPACE_MODULE_ID`, `WORKSPACE_SEALED` & Block 4 Proof ref.    | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate     : `can_commit_workspace`, `commit_workspace_baton` & contract.      | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd  : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Workspace Flight Card & Readiness Port (`main()` [OMITTED]) | Z=0 EXEC ]-----------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Publishes `workspace_flight_card()`, `is_workspace_ready()` & `workspace_status()`.                 | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Shared test helpers delegate execution to Cargo test binaries (`main()` [OMITTED]).                 | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Block 4 `workspace_proof_sheet(true)` once (`1x`) to build a 12B stack Flight Card.       | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Workspace Flight Card & Readiness Handshake ([MIN/REQ]) ]------------------------------------------ | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Workspace Rollup & Status Port ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * Populates a 12-byte stack [`WorkspaceFlightCard`] from Block 4 [`workspace_proof_sheet`] (`1x`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn workspace_flight_card() -> WorkspaceFlightCard {                                                              // | || [C.1] FN_FC     ||
    let ps = workspace_proof_sheet(true);                                                                            // | || [C.1] FC_PS     ||
    let baton_bit = if ps.earned_baton != 0 { WORKSPACE_BATON_BIT } else { 0 };                                      // | || [C.1] FC_BTN    ||
    let trunk: u8 = if ps.sec2_validate <= 0 || ps.t4_verdict <= -2 {                                                // | || [C.1] FC_T0     ||
        243                                                                                                          // | || [C.1] FC_T1     ||
    } else if ps.t4_verdict == -1 {                                                                                  // | || [C.1] FC_T2     ||
        248                                                                                                          // | || [C.1] FC_T3     ||
    } else if ps.t4_verdict == 0 {                                                                                   // | || [C.1] FC_T4     ||
        245                                                                                                          // | || [C.1] FC_T5     ||
    } else {                                                                                                         // | || [C.1] FC_T6     ||
        246                                                                                                          // | || [C.1] FC_T7     ||
    };                                                                                                               // | || [C.1] FC_TE     ||
    WorkspaceFlightCard {                                                                                            // | || [C.1] FC_LIT    ||
        static_asserts: 5,                                                                                           // | || [C.1] FC_SA     ||
        baton_bit,                                                                                                   // | || [C.1] FC_BT     ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        tryte5_trunk: trunk,                                                                                         // | || [C.1] FC_TR     ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `workspace` earns its `0x01` baton via [`workspace_proof_sheet`] (`1x`).
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_workspace_ready() -> bool {                                                                                // | || [C.1] FN_RDY    ||
    workspace_proof_sheet(true).earned_baton != 0                                                                    // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for lightweight shared-workspace diagnostics.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn workspace_status() -> &'static str {                                                                          // | || [C.1] FN_STS    ||
    if is_workspace_ready() { "READY" } else { "UNAVAILABLE" }                                                       // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || | NOTE (Test Workbench): Custom `fn main()` is intentionally [OMITTED]; Cargo test binaries mount `tests/common`. | || [C.1] OMIT_NOTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects Block 4 workspace verdicts onto 4 safe-stop T4 positions and Double/Triple-Rail traces.    | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Any missing repo anchor or subprocess fault localizes cleanly without polluting temp directories.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Non-`+1:PROCEED` exits reverse-walk `Closing <-- Audit <-- Workspace` to the exact `E-AUDT-0011..3`.| || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Repo anchors verified; 12B WorkspaceFlightCard & 0x01 baton commit cleanly )        | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Partial workspace probe resting calmly pending external binary build )              | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Missing anchor E-AUDT-0011 -> Closing <-- Audit reverse walk without erosion )      | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken caliper or self-audit E-AUDT-0013 locks workspace workbench closed )         | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`WorkspaceFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` posture label.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_workspace_rail_label(card: &WorkspaceFlightCard) -> &'static str {                              // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (WorkspaceStatus::Halt as i8) {                                       // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (WorkspaceStatus::Rollback as i8) {                                                   // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (WorkspaceStatus::Await as i8) {                                                      // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`WorkspaceFlightCard`] onto its Track 0 aligned Tryte5 sentinel octet (`243..=255`).
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_workspace_tryte5(card: &WorkspaceFlightCard) -> u8 {                                            // | || [C.2] FN_PT5    ||
    card.tryte5_trunk                                                                                              // ==| || [C.2] PT5_RET   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Workspace Leaf Seal & Earned Baton | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `WORKSPACE_MODULE_ID` matching Block 1 `@id` and `WORKSPACE_SEALED` earned baton (`1`).   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Allows `tests/common/mod.rs` to verify child seal closure in O(1) at compile time.                  | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Workspace Identity Constant & Earned Seal ([MIN/REQ]) ]-------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Leaf ID & Seal Constant ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/** Canonical dot-separated leaf identity constant matching Block 1 `@id`. */                                        // | || [C.3] DOC_ID    ||
pub const WORKSPACE_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.tests.common.workspace";                  // | || [C.3] SEAL_ID   ||
/** Earned compile-time seal certifying Block 1..5 closure cleanly (`1`). */                                         // | || [C.3] DOC_SLD   ||
pub const WORKSPACE_SEALED: u32 = 1;                                                                               // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Workspace Commit Gate & @closing_contract | Z=0 COMMIT ]-------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in live `const fn` (`can_commit_workspace` & `commit_workspace_baton`).         | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases child baton `0x01` strictly when static calipers, self-audit, and live anchors pass.       | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_workspace` checks 12B POD pins; `commit_workspace_baton` emits `Ok(0x01)`.              | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Baton Emitter ([STD]) ]---------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate & Child Baton Gate ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release `WORKSPACE_BATON_BIT`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_workspace(card: &WorkspaceFlightCard) -> bool {                                              // | || [C.4] FN_CAN    ||
    WORKSPACE_SEALED == 1                                                                                            // | || [C.4] CAN_SLD   ||
        && !WORKSPACE_MODULE_ID.is_empty()                                                                           // | || [C.4] CAN_ID    ||
        && card.static_asserts >= 5                                                                                  // | || [C.4] CAN_SA    ||
        && card.baton_bit == WORKSPACE_BATON_BIT                                                                     // | || [C.4] CAN_BT    ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (WorkspaceStatus::Await as i8)                                                           // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_workspace`] before releasing `WORKSPACE_BATON_BIT` (`0x01`).
 *
 * # Errors
 * Returns `Err(WorkspaceStatus::Halt)` (`0013`) or `Err(WorkspaceStatus::Rollback)` (`0011`).
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_workspace_baton(card: &WorkspaceFlightCard) -> Result<u32, WorkspaceStatus> {                    // | || [C.4] FN_CMT    ||
    if !can_commit_workspace(card) {                                                                                 // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (WorkspaceStatus::Halt as i8) {                                   // | || [C.4] CMT_H     ||
            return Err(WorkspaceStatus::Halt);                                                                       // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        return Err(WorkspaceStatus::Rollback);                                                                       // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(WORKSPACE_BATON_BIT)                                                                                        // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to DAR triage.         | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.unit_test | archetype=rust_test_suite | role=unit_test_suite               | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=test_harness | flight_card=true | readiness_probe=true | module_id=true            | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms repo folders and clean scratch helpers are ready before any suite runs.       : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `workspace_flight_card()`, `is_workspace_ready()`, `WORKSPACE_SEALED`, : || [C.5] INTERMED  ||
// ||   :   and `commit_workspace_baton()` cleanly for `tests/common/mod.rs` without leaking `#[test]` attributes.      : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Option A test-workspace leaf (`0x01`, `E-AUDT-0011..0013`)     : || [C.5] ENGINE    ||
// ||   :   anchoring all 4 Cargo test binaries cleanly beneath zero-heap `tests/common/mod.rs`.                        : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Anchors verified; 12B WorkspaceFlightCard & 0x01 baton commit cleanly.     : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Workspace workbench stands calmly at rest pending external binary build.   : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Missing anchor isolates E-AUDT-0011 via DAR without eroding test checks.   : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken caliper or self-audit E-AUDT-0013 locks workspace helper closed.    : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Matthew 23:10 (open:WEB) [C98.122[0000+]]                                                : || [C.5] 3RD_KEY   ||
// ||   :   "Neither be called masters, for one is your master, the Christ."                                            : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+