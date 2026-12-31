// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Shared 4-Tier Scaffold Test Workbench   | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, 4-tier test workbench chassis & laws.     | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Identity Ontology ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omniscaffold/tests/common/mod.rs                                                       | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omniscaffold.tests.common                                              | || [M.2] ID        ||
// || | @group         track7.validator.omniscaffold                                                                    | || [M.2] GROUP     ||
// || | @layer         Track 7 Verification Floor - Shared 4-Tier Scaffold Test Workbench                               | || [M.2] LAYER     ||
// || | @archetype     rust_lib | operational | std_only | zero_deps | zero_unsafe | tier_1_working                     | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_module ] | Option A 143+1 LF = 144 B | Rust 2024                           | || [M.2] ONTOLOGY  ||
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
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Rust Seams ([MIN/REQ]) ]------------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Track 7 Verification Floor (`omniscaffold` 4-Tier Clean Water Filter)                   | || [M.4] SYSTEM    ||
// || | @role          Supply RAII Temp Workdirs, Live Templates Path & 16B CleanWaterFilterReceipt Across 4 Tiers      | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Shared Test Workbench)                            | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(1) RAII temp-dir guard & 16B CleanWaterFilterReceipt shared across 4 Cargo test binaries       | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 (tier) | IDEAL=4 (Clean Water Tiers) | MAX=4 Test Binaries                | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests class:rust_metadata.lib schema_tier:standard                                        | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         used_by: functional, unit, integrated, system | calls: omniscaffold::common::paths               | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Zero `#[test]` items inside `tests/common/mod.rs` so Cargo never duplicates across 4 bins.    | || [M.6] INVAR 2   ||
// || |                3. Every `TempWorkdir` auto-cleans on `Drop` so test runs leave zero workspace debris.           | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Daniel 1:12                                                                                    : || [Z:-1] KJV (0)  ||
// ||   :   "Prove thy servants, I beseech thee, ten days; and let them give us pulse to eat, and water to drink."      : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web 1 Kings 10:1                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "When the queen of Sheba heard of the fame of Solomon concerning the name of Yahweh, she came to prove him  : || [Z:-1] WEB_TXT  ||
// ||   :    with hard questions."                                                                                      : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C89.122[0000+]] (Daniel 1:12) | [C37.89[0--++]] (1 Kings 10:1) dual-witness coordinates       : || [Z:-1] ANCHOR   ||
// ||   : @principle     Clean shared fixtures and honest receipts prove every stamper rung under real hard questions   : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:4d781e37da85a60d9b973ddb:307a72d9aa0d04e90298bd3f8533de67bd5addb2890fdcaf      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Supplies self-cleaning temp folders and live template paths so tests stay tidy.      : || [M.8] HUMAN     ||
// ||   :   For Intermediate Developers: Shares `TempWorkdir`, `live_templates_dir`, `ScaffoldFilterReceipt` & CLI      : || [M.8] INTERMED  ||
// ||   :     capture helpers across `functional`, `unit`, `integrated`, and `system` test binaries.                    : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep 16B `ScaffoldFilterReceipt` workbench locking Clean Water    : || [M.8] ENGINE    ||
// ||   :     Filter progression (`functional -> unit -> integrated -> system`) with zero workspace side effects.       : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Rust ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | 4-Tier Test Workbench Types       | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Doc | O.2 Imports | O.3 Pins | O.4 Receipt & Temp POD | O.5 Model | O.6 Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Test Workbench Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Shared 4-Tier test workbench providing RAII temp dirs & 16B filter receipts.      | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc       : Closed `/*! ... */` docs + `#![allow(dead_code)]` for 4 binaries.   | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Std & Crate Imports  : `std::{env, fs, path, sync::atomic}` + `omniscaffold` library APIs. | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Workbench Pins       : Rev 5, tier ranks `1..=4`, baton `0x01`, `TEST_COMMON_SEALED`.      | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Receipt & Workdir    : 16B `ScaffoldFilterReceipt`, `TempWorkdir`, 16B ProofSheet POD.     | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Workbench Documentation & Dead-Code Latch | Z=0 THRESHOLD ]--------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Documents the shared 4-tier test workbench compiled into `functional`, `unit`, `integrated`, `sys`. | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Allows each Cargo test binary to call its own helper subset cleanly without dead-code warnings.     | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A `/*! ... */` block + `#![allow(dead_code)]` inside O.1.1.                           | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Workbench Documentation & Allow Latch ([MIN/REQ]) ]----------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Workbench Docs ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Shared 4-Tier Clean Water Filter workbench for `omniscaffold` integration tests.
 *
 * Supplies self-cleaning RAII [`TempWorkdir`] directories, live `validator/templates/` discovery,
 * 16-byte [`ScaffoldFilterReceipt`] PODs, and in-memory CLI capture helpers with zero `#[test]`
 * items so multi-binary Cargo execution never duplicates tests.
 */                                                                                                                  // | || [O.1] MOD_DOC7  ||
#![allow(dead_code)]                                                                                               // ==| || [PIN] ALLOW_DC  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Std & `omniscaffold` Library Import Firewall | Z=0 FIREWALL ]------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Imports std filesystem/atomic helpers and `omniscaffold` CLI/path APIs only.                        | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps the test workbench zero-external-dep and 100% isolated from workspace mutation.               | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports inside O.2.1.                                                                | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard & `omniscaffold` Imports ([MIN/REQ]) ]---------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Workbench Bindings ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::env;                                                                                                        // | || [O.2] USE_ENV   ||
use std::fs;                                                                                                         // | || [O.2] USE_FS    ||
use std::path::{Path, PathBuf};                                                                                      // | || [O.2] USE_PTH   ||
use std::sync::atomic::{AtomicUsize, Ordering};                                                                      // | || [O.2] USE_ATM   ||
use omniscaffold::cli::run_cli_args;                                                                                 // | || [O.2] USE_CLI   ||
use omniscaffold::common::paths::discover_templates_root;                                                            // | || [O.2] USE_TPL   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Workbench Revision, Tier Ranks & Counter Pins | Z=0 PINS ]-----------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, tier ranks `1..=4`, baton `0x01`, O(1) seal & atomic temp-dir sequence counter.        | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Prevents temp-dir collisions across parallel Cargo test threads and pins 4 Clean Water stages.      | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Static constants + `AtomicUsize` sequence counter checked in Block 4 `A.1`.                         | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Filter Tier Ranks & Atomic Counter ([MIN/REQ]) ]----------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Immutable Workbench Constants ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/** Test workbench interface ABI revision pin (`Rev 5`). */                                                          // | || [O.3] DOC_REV   ||
pub const TEST_COMMON_REV: u32 = 5;                                                                                // ==| || [PIN] REV=5     ||
/** Workbench earned baton bit (`0x01`). */                                                                          // | || [O.3] DOC_BTN   ||
pub const TEST_COMMON_BATON: u32 = 0x01;                                                                             // | || [PIN] BTN=01    ||
/** Compile-time O(1) sealed flag for `tests/common` (`1`). */                                                       // | || [O.3] DOC_SL    ||
pub const TEST_COMMON_SEALED: u32 = 1;                                                                               // | || [PIN] SEALED    ||
/** Clean Water Filter Stage-1 rank (`functional`). */                                                               // | || [O.3] DOC_T1    ||
pub const FILTER_TIER_FUNCTIONAL: u8 = 1;                                                                            // | || [PIN] TIER_1    ||
/** Clean Water Filter Stage-2 rank (`unit`). */                                                                     // | || [O.3] DOC_T2    ||
pub const FILTER_TIER_UNIT: u8 = 2;                                                                                  // | || [PIN] TIER_2    ||
/** Clean Water Filter Stage-3 rank (`integrated`). */                                                               // | || [O.3] DOC_T3    ||
pub const FILTER_TIER_INTEGRATED: u8 = 3;                                                                            // | || [O.3] TIER_3    ||
/** Clean Water Filter Stage-4 rank (`system`). */                                                                   // | || [O.3] DOC_T4    ||
pub const FILTER_TIER_SYSTEM: u8 = 4;                                                                                // | || [PIN] TIER_4    ||
static TEMP_SEQ: AtomicUsize = AtomicUsize::new(1);                                                                  // | || [O.3] SEQ_ATM   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: 16B ScaffoldFilterReceipt, RAII TempWorkdir & 16B ProofSheet | Z=0 ONTOLOGY ]--------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `ScaffoldFilterReceipt` (16B), RAII `TempWorkdir` & `TestCommonProofSheet` (16B).           | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Standardizes Clean Water Filter convergence and leak-free temporary files across all 4 tiers.       | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Exact `#[repr(C)]` 16B PODs pinned statically in Block 4 `A.1` + `Drop`-cleaned `TempWorkdir`.      | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Filter Receipt, RAII TempWorkdir & ProofSheet ([STD]) ]-------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: `ScaffoldFilterReceipt`, `TempWorkdir` & `TestCommonProofSheet` ] - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/** Fixed 16-byte `#[repr(C)]` Clean Water Filter receipt emitted by every test module. */                           // | || [O.4] DOC_FR    ||
#[repr(C)]                                                                                                           // | || [O.4] FR_REPR   ||
#[derive(Copy, Clone, Debug, Eq, PartialEq)]                                                                         // | || [O.4] FR_DRV    ||
pub struct ScaffoldFilterReceipt {                                                                                   // | || [O.4] FR_DEF    ||
    /** Earned tier or domain baton bitmask (`0` on fault). */                                                       // | || [O.4] FR_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] FR_BTN    ||
    /** Active stage mask (`u16`). */                                                                                // | || [O.4] FR_F2     ||
    pub stage_mask: u16,                                                                                             // | || [POD] FR_MSK    ||
    /** Count of verified diagnostic links. */                                                                       // | || [O.4] FR_F3     ||
    pub diag_links: u16,                                                                                             // | || [POD] FR_LNK    ||
    /** Filter tier rank (`1..=4`). */                                                                               // | || [O.4] FR_F4     ||
    pub tier_rank: u8,                                                                                               // | || [POD] FR_TR     ||
    /** Section 1 Always-Pass verdict. */                                                                            // | || [O.4] FR_F5     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] FR_S1     ||
    /** Section 2 Never-Fail guard verdict. */                                                                       // | || [O.4] FR_F6     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] FR_S2     ||
    /** Section 3 Limits/Invariants verdict. */                                                                      // | || [O.4] FR_F7     ||
    pub sec3_limits: i8,                                                                                             // | || [POD] FR_S3     ||
    /** Section 4 Emergence verdict. */                                                                              // | || [O.4] FR_F8     ||
    pub sec4_emerge: i8,                                                                                             // | || [POD] FR_S4     ||
    /** Monotone meet quad-state T4 verdict. */                                                                      // | || [O.4] FR_F9     ||
    pub t4_verdict: i8,                                                                                              // | || [POD] FR_T4     ||
    /** Explicit zero alignment tail locking exact 16-byte C-ABI size (`[0, 0]`). */                                 // | || [O.4] FR_F10    ||
    pub reserved: [u8; 2],                                                                                           // | || [POD] FR_PAD    ||
}                                                                                                                    // | || [O.4] FR_END    ||
/** Self-cleaning RAII temporary directory isolated under `std::env::temp_dir()`. */                                 // | || [O.4] DOC_TW    ||
#[derive(Debug)]                                                                                                     // | || [O.4] TW_DRV    ||
pub struct TempWorkdir {                                                                                             // | || [O.4] TW_DEF    ||
    /** Absolute path to the isolated temp directory removed automatically on `Drop`. */                             // | || [O.4] TW_F1     ||
    pub path: PathBuf,                                                                                               // | || [O.4] TW_PTH    ||
}                                                                                                                    // | || [O.4] TW_END    ||
/** Fixed 16-byte `#[repr(C)]` Proof Sheet certifying `tests/common` Block 4 checks. */                              // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Copy, Clone, Debug, Eq, PartialEq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct TestCommonProofSheet {                                                                                    // | || [O.4] PS_DEF    ||
    /** Earned workbench baton (`0x0001` or `0`). */                                                                 // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit criteria mask (`0x000F`). */                                                                        // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Escalation code (`0` clean). */                                                                              // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 verdict. */                                                                                        // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 verdict. */                                                                                        // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 verdict. */                                                                                        // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /** Section 4 verdict. */                                                                                        // | || [O.4] PS_F7     ||
    pub sec4_emerge: i8,                                                                                             // | || [POD] PS_S4     ||
    /** Structural validity. */                                                                                      // | || [O.4] PS_F8     ||
    pub validity: i8,                                                                                                // | || [POD] PS_VAL    ||
    /** Live soundness. */                                                                                           // | || [O.4] PS_F9     ||
    pub soundness: i8,                                                                                               // | || [POD] PS_SND    ||
    /** Monotone meet T4 verdict. */                                                                                 // | || [O.4] PS_F10    ||
    pub t4_verdict: i8,                                                                                              // | || [POD] PS_T4     ||
    /** Explicit zero alignment tail (`0`). */                                                                       // | || [O.4] PS_F11    ||
    pub reserved: u8,                                                                                                // | || [POD] PS_PAD    ||
}                                                                                                                    // | || [O.4] PS_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Keeps every test tidy with auto-cleaning temp folders and live template paths.         : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Supplies 16B `ScaffoldFilterReceipt`, `TempWorkdir` & `run_cli_capture`.         : || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-test-attr workbench linking Clean Water Filter stages `1..=4`.     : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | TempWorkdir, Filter Receipt & CLI Capture | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] TempWorkdir | [B.2] Filter Receipts | [B.3] CLI Capture | [B.4] Contract      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]-----+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] RAII TempWorkdir : `TempWorkdir::new`, `child`, `Drop` & `live_templates_dir`.     | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Filter Receipts  : `make_filter_receipt` & `can_advance_filter_stage` gate.        | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     CLI Capture      : `run_cli_capture` running `run_cli_args` cleanly in memory.     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate : Zero-test shared workbench + `@body_contract`.                  | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] RAII TempWorkdir & Live Templates Root Discovery | Z=0 TEMP_FS ]------------------------------+ || [B.1] TEMP_FS   ||
// || | DOC: WHAT - Creates unique temp folders cleaned automatically on `Drop` and locates `validator/templates/`.     | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps every 4-tier test isolated from the real workspace with zero stray files left behind.         | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Atomic sequence + PID naming under `env::temp_dir()`; `Drop` removes the tree best-effort.          | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `TempWorkdir` & `live_templates_dir` ([MIN/REQ]) ]------------------------------------------------- | || [B.1.1] WORKDIR ||
// || | - - [ Group B.1.1.a: `impl TempWorkdir`, `Drop` & `live_templates_dir` ] - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
impl TempWorkdir {                                                                                                   // | || [B.1] IMPL_0    ||
    /**
     * Creates a unique temporary working directory isolated under `std::env::temp_dir()`.
     *
     * # Arguments
     * - `tag`: Short ASCII label identifying the calling test module.
     *
     * # Returns
     * A [`TempWorkdir`] guard whose directory is removed automatically on `Drop`.
     *
     * # Panics & Invariants
     * Panics only if the OS temp directory cannot be created; thread-safe via `TEMP_SEQ`.
     *
     * # Diagnostic & DAR Codes
     * Isolates every file-write test from live repository paths and quarantine triggers.
     */                                                                                                              // | || [B.1] DOC_NEW   ||
    #[must_use]                                                                                                      // | || [B.1] MU_NEW    ||
    pub fn new(tag: &str) -> Self {                                                                                  // | || [B.1] FN_NEW    ||
        let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);                                                          // | || [B.1] NEW_SQ    ||
        let pid = std::process::id();                                                                                // | || [B.1] NEW_PD    ||
        let dir = env::temp_dir().join(format!("omniscaffold_test_{tag}_{pid}_{seq}"));                              // | || [B.1] NEW_DR    ||
        let _ = fs::remove_dir_all(&dir);                                                                            // | || [B.1] NEW_RM    ||
        fs::create_dir_all(&dir).expect("create isolated TempWorkdir");                                              // | || [B.1] NEW_MK    ||
        Self { path: dir }                                                                                         // ==| || [B.1] NEW_RET   ||
    }                                                                                                                // | || [B.1] FN_NEWE   ||
    /**
     * Resolves a relative child path inside this temporary working directory.
     *
     * # Arguments
     * - `rel`: Relative subpath to join onto `self.path`.
     *
     * # Returns
     * Joined [`PathBuf`] guaranteed to live beneath `self.path`.
     *
     * # Panics & Invariants
     * Never panics; does not create the child file on disk.
     *
     * # Diagnostic & DAR Codes
     * Keeps every test output cleanly inside the RAII sandbox.
     */                                                                                                              // | || [B.1] DOC_CHD   ||
    #[must_use]                                                                                                      // | || [B.1] MU_CHD    ||
    pub fn child(&self, rel: &str) -> PathBuf { self.path.join(rel) }                                              // ==| || [B.1] FN_CHD    ||
}                                                                                                                    // | || [B.1] IMPL_E    ||
impl Drop for TempWorkdir {                                                                                          // | || [B.1] DRP_0     ||
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.path); }                                                   // | || [B.1] DRP_1     ||
}                                                                                                                    // | || [B.1] DRP_E     ||
/**
 * Locates the live Track 7 `validator/templates/` directory for real-disk template tests.
 *
 * # Returns
 * Canonical [`PathBuf`] pointing to `validator/templates/`.
 *
 * # Panics & Invariants
 * Panics if the live templates directory is missing from the workspace.
 *
 * # Diagnostic & DAR Codes
 * Calls `omniscaffold::common::paths::discover_templates_root(None)` (`[E-SCAF-0205]` on fault).
 */                                                                                                                  // | || [B.1] DOC_LTD   ||
#[must_use]                                                                                                          // | || [B.1] MU_LTD    ||
pub fn live_templates_dir() -> PathBuf {                                                                             // | || [B.1] FN_LTD    ||
    let manifest_tpl = Path::new(env!("CARGO_MANIFEST_DIR")).join("../templates");                                   // | || [B.1] LTD_0     ||
    discover_templates_root(Some(&manifest_tpl)).expect("live validator/templates/ root must exist")               // ==| || [B.1] LTD_RET   ||
}                                                                                                                    // | || [B.1] FN_LTDE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> 16B Clean Water Filter Receipt Builder & Stage Gate | Z=0 FILTER ]--------------------------+ || [B.2] FILTER    ||
// || | DOC: WHAT - Synthesizes 16B `ScaffoldFilterReceipt` PODs and checks stage advancement cleanly.                  | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces monotone meet (`min`) across Sec 1..4 so any failing cell blocks stage advancement.        | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - `const fn make_filter_receipt` + `const fn can_advance_filter_stage` inside B.2.1.                  | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `make_filter_receipt` & `can_advance_filter_stage` ([MIN/REQ]) ]----------------------------------- | || [B.2.1] RECEIPT ||
// || | - - [ Group B.2.1.a: 16B Clean Water Filter Receipt Primitives ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Builds a fixed 16-byte [`ScaffoldFilterReceipt`] computing monotone meet (`min`) over Sec 1..4.
 *
 * # Arguments
 * - `tier_rank`: Filter stage rank (`1..=4`).
 * - `baton`: Domain or tier baton granted when all 4 sections pass (`> 0`).
 * - `stage_mask`: Active stage bitmask (`u16`).
 * - `diag_links`: Count of verified diagnostic links in this module.
 * - `s1`, `s2`, `s3`, `s4`: Quad-state T4 verdicts for Sec 1..Sec 4 (`+1/0/-1/-2`).
 *
 * # Returns
 * Packed 16-byte [`ScaffoldFilterReceipt`] with `earned_baton = 0` whenever `t4_verdict <= 0`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics; sets `reserved = [0, 0]`.
 *
 * # Diagnostic & DAR Codes
 * Zeroes `earned_baton` deterministically whenever any section drops below `+1`.
 */                                                                                                                  // | || [B.2] DOC_MFR   ||
#[must_use]                                                                                                          // | || [B.2] MU_MFR    ||
#[allow(clippy::too_many_arguments)]                                                                                 // | || [B.2] AL_MFR    ||
pub const fn make_filter_receipt(                                                                                    // | || [B.2] FN_MFR0   ||
    tier_rank: u8, baton: u32, stage_mask: u16, diag_links: u16, s1: i8, s2: i8, s3: i8, s4: i8,                     // | || [B.2] FN_MFR1   ||
) -> ScaffoldFilterReceipt {                                                                                         // | || [B.2] FN_MFR2   ||
    let m12 = if s1 < s2 { s1 } else { s2 };                                                                         // | || [B.2] MFR_M1    ||
    let m34 = if s3 < s4 { s3 } else { s4 };                                                                         // | || [B.2] MFR_M2    ||
    let t4 = if m12 < m34 { m12 } else { m34 };                                                                      // | || [B.2] MFR_T4    ||
    ScaffoldFilterReceipt {                                                                                          // | || [B.2] MFR_R0    ||
        earned_baton: if t4 > 0 { baton } else { 0 },                                                                // | || [B.2] MFR_BTN   ||
        stage_mask, diag_links, tier_rank,                                                                           // | || [B.2] MFR_HDR   ||
        sec1_verify: s1, sec2_validate: s2, sec3_limits: s3, sec4_emerge: s4,                                        // | || [B.2] MFR_SCS   ||
        t4_verdict: t4, reserved: [0, 0],                                                                            // | || [B.2] MFR_END   ||
    }                                                                                                              // ==| || [B.2] MFR_RET   ||
}                                                                                                                    // | || [B.2] FN_MFRE   ||
/**
 * Returns `true` strictly when `receipt` satisfies `expected_baton` and holds `t4_verdict > 0`.
 *
 * # Arguments
 * - `receipt`: Emitted [`ScaffoldFilterReceipt`] from a lower filter stage.
 * - `expected_baton`: Required full stage baton mask.
 *
 * # Returns
 * `true` when Clean Water Filter may advance to the next altitude tier, else `false`.
 *
 * # Panics & Invariants
 * Pure `const fn`; rejects `expected_baton == 0`.
 *
 * # Diagnostic & DAR Codes
 * Enforces `functional -> unit -> integrated -> system` Clean Water Filter gating.
 */                                                                                                                  // | || [B.2] DOC_CAF   ||
#[must_use]                                                                                                          // | || [B.2] MU_CAF    ||
pub const fn can_advance_filter_stage(                                                                               // | || [B.2] FN_CAF0   ||
    receipt: &ScaffoldFilterReceipt, expected_baton: u32,                                                            // | || [B.2] FN_CAF    ||
) -> bool {                                                                                                          // | || [B.2] FN_CAF1   ||
    expected_baton != 0 && receipt.t4_verdict > 0                                                                    // | || [B.2] CAF_RET0  ||
        && (receipt.earned_baton & expected_baton) == expected_baton                                               // ==| || [B.2] CAF_RET   ||
}                                                                                                                    // | || [B.2] FN_CAFE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Injectable In-Memory CLI Capture Helper | Z=0 CLI_CAPTURE ]-----------------------------------+ || [B.3] CAPTURE   ||
// || | DOC: WHAT - Runs `omniscaffold::cli::run_cli_args` against in-memory `Vec<u8>` buffers cleanly.                 | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Lets functional, unit, and integrated suites verify CLI verbs without subprocess overhead.          | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Converts `&[&str]` to `Vec<String>`, invokes `run_cli_args`, and decodes UTF-8 stdout/stderr.       | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `run_cli_capture` ([STD]) ]------------------------------------------------------------------------ | || [B.3.1] CAP     ||
// || | - - [ Group B.3.1.a: `run_cli_capture` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Executes `omniscaffold::cli::run_cli_args` in memory and returns `(ExitCode, stdout, stderr)`.
 *
 * # Arguments
 * - `args`: Argument slice excluding program name (`argv[1..]`).
 *
 * # Returns
 * Tuple `(std::process::ExitCode, stdout_string, stderr_string)`.
 *
 * # Panics & Invariants
 * Never panics; converts invalid UTF-8 lossily if encountered.
 *
 * # Diagnostic & DAR Codes
 * Preserves exact POSIX exit codes (`0` proceed, `1` rollback, `2` security/internal halt).
 */                                                                                                                  // | || [B.3] DOC_RCC   ||
pub fn run_cli_capture(args: &[&str]) -> (std::process::ExitCode, String, String) {                                  // | || [B.3] FN_RCC    ||
    let owned: Vec<String> = args.iter().map(|s| (*s).to_string()).collect();                                        // | || [B.3] RCC_ARG   ||
    let mut out = Vec::new();                                                                                        // | || [B.3] RCC_OUT   ||
    let mut err = Vec::new();                                                                                        // | || [B.3] RCC_ERR   ||
    let code = run_cli_args(&owned, &mut out, &mut err);                                                             // | || [B.3] RCC_RUN   ||
    (code, String::from_utf8_lossy(&out).into_owned(), String::from_utf8_lossy(&err).into_owned())                 // ==| || [B.3] RCC_RET   ||
}                                                                                                                    // | || [B.3] FN_RCCE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] CONTRACT  ||
// ||   : For Everyday Builders: Gives every test clean temp dirs and instant in-memory CLI capture without clutter.    : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Centralizes `TempWorkdir`, `live_templates_dir` & 16B `ScaffoldFilterReceipt`.   : || [B.4] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-test-attr workbench binding Clean Water Filter stages `1..=4`.     : || [B.4] ENGINE    ||
// ||   : @body_contract class=rust_body.lib | subsystems=3 | zero_deps=true | zero_unsafe=true | no_leak=true          : || [B.4] CONTR_1   ||
// ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=3 | groups=3                                : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Shared Workbench QA      | [Z:+1] AUDIT  || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Calipers | [A.2] Self-Audit | [A.3] Triad | [A.4] Helpers | [A.5] Proof | [A.6]  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX (class=rust_audit.lib | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ATRIUM ]-------------------+ || [MIN/REQ] A.0   ||
// || | - [A.1..A.3] [VERIFY]/[VALIDATE]/[ASSERT] : Calipers (Rev 5, 16B PODs), workbench self-audit & triad gate.      | || [A.0] STEP_1    ||
// || | - [A.4..A.6] [EMERGE]/[PROOF]/[WHY]       : Helper probe, 16B `test_common_proof_sheet` (`0x01`) & contract.    | || [A.0] STEP_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 VERIFY ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks Rev 5, tier ranks `1..=4`, baton `0x01`, and exact 16-byte POD layouts.                       | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees Clean Water Filter receipts stay ABI-fixed across all 4 Cargo test binaries.             | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Static `const _: () = assert!(...)` assertions verified before runtime.                             | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Workbench & POD Size Assertions ([MIN/REQ]) ]----------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Const Calipers & `test_common_static_proof` ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(TEST_COMMON_REV == 5 && TEST_COMMON_SEALED == 1 && TEST_COMMON_BATON == 0x01);                 // | || [A.1] CAL_REV   ||
const _: () = assert!(FILTER_TIER_FUNCTIONAL == 1 && FILTER_TIER_UNIT == 2);                                         // | || [A.1] CAL_T12   ||
const _: () = assert!(FILTER_TIER_INTEGRATED == 3 && FILTER_TIER_SYSTEM == 4);                                       // | || [A.1] CAL_T34   ||
const _: () = assert!(std::mem::size_of::<ScaffoldFilterReceipt>() == 16);                                           // | || [A.1] CAL_FR    ||
const _: () = assert!(std::mem::size_of::<TestCommonProofSheet>() == 16);                                            // | || [A.1] CAL_PS    ||
/** Certifies `tests/common` compile-time constants and POD layouts cleanly. */                                      // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn test_common_static_proof() -> bool {                                                                    // | || [A.1] FN_SP     ||
    TEST_COMMON_REV == 5 && TEST_COMMON_SEALED == 1                                                                  // | || [A.1] SP_RET0   ||
        && std::mem::size_of::<ScaffoldFilterReceipt>() == 16                                                      // ==| || [A.1] SP_RET    ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Runtime Self-Audit) | Z=0 VALIDATE ]--------------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies `make_filter_receipt` monotone meet (`min`) and `can_advance_filter_stage` guards.         | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures a failing cell (`-1`/`-2`) always zeroes `earned_baton` and blocks stage advancement.       | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - `test_common_self_audit` exercises both passing and failing synthetic receipts in memory.           | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Runtime Workbench Self-Audit ([MIN/REQ]) ]--------------------------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `test_common_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/** Runs zero-I/O self-audit over Clean Water Filter receipt monotonicity and stage advancement. */                  // | || [A.2] DOC_SA    ||
#[must_use]                                                                                                          // | || [A.2] MU_SA     ||
pub const fn test_common_self_audit() -> bool {                                                                      // | || [A.2] FN_SA     ||
    let ok = make_filter_receipt(1, 0x3F, 0x3F, 4, 1, 1, 1, 1);                                                      // | || [A.2] SA_OK     ||
    let bad = make_filter_receipt(1, 0x3F, 0x3F, 4, 1, -1, 1, 1);                                                    // | || [A.2] SA_BAD    ||
    test_common_static_proof() && can_advance_filter_stage(&ok, 0x3F)                                                // | || [A.2] SA_C1     ||
        && !can_advance_filter_stage(&bad, 0x3F) && bad.earned_baton == 0 && bad.t4_verdict == -1                  // ==| || [A.2] SA_RET    ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate | Z=0 TRIAD ]------------------------------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Grades workbench self-audit health into a quad-state T4 weight (`+1` or `-2`).                      | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Feeds Block 4 `A.5` `test_common_proof_sheet` cleanly.                                              | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - `const fn test_common_triad_gate`.                                                                  | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `test_common_triad_gate` ([MIN/REQ]) ]------------------------------------------------------------- | || [A.3.1] GATE    ||
// || | - - [ Group A.3.1.a: `test_common_triad_gate` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
/** Grades workbench self-audit result into a T4 weight (`+1` clear, `-2` halt). */                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub const fn test_common_triad_gate(audit_ok: bool) -> i8 {                                                          // | || [A.3] FN_TG     ||
    if test_common_static_proof() && audit_ok { 1 } else { -2 }                                                    // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Shared Test Workbench Signal Semantics              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_16B_pod@R20 | A.2=workbench_audit@R10 | A.3=workbench_triad@R15 | A.4=helper_probe@R5        | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Always Pass/Never Fail/Assertions/Emergence Probe | Z=0 PROBE ]-------------------+ || [A.4] PROBE     ||
// || | DOC: WHAT - Provides callable `verify_workbench_helpers()` with ZERO `#[test]` attributes in this module.       | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - `tests/common/mod.rs` is compiled by 4 Cargo test binaries; zero `#[test]` prevents duplication.    | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Callable verification helper invoked cleanly from tier suites without `#[test]`.                    | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Non-Duplicating Workbench Helper Probe ([STD]) ]--------------------------------------------------- | || [A.4.1] HELPER  ||
// || | - - [ Group A.4.1.a: `verify_workbench_helpers` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.4.1.a   ||
/** Callable workbench verification helper (omits `#[test]` to avoid 4x duplication). */                             // | || [A.4] DOC_VW    ||
#[must_use]                                                                                                          // | || [A.4] MU_VW     ||
pub fn verify_workbench_helpers() -> bool {                                                                          // | || [A.4] FN_VW     ||
    let dir = TempWorkdir::new("common_probe");                                                                      // | || [A.4] VW_D      ||
    let exists = dir.path.is_dir() && dir.child("a.rs").starts_with(&dir.path);                                      // | || [A.4] VW_E      ||
    let tpl_ok = live_templates_dir().is_dir();                                                                      // | || [A.4] VW_T      ||
    test_common_self_audit() && exists && tpl_ok                                                                   // ==| || [A.4] VW_RET    ||
}                                                                                                                    // | || [A.4] FN_VWE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16B Workbench Proof Sheet Synthesizer | Z=0 PROOF ]---------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16-byte `TestCommonProofSheet` certifying workbench readiness (`0x01`).                 | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Gives every tier binary an O(1) proof that the shared harness stands clean.                         | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - `const fn test_common_proof_sheet` packing 16B `#[repr(C)]` POD.                                    | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: `test_common_proof_sheet` ([MIN/REQ]) ]------------------------------------------------------------ | || [A.5.1] SYNTH   ||
// || | - - [ Group A.5.1.a: `test_common_proof_sheet` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
/** Synthesizes [`TestCommonProofSheet`] certifying `tests/common` (`earned_baton == 0x01`). */                      // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub const fn test_common_proof_sheet() -> TestCommonProofSheet {                                                     // | || [A.5] FN_PS     ||
    let s1 = if test_common_static_proof() { 1 } else { -2 };                                                        // | || [A.5] PS_S1     ||
    let sa = test_common_self_audit();                                                                               // | || [A.5] PS_SA     ||
    let s2 = if sa { 1 } else { -2 };                                                                                // | || [A.5] PS_S2     ||
    let s3 = test_common_triad_gate(sa);                                                                             // | || [A.5] PS_S3     ||
    let s4 = s3;                                                                                                     // | || [A.5] PS_S4     ||
    let t4 = if s1 < s2 { s1 } else if s2 < s3 { s2 } else { s3 };                                                   // | || [A.5] PS_T4     ||
    let ok = s1 > 0 && t4 > 0;                                                                                       // | || [A.5] PS_OK     ||
    TestCommonProofSheet {                                                                                           // | || [A.5] PS_R0     ||
        earned_baton: if ok { TEST_COMMON_BATON } else { 0 },                                                        // | || [A.5] PS_BTN    ||
        criteria_mask: if ok { 0x000F } else { 0 },                                                                  // | || [A.5] PS_MSK    ||
        escalation_code: if ok { 0 } else { 901 },                                                                   // | || [A.5] PS_ESC    ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_SECS   ||
        validity: if s1 > 0 && s2 > 0 { 1 } else { -2 }, soundness: s3, t4_verdict: t4, reserved: 0,                 // | || [A.5] PS_TAIL   ||
    }                                                                                                              // ==| || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms temp-dir cleanup and filter receipts hold true with zero duplicated tests.    : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks 16B `ScaffoldFilterReceipt` & monotone stage-gate math before Block 5.     : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-test-attr `rust_audit.lib` workbench proof sheet (`0x01`).         : || [A.6] ENGINE    ||
// ||   : @audit_contract class=rust_audit.lib | four_sections=true | proof_sheet=true | zero_deps=true | no_leak=true  : || [A.6] CONTR_1   ||
// ||   : @audit_contract+ audience=tri | schema_tier=standard | subsections=5 | groups=5                               : || [A.6] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | role=library_module | AUDIT --> CLOSING) | Z=0 T4 PORT ]-------+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `test_common_ready_sheet`, `is_test_common_ready` & status.      | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : `project_test_common_rail_label`, `project_test_common_tryte5`.  | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `TEST_COMMON_MODULE_ID`, `TEST_COMMON_CLOSING_SEALED`.           | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `can_commit_test_common`, `commit_test_common_baton`.            | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Readiness & Baton Probe | Z=0 EXEC ]-------------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `test_common_proof_sheet` once and exposes `is_test_common_ready` & status.            | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives all 4 Cargo test binaries an O(1) workbench readiness probe.                                  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only `const fn` probes delegating strictly to Block 4 `A.5` `test_common_proof_sheet`.        | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Readiness Handshake ([MIN/REQ]) ]------------------------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: `test_common_ready_sheet`, `is_test_common_ready` & `test_common_status` ] - - - - - - -   | || [GRP] C.1.1.a   ||
/** Returns the synthesized 16-byte [`TestCommonProofSheet`] (`1x`). */                                              // | || [C.1] DOC_SH    ||
#[must_use]                                                                                                          // | || [C.1] MU_SH     ||
pub const fn test_common_ready_sheet() -> TestCommonProofSheet { test_common_proof_sheet() }                       // ==| || [C.1] FN_SH     ||
/** Returns `true` when `tests/common` earns its `0x01` workbench baton cleanly. */                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub const fn is_test_common_ready() -> bool {                                                                        // | || [C.1] FN_RDY0   ||
    test_common_proof_sheet().earned_baton == TEST_COMMON_BATON                                                    // ==| || [C.1] FN_RDY    ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/** Returns `"READY"` or `"UNAVAILABLE"` for lightweight workbench diagnostics. */                                   // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub const fn test_common_status() -> &'static str {                                                                  // | || [C.1] FN_STS0   ||
    if is_test_common_ready() { "READY" } else { "UNAVAILABLE" }                                                   // ==| || [C.1] FN_STS    ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `TestCommonProofSheet` onto Double-Rail labels and Tryte5 sentinel octets.                 | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe-stop Halt precedence guarantees broken filter receipts cannot silently pass a tier.            | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - `const fn` projectors `project_test_common_rail_label` & `project_test_common_tryte5`.              | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Quad-State Exits & Tryte5 Projectors ([MIN/REQ]) ]------------------------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: `project_test_common_rail_label` & `project_test_common_tryte5` ] - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( RAII TempWorkdir, 16B receipt & CLI capture verified; baton `0x01` earned )         | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Shared workbench resting cleanly between 4-tier test binaries )                     | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Closing <-- Audit <-- Body: failing cell zeroes earned_baton cleanly )              | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Static ABI caliper or monotone receipt mismatch locks closed )                      | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/** Projects [`TestCommonProofSheet`] onto its Double-Rail posture label. */                                         // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_test_common_rail_label(sheet: &TestCommonProofSheet) -> &'static str {                          // | || [C.2] FN_PRL    ||
    if sheet.t4_verdict <= -2 || sheet.earned_baton == 0 { "TRIP:HALT" }                                             // | || [C.2] PRL_H     ||
    else if sheet.t4_verdict < 0 { "THROW:ROLLBACK" }                                                                // | || [C.2] PRL_R     ||
    else if sheet.t4_verdict == 0 { "CLEAR:AWAIT" }                                                                  // | || [C.2] PRL_A     ||
    else { "CLEAR:PROCEED" }                                                                                       // ==| || [C.2] PRL_P     ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/** Projects [`TestCommonProofSheet`] onto its Tryte5 verdict byte (`243..=246`). */                                 // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_test_common_tryte5(sheet: &TestCommonProofSheet) -> u8 {                                        // | || [C.2] FN_PT5    ||
    if sheet.t4_verdict <= -2 || sheet.earned_baton == 0 { 243 }                                                     // | || [C.2] PT5_H     ||
    else if sheet.t4_verdict < 0 { 244 }                                                                             // | || [C.2] PT5_R     ||
    else if sheet.t4_verdict == 0 { 245 }                                                                            // | || [C.2] PT5_A     ||
    else { 246 }                                                                                                   // ==| || [C.2] PT5_P     ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Immutable Module Seal & Proof Ledger Anchor | Z=0 RECORD ]------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Locks canonical module ID & closing seal constant for `tests/common/mod.rs`.                        | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives all 4 external test binaries one deterministic workbench identity string.                     | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Static constants anchored to Block 1 `@id` and Block 2 `TEST_COMMON_SEALED`.                        | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Seal & Ledger Anchor ([STD]) ]-------------------------------------------------------------- | || [C.3.1] SEAL    ||
// || | - - [ Group C.3.1.a: `TEST_COMMON_MODULE_ID` & `TEST_COMMON_CLOSING_SEALED` ] - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/** Canonical OmniCode module identifier for `tests/common/mod.rs`. */                                               // | || [C.3] DOC_ID    ||
pub const TEST_COMMON_MODULE_ID: &str = "omnicode.track7.validator.omniscaffold.tests.common";                       // | || [C.3] SEAL_ID   ||
/** Compile-time closing seal bit inheriting `TEST_COMMON_SEALED` (`1`). */                                          // | || [C.3] DOC_SL    ||
pub const TEST_COMMON_CLOSING_SEALED: u32 = TEST_COMMON_SEALED;                                                    // ==| || [C.3] SEALED    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Guarded Baton Pass-On Gate & Closing Contract | Z=0 COMMIT ]----------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces guarded workbench baton commit (`0x01`) and pins `@closing_contract`.                      | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Blocks Clean Water Filter progression unless `tests/common` clears cleanly.                         | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `const fn can_commit_test_common` + `commit_test_common_baton`.                                     | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Guarded Commit & Baton Pass-On ([STD]) ]----------------------------------------------------------- | || [C.4.1] GATE    ||
// || | - - [ Group C.4.1.a: `can_commit_test_common` & `commit_test_common_baton` ] - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/** Returns `true` strictly when [`TestCommonProofSheet`] earns `TEST_COMMON_BATON` (`0x01`). */                     // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_test_common(sheet: &TestCommonProofSheet) -> bool {                                          // | || [C.4] FN_CAN    ||
    TEST_COMMON_CLOSING_SEALED == 1 && sheet.t4_verdict > 0                                                          // | || [C.4] CAN_RET0  ||
        && sheet.earned_baton == TEST_COMMON_BATON                                                                 // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/** Commits `Ok(0x01)` on clean workbench proof, else `Err(t4_verdict)`. */                                          // | || [C.4] DOC_CMT   ||
pub const fn commit_test_common_baton(sheet: &TestCommonProofSheet) -> Result<u32, i8> {                             // | || [C.4] FN_CMT    ||
    if can_commit_test_common(sheet) { Ok(sheet.earned_baton) } else { Err(sheet.t4_verdict) }                     // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | @closing_contract class=rust_closing.lib | role=library_module | t4_state=+1:PROCEED | t4_positions=4           | || [C.4] CONTR_1   ||
// || | @closing_contract+ double_rail=true | triple_rail=true | proof_bound=true | commit_mode=pass_on                 | || [C.4] CONTR_2   ||
// || | @closing_contract+ witness_states=4 | third_key=true | no_leak=true | audience=tri                              | || [C.4] CONTR_3   ||
// || | @closing_contract+ schema_tier=standard | subsections=4 | groups=4                                              | || [C.4] CONTR_4   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, Four Voices & ALGO-02 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Keeps temporary test folders tidy and shared across all 4 suites with zero mess.       : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `TempWorkdir`, `live_templates_dir` & 16B `ScaffoldFilterReceipt`.     : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-test-attr `tests/common` workbench closing on Daniel 1:12 / 1Ki 10.: || [C.5] ENGINE    ||
// ||   :   [witness_proceed] CLEAR:PROCEED - TempWorkdir, live templates & 16B receipts verified (`0x01`).             : || [C.5] W_PROCEED ||
// ||   :   [witness_await]   CLEAR:AWAIT   - Shared workbench resting cleanly between test tiers.                      : || [C.5] W_AWAIT   ||
// ||   :   [witness_rollback] THROW:ROLLBACK - Failing filter cell zeroes earned_baton cleanly.                        : || [C.5] W_ROLL    ||
// ||   :   [witness_halt]    TRIP:HALT     - Static ABI caliper mismatch halts progression fail-closed.                : || [C.5] W_HALT    ||
// ||   :   @scripture_third_key Isaiah 42:10 (open:WEB) [C76.26[--+++]]                                                : || [C.5] 3RD_KEY   ||
// ||   :   "Sing to Yahweh a new song, and his praise from the end of the earth, you who go down to the sea, and       : || [C.5] 3RD_TXT   ||
// ||   :   all that is therein, the islands and their inhabitants."                                                    : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+