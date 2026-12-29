// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Tier-1 Functional: track::discovery     | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/tests/functional/auditors/track/discovery.rs                                 | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.tests.functional.auditors.track.discovery                    | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Verification Floor - Tier-1 Functional Leaf (`src/auditors/track/discovery.rs`, `0x02`)  | || [M.2] LAYER     ||
// || | @archetype     rust_unit_test | verification_probe | std_only | zero_deps | zero_unsafe | tier_1_working        | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_unit_test ] | Option A 143+1 LF = 144 B | Rust 2024                        | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-28                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-28                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Functional Seams ([MIN/REQ]) ]------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Track 7 Verification Floor (`omnicheck::auditors::track::discovery`)                    | || [M.4] SYSTEM    ||
// || | @role          Screen Lexical File Walkers, Skip-Dir Pruning, Safe Reader & 4 `DIAG_TRCK_DISC_*` (`0x02`)       | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Tier-1 Functional Leaf)                           | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(F log F) surface screen feeding `tests/functional/auditors/track/mod.rs` (`0x02`, 4 links)     | || [M.5] SCALE     ||
// || | @format        rust_vault_unit_test                                                                             | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 (leaf 0x02) | IDEAL=4 (4 sections) | MAX=16B Filter Receipt               | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests class:rust_metadata.unit_test schema_tier:standard                                  | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         tests: src/auditors/track/discovery.rs | converges_in: functional/auditors/track/mod.rs          | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Screens 4 `DIAG_TRCK_DISC_*` presets (`0201..0204`), sorted dedup & missing-dir resilience.   | || [M.6] INVAR 2   ||
// || |                3. Exports 16B `func_track_discovery_filter_receipt()` (`tier_rank = 1`, bit `0x02`, 4 links).   | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Proverbs 3:17                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "Her ways are ways of pleasantness, and all her paths are peace."                                           : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Proverbs 8:2                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "On the top of high places by the way, where the paths meet, she stands."                                   : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C67.191[+0--+]] (Proverbs 3:17) | [C68.80[-++++]] (Proverbs 8:2) dual-witness coordinates     : || [Z:-1] ANCHOR   ||
// ||   : @principle     Peaceful deterministic tree walks gather Track items reliably where every directory path meets : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:2c479c7ecedd5b5ade5b6b92:f5f97272dfe9067fb1700e56c23ae3107f102ac982abeb4b      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Confirms Track folder scanning stays alphabetical, skips build caches, and handles   : || [M.8] HUMAN     ||
// ||   :     missing directories calmly before deeper Track suites run.                                                : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Mirrors `src/auditors/track/discovery.rs` 1:1, screening `collect_files_by_*`, : || [M.8] INTERMED  ||
// ||   :     `dedup_sorted`, `read_track_item_with_rules` & `DIAG_TRCK_DISC_0201..0204` into `0x02`.                   : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Stage-1 Clean Water Filter leaf (`0x02`, 4 links) converging into     : || [M.8] ENGINE    ||
// ||   :     `tests/functional/auditors/track/mod.rs` (`0x001F -> 0x0400`) ahead of Tier-2 unit isolation.             : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.unit_test | modules=10 | tags=24 | seal=V2 | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, unit-test ontology, and ALGO-02 V2 placeholder locked; yielding Static Hemisphere X to Block 2.     : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Functional track::discovery       | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Imports | O.3 Pins | O.4 Status & PODs | O.5 Model | O.6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Functional Track Discovery Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.unit_test : Tier-1 functional leaf screening `omnicheck::auditors::track::discovery`.   | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Suite Rustdoc & Allow: Closed `/*! ... */` docs + `#![allow(dead_code)]`.                  | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Zero-Dep Firewall    : Strictly `std::path`, `common`, `track::discovery` & `DIAG_TRCK_*`. | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Leaf Pins & Bit      : Rev 5, leaf bit `0x02`, diagnostic link target `4`.                 | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Status & Proof PODs  : `FuncTrackDiscStatus`, 12B FlightCard & 16B ProofSheet.             | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Leaf Multi-Line Rustdoc & Dead-Code Allowance | Z=0 THRESHOLD ]----------------------------------------+ || [O.1] SUITE_DOC ||
// || | DOC: WHAT - Documents Stage-1 functional screening for `omnicheck::auditors::track::discovery` (`0x02`).        | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Screens lexical directory walkers, dedup sorting, safe reads & 4 `DIAG_TRCK_DISC_*` codes first.    | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed `/*! ... */` multi-line docs + `#![allow(dead_code)]` cleanly inside `O.1.1`.                | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Documentation & Allow Latch ([MIN/REQ]) ]---------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Functional Track Discovery Leaf Header & Covered Diagnostic Codes ] - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Tier-1 functional Clean Water Filter leaf screening `auditors::track::discovery` (`0x02`).
 *
 * # Diagnostic Codes Screened (`4`)
 * - `[E-TRCK-0201]` (`DIAG_TRCK_DISC_IO_READ_FAIL`), `[E-TRCK-0202]`
 *   (`DIAG_TRCK_DISC_TRAVERSAL_OR_SKIP`), `[E-TRCK-0203]` (`DIAG_TRCK_DISC_ORDER_OR_DEDUP`), and
 *   `[E-TRCK-0204]` (`DIAG_TRCK_DISC_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
#![allow(dead_code)]                                                                                               // ==| || [PIN] ALLOW_DC  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-Dep Workbench & Track Discovery Import Firewall | Z=0 FIREWALL ]----------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits `Path`/`PathBuf`, `crate::common`, `track::discovery`, `error` & `CheckReport`/`RuleSet`.    | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps functional tests strictly external to the crate with zero private crate access.               | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports confined to `O.2.1` with zero leakage into Blocks 3, 4, or 5.                | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Workbench & `track::discovery` Public Bindings ([MIN/REQ]) ]--------------------------------------- | || [O.2.1] TARGET  ||
// || | - - [ Group O.2.1.a: Filter Receipts, Track Discovery Primitives & Diagnostic Presets ] - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::path::{Path, PathBuf};                                                                                      // | || [O.2] USE_PTH   ||
use crate::common::{                                                                                                 // | || [O.2] USE_C0    ||
    CleanWaterFilterReceipt, FILTER_TIER_FUNCTIONAL, TempDirGuard, assert_proof_released,                            // | || [O.2] USE_C1    ||
    assert_tryte5_polarity, make_filter_receipt,                                                                     // | || [O.2] USE_C2    ||
};                                                                                                                   // | || [O.2] USE_CE    ||
use omnicheck::auditors::track::discovery::{                                                                         // | || [O.2] USE_D0    ||
    TRACK_DISCOVERY_BATON_BIT, TRACK_DISCOVERY_SEALED, collect_files_by_ext, collect_files_by_name,                  // | || [O.2] USE_D1    ||
    dedup_sorted, discovery_self_audit, is_track_discovery_ready, read_track_item_with_rules,                        // | || [O.2] USE_D2    ||
    track_discovery_proof_sheet,                                                                                     // | || [O.2] USE_D3    ||
};                                                                                                                   // | || [O.2] USE_DE    ||
use omnicheck::error::{                                                                                              // | || [O.2] USE_E0    ||
    DIAG_TRCK_DISC_IO_READ_FAIL, DIAG_TRCK_DISC_ORDER_OR_DEDUP, DIAG_TRCK_DISC_SELF_AUDIT_HALT,                      // | || [O.2] USE_E1    ||
    DIAG_TRCK_DISC_TRAVERSAL_OR_SKIP, Tryte5Trunk,                                                                   // | || [O.2] USE_E2    ||
};                                                                                                                   // | || [O.2] USE_EE    ||
use omnicheck::{CheckReport, RuleSet, T4Verdict};                                                                  // ==| || [O.2] USE_CR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Functional Leaf Pins & Bitmask | Z=0 PINS ]--------------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, leaf bit `0x02`, and explicit diagnostic link count (`4` codes screened).              | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Aligns `tests/functional/auditors/track/discovery.rs` 1:1 with `track/discovery.rs` (`0x02`).       | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Checked statically in Block 4 `A.1` const assertions before runtime tests execute.                  | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Leaf Revision, Convergence Bit & Link Quota ([MIN/REQ]) ]------------------------------------------ | || [O.3.1] VECTORS ||
// || | - - [ Group O.3.1.a: Functional Track Discovery Leaf Constants ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Tier-1 functional `track::discovery` leaf ABI revision pin (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed at `5u32`; asserted at compile time in Block 4 `A.1`.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const FUNC_TRCK_DISC_REV: u32 = 5;                                                                             // ==| || [PIN] REV=5     ||
/**
 * Convergence bit owned by `tests::functional::auditors::track::discovery` (`0x02`).
 *
 * # Value & Invariants
 * Mirrors `TRACK_DISCOVERY_BATON_BIT` (`0x02`) inside `tests/functional/auditors/track/mod.rs`.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const FUNC_TRCK_DISC_BIT: u16 = 0x0002;                                                                        // ==| || [PIN] BIT=02    ||
/**
 * Count of distinct `DIAG_TRCK_DISC_*` presets verified by this functional leaf (`4`).
 *
 * # Value & Invariants
 * Fixed at `4u16` (`0201..=0204`), summed into `tests/functional/auditors/track/mod.rs`.
 */                                                                                                                  // | || [O.3] DOC_LNK   ||
pub const FUNC_TRCK_DISC_LINK_COUNT: u16 = 4;                                                                      // ==| || [PIN] LNK=4     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Functional Status, 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]-----------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `FuncTrackDiscStatus`, 12B FlightCard & 16B ProofSheet PODs.                                | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees uniform C-ABI proof telemetry across every Stage-1 Track functional leaf.                | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(i8)]` enum + `#[repr(C)]` zero-padding PODs pinned statically in Block 4 `A.1`.             | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Functional Status Enum & Proof PODs ([STD]) ]------------------------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: FuncTrackDiscStatus, 12B Flight Card & 16B Proof Sheet ] - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 outcome for `tests::functional::auditors::track::discovery` (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`, `Await (0)`, `Rollback (-1)`, and `Halt (-2)`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum FuncTrackDiscStatus {                                                                                       // | || [O.4] ST_DEF    ||
    /** All 4 functional `track::discovery` screens cleared (`+1:PROCEED`). */                                       // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Functional check resting cleanly at standby (`0:AWAIT`). */                                                  // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** Walk, skip, dedup, or read check failed (`-1:ROLLBACK`). */                                                  // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Self-audit or compile-time seal invariant tripped (`NULL:HALT`). */                                          // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Functional Track Discovery Flight Card POD.
 *
 * # Fields
 * - `static_asserts`, `unit_tests`, `macro_cpi`, `micro_si`, `sections`, `reserved`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct FuncTrackDiscFlightCard {                                                                                 // | || [O.4] FC_DEF    ||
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
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Functional Track Discovery Proof Sheet POD.
 *
 * # Fields
 * - `earned_baton`, `criteria_mask`, `escalation_code` (`201..=204`), `sec1..sec4`, `validity`,
 *   `soundness`, `t4_verdict`, and `reserved` (`0`).
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct FuncTrackDiscProofSheet {                                                                                 // | || [O.4] PS_DEF    ||
    /** Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`). */                                     // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold). */                               // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else DAR subcode (`201` or `204`). */                                                       // | || [O.4] PS_F3     ||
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
// ||   : For Everyday Builders: Confirms folder walking stays sorted, skips caches, and reads files calmly upfront.    : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Pins `FUNC_TRCK_DISC_BIT = 0x0002`, 4 `DIAG_TRCK_DISC_*` presets & PODs ahead    : || [O.5] INTERMED  ||
// ||   :   of Block 3 `func_track_discovery_filter_receipt()` for `tests/functional/auditors/track/mod.rs`.            : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Stage-1 Clean Water Filter leaf (`0x02`) grounding             : || [O.5] ENGINE    ||
// ||   :   `src/auditors/track/discovery.rs` soundness ahead of Tier-2 unit isolation (`0x001F -> 0x0400`).            : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.unit_test | zero_deps=true | zero_unsafe=true | repr_c=true                : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Functional track::discovery Oracle        | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Nominal Probes | [B.2] Fault Probes | [B.3] Filter Receipt | [B.4] WHY/Gate  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] rust_body.unit_test : Stage-1 functional probes & Filter receipt for `auditors::track::discovery`.    | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Nominal Probes   : `sample_clean_track_disc_probes` checking lexical walk, skip & dedup.     | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Fault Vectors    : `sample_fault_track_disc_probes` testing missing dir & missing file I/O.  | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Filter Receipt   : `func_track_discovery_filter_receipt` & `eval_func_track_disc_status`.    | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY : Strict zero-`#[test]` Body boundary + `@body_contract`.                   | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Lexical Directory Walk, Skip-Dir & Dedup Nominal Probes | Z=0 FIXTURES ]----------------------+ || [B.1] FIXTURES  ||
// || | DOC: WHAT - Verifies `collect_files_by_ext`, `collect_files_by_name` & `dedup_sorted` inside `TempDirGuard`.    | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Track discovery stays lexically sorted and skips `target/` caches deterministically.       | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Writes 3 scratch files + 1 `target/` decoy inside RAII `TempDirGuard` and checks exact order.       | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Clean Track Discovery Surface Probe ([MIN/REQ]) ]-------------------------------------------------- | || [B.1.1] NOM_FNS ||
// || | - - [ Group B.1.1.a: Sorted Collection, Skip-Dir Pruning & Dedup Determinism ] - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Screens nominal `auditors::track::discovery` lexical walking, skip-dir pruning, and dedup.
 *
 * # Returns
 * `true` when `collect_files_by_ext` skips `target/`, `collect_files_by_name` locates
 * `CMakeLists.txt`, and `dedup_sorted` canonicalizes unsorted duplicate paths.
 *
 * # Diagnostic & DAR Codes
 * - Screens `[E-TRCK-0202]` (`DIAG_TRCK_DISC_TRAVERSAL_OR_SKIP`) & `[E-TRCK-0203]`.
 */                                                                                                                  // | || [B.1] DOC_CLN   ||
#[must_use]                                                                                                          // | || [B.1] MU_CLN    ||
pub fn sample_clean_track_disc_probes() -> bool {                                                                    // | || [B.1] FN_CLN    ||
    let g = TempDirGuard::new("func_track_disc_ok");                                                                 // | || [B.1] CLN_G     ||
    let _ = g.write("z.rs", b"// z\n");                                                                              // | || [B.1] CLN_W1    ||
    let _ = g.write("a.rs", b"// a\n");                                                                              // | || [B.1] CLN_W2    ||
    let _ = g.write("target/ignored.rs", b"// skip\n");                                                              // | || [B.1] CLN_W3    ||
    let _ = g.write("sub/CMakeLists.txt", b"# cmake\n");                                                             // | || [B.1] CLN_W4    ||
    let mut rs: Vec<PathBuf> = Vec::new();                                                                           // | || [B.1] CLN_V1    ||
    collect_files_by_ext(g.path(), "rs", &mut rs);                                                                   // | || [B.1] CLN_C1    ||
    let mut cm: Vec<PathBuf> = Vec::new();                                                                           // | || [B.1] CLN_V2    ||
    collect_files_by_name(g.path(), "CMakeLists.txt", &mut cm);                                                      // | || [B.1] CLN_C2    ||
    let mut dup = vec![PathBuf::from("b.rs"), PathBuf::from("a.rs"), PathBuf::from("b.rs")];                         // | || [B.1] CLN_D0    ||
    dedup_sorted(&mut dup);                                                                                          // | || [B.1] CLN_D1    ||
    rs.len() == 2                                                                                                    // | || [B.1] CLN_OK1   ||
        && rs[0].ends_with("a.rs")                                                                                   // | || [B.1] CLN_OK2   ||
        && rs[1].ends_with("z.rs")                                                                                   // | || [B.1] CLN_OK3   ||
        && cm.len() == 1                                                                                             // | || [B.1] CLN_OK4   ||
        && dup == vec![PathBuf::from("a.rs"), PathBuf::from("b.rs")]                                               // ==| || [B.1] CLN_RET   ||
}                                                                                                                    // | || [B.1] FN_CLNE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Missing Directory & Unreadable Item Fault Probes | Z=0 FAULTS ]-----------------------------+ || [B.2] FAULTS    ||
// || | DOC: WHAT - Verifies nonexistent dir walks return empty safely & missing `read_track_item_with_rules` rollsback.| || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms filesystem faults emit coded `[E-TRCK-0201]` diagnostics without panicking.                | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Probes nonexistent paths and checks all 4 `DIAG_TRCK_DISC_0201..0204` presets inside `B.2.1`.       | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Missing Dir, Missing File & Diagnostic Validity Probe ([MIN/REQ]) ]-------------------------------- | || [B.2.1] FLT_FNS ||
// || | - - [ Group B.2.1.a: Safe Missing-Dir Walk, `[E-TRCK-0201]` Read Catch & Presets ] - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Screens fault containment on nonexistent directories, unreadable Track files, and presets.
 *
 * # Returns
 * `true` when missing dirs yield empty vectors, missing files record `[E-TRCK-0201]` Rollback,
 * and all 4 `DIAG_TRCK_DISC_*` presets carry valid Tryte5 polarities.
 *
 * # Diagnostic & DAR Codes
 * - Screens `[E-TRCK-0201..0204]` (`DIAG_TRCK_DISC_*`).
 */                                                                                                                  // | || [B.2] DOC_FLT   ||
#[must_use]                                                                                                          // | || [B.2] MU_FLT    ||
pub fn sample_fault_track_disc_probes() -> bool {                                                                    // | || [B.2] FN_FLT    ||
    let mut missing_rs: Vec<PathBuf> = Vec::new();                                                                   // | || [B.2] FLT_V0    ||
    collect_files_by_ext(Path::new("/nonexistent/omnicode/track_disc"), "rs", &mut missing_rs);                      // | || [B.2] FLT_W0    ||
    let mut docs: Vec<(PathBuf, Vec<u8>)> = Vec::new();                                                              // | || [B.2] FLT_D0    ||
    let mut rep = CheckReport::default();                                                                            // | || [B.2] FLT_R0    ||
    let rules = RuleSet::builtin_rev5();                                                                             // | || [B.2] FLT_RL    ||
    read_track_item_with_rules(                                                                                      // | || [B.2] FLT_RD0   ||
        Path::new("/nonexistent/omnicode/missing.toml"), &rules, &mut docs, &mut rep,                                // | || [B.2] FLT_RD1   ||
        |_, _, _, _| {},                                                                                             // | || [B.2] FLT_RD2   ||
    );                                                                                                               // | || [B.2] FLT_RDE   ||
    let io_ok = missing_rs.is_empty()                                                                                // | || [B.2] FLT_IO1   ||
        && docs.is_empty()                                                                                           // | || [B.2] FLT_IO2   ||
        && rep.verdict() == T4Verdict::Rollback                                                                      // | || [B.2] FLT_IO3   ||
        && rep.issues.iter().any(|i| i.diag_code == Some(DIAG_TRCK_DISC_IO_READ_FAIL));                              // | || [B.2] FLT_IO4   ||
    let codes_ok = DIAG_TRCK_DISC_IO_READ_FAIL.is_valid()                                                            // | || [B.2] FLT_C1    ||
        && DIAG_TRCK_DISC_TRAVERSAL_OR_SKIP.is_valid()                                                               // | || [B.2] FLT_C2    ||
        && DIAG_TRCK_DISC_ORDER_OR_DEDUP.is_valid()                                                                  // | || [B.2] FLT_C3    ||
        && DIAG_TRCK_DISC_SELF_AUDIT_HALT.is_valid();                                                                // | || [B.2] FLT_C4    ||
    io_ok && codes_ok                                                                                              // ==| || [B.2] FLT_RET   ||
}                                                                                                                    // | || [B.2] FN_FLTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Stage-1 Filter Receipt Synthesizer & Status Evaluator | Z=0 ORACLE ]--------------------------+ || [B.3] ORACLE    ||
// || | DOC: WHAT - Synthesizes 16B `func_track_discovery_filter_receipt()` (`0x02`, 4 links) & grades status.          | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Feeds `tests/functional/auditors/track/mod.rs` (`0x1F -> 0x0400`) cleanly on stack.                 | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Combines `B.1`/`B.2` screens with `track_discovery_proof_sheet()` into `make_filter_receipt`.       | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Clean Water Filter Stage-1 Receipt & Status Selector ([MIN/REQ]) ]--------------------------------- | || [B.3.1] ORC_FNS ||
// || | - - [ Group B.3.1.a: Leaf `0x02` Receipt Emitter & Pure T4 Status Selector ] - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Synthesizes the Stage-1 [`CleanWaterFilterReceipt`] for `auditors::track::discovery` (`0x02`).
 *
 * # Returns
 * 16-byte receipt (`tier_rank = 1`, `domain_mask = 0x02`, `error_code_links = 4`,
 * `earned_baton = TRACK_DISCOVERY_BATON_BIT`) when all 4 sections hold cleanly.
 *
 * # Diagnostic & DAR Codes
 * - Links `[E-TRCK-0201..0204]` (`4` presets).
 */                                                                                                                  // | || [B.3] DOC_FR    ||
#[must_use]                                                                                                          // | || [B.3] MU_FR     ||
pub fn func_track_discovery_filter_receipt() -> CleanWaterFilterReceipt {                                            // | || [B.3] FN_FR     ||
    let ps = track_discovery_proof_sheet();                                                                          // | || [B.3] FR_PS     ||
    let s1 = if sample_clean_track_disc_probes() { 1 } else { -1 };                                                  // | || [B.3] FR_S1     ||
    let s2 = if sample_fault_track_disc_probes() { 1 } else { -1 };                                                  // | || [B.3] FR_S2     ||
    let s3 = if ps.validity == 1 && ps.criteria_mask == 0x000F { 1 } else { -1 };                                    // | || [B.3] FR_S3     ||
    let s4 = if TRACK_DISCOVERY_SEALED == 1 && ps.earned_baton != 0 && is_track_discovery_ready() {                  // | || [B.3] FR_S4A    ||
        1                                                                                                            // | || [B.3] FR_S4B    ||
    } else {                                                                                                         // | || [B.3] FR_S4C    ||
        -1                                                                                                           // | || [B.3] FR_S4D    ||
    };                                                                                                               // | || [B.3] FR_S4     ||
    make_filter_receipt(                                                                                             // | || [B.3] FR_M0     ||
        FILTER_TIER_FUNCTIONAL, FUNC_TRCK_DISC_BIT, FUNC_TRCK_DISC_LINK_COUNT,                                       // | || [B.3] FR_M1     ||
        TRACK_DISCOVERY_BATON_BIT, s1, s2, s3, s4,                                                                   // | || [B.3] FR_M2     ||
    )                                                                                                              // ==| || [B.3] FR_ME     ||
}                                                                                                                    // | || [B.3] FN_FRE    ||
/**
 * Classifies a Stage-1 `track::discovery` [`CleanWaterFilterReceipt`] into [`FuncTrackDiscStatus`].
 *
 * # Arguments
 * - `rcpt`: 16-byte receipt emitted by [`func_track_discovery_filter_receipt`].
 *
 * # Returns
 * `Halt` if reserved/tier drifted, `Proceed` on clean baton, `Await` at `0`, else `Rollback`.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_func_track_disc_status(rcpt: &CleanWaterFilterReceipt) -> FuncTrackDiscStatus {                    // | || [B.3] FN_EV     ||
    if rcpt.tier_rank != FILTER_TIER_FUNCTIONAL || rcpt.reserved != 0 {                                              // | || [B.3] EV_H0     ||
        return FuncTrackDiscStatus::Halt;                                                                            // | || [B.3] EV_H1     ||
    }                                                                                                                // | || [B.3] EV_HE     ||
    if rcpt.t4_verdict == 1 && rcpt.earned_baton != 0 {                                                              // | || [B.3] EV_P0     ||
        FuncTrackDiscStatus::Proceed                                                                               // ==| || [B.3] EV_P1     ||
    } else if rcpt.t4_verdict == 0 {                                                                                 // | || [B.3] EV_A0     ||
        FuncTrackDiscStatus::Await                                                                                   // | || [B.3] EV_A1     ||
    } else {                                                                                                         // | || [B.3] EV_R0     ||
        FuncTrackDiscStatus::Rollback                                                                                // | || [B.3] EV_R1     ||
    }                                                                                                                // | || [B.3] EV_END    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Confirms Track tree scanning skips caches, sorts cleanly, and catches bad reads.       : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Exposes clean/fault probes and `func_track_discovery_filter_receipt()` (`0x02`)  : || [B.4] INTERMED  ||
// ||   :   with zero `#[test]` attributes in Block 3 so Block 4 owns verification cleanly.                             : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Stage-1 functional oracle (`0x02`, 4 links) feeding                     : || [B.4] ENGINE    ||
// ||   :   `tests/functional/auditors/track/mod.rs` (`0x001F -> 0x0400`).                                              : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.unit_test | archetype=verification_probe | subsystems=3 | zero_deps=true       : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                         : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=3                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Func track::discovery   | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Track Discovery Functional 4x4 Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.unit_test : Stage-1 functional QA for `auditors::track::discovery` (`0x02`, 4 links).      | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 5 compile-time calipers pinning Rev 5, `0x02`, 4 links & POD sizes.          | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `func_track_disc_self_audit` cascading `discovery_self_audit()`.             | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `func_track_disc_triad_gate` Signal Triad + 4-Signal Quad & DAR map.         | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Leaf Tests  : 4 `#[test]`s proving clean/fault probes, 4 `DIAG_TRCK_DISC_*` & readiness.   | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable 1x `func_track_disc_proof_sheet` (16B POD -> `0x02`).             | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Audit Gate  : Tri-Audience WHY + `@audit_contract` yielding cleanly to Block 5.            | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Compile-Time ABI & Leaf Calipers | Z=0 STATIC ]-----------------------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks Rev 5, leaf bit `0x02`, 4 diagnostic links, 12B FlightCard & 16B ProofSheet sizes.            | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Fails compilation immediately if leaf identity or C-ABI POD layout ever drifts.                     | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Anonymous `const _: ()` static assertions confined strictly to `A.1.1`.                             | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Five Compile-Time Calipers ([MIN/REQ]) ]----------------------------------------------------------- | || [A.1.1] CALIPER ||
// || | - - [ Group A.1.1.a: Revision, Bitmask, Link Count & C-ABI POD Size Locks ] - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(FUNC_TRCK_DISC_REV == 5);                                                                    // ==| || [A.1] SA_1      ||
const _: () = assert!(FUNC_TRCK_DISC_BIT == 0x0002 && TRACK_DISCOVERY_BATON_BIT == 0x02);                          // ==| || [A.1] SA_2      ||
const _: () = assert!(FUNC_TRCK_DISC_LINK_COUNT == 4);                                                             // ==| || [A.1] SA_3      ||
const _: () = assert!(std::mem::size_of::<FuncTrackDiscFlightCard>() == 12);                                       // ==| || [A.1] SA_4      ||
const _: () = assert!(std::mem::size_of::<FuncTrackDiscProofSheet>() == 16);                                       // ==| || [A.1] SA_5      ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Cascading Leaf Self-Audit Gate | Z=0 SELF_AUDIT ]-------------------------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Validates leaf constants, seal flag, and cascades `discovery_self_audit()`.                         | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Prevents Stage-1 functional leaf from issuing a baton when `track/discovery.rs` drifts.             | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Checks `FUNC_TRCK_DISC_SEALED == 1`, `FUNC_TRCK_DISC_MODULE_ID` & `discovery_self_audit()`.         | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Leaf Self-Audit Cascade ([MIN/REQ]) ]-------------------------------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `func_track_disc_self_audit` Cascading `discovery_self_audit` ] - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Validates Stage-1 `track::discovery` leaf invariants and cascades [`discovery_self_audit`].
 *
 * # Returns
 * `Ok(())` when sealed, non-empty, and `discovery_self_audit()` succeeds cleanly.
 *
 * # Errors
 * Returns `Err(&'static str)` if leaf invariants or underlying `discovery_self_audit()` fail.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn func_track_disc_self_audit() -> Result<(), &'static str> {                                                    // | || [A.2] FN_SA     ||
    if FUNC_TRCK_DISC_SEALED != 1 || FUNC_TRCK_DISC_MODULE_ID.is_empty() {                                           // | || [A.2] SA_CHK    ||
        return Err("func track::discovery leaf seal or id drifted");                                                 // | || [A.2] SA_ERR    ||
    }                                                                                                                // | || [A.2] SA_END1   ||
    discovery_self_audit()                                                                                         // ==| || [A.2] SA_RET    ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Signal Triad Gate & 4-Signal DAR Map | Z=0 TRIAD ]---------------------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Classifies live filter receipt via `func_track_disc_triad_gate` & pins 4-Signal DAR mapping.        | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Localizes `track::discovery` regressions directly to `[E-TRCK-0201..0204]` for DAR triage.          | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Const helper mapping `FuncTrackDiscStatus` onto `(t4, Tryte5, escalation_code)` cleanly.            | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Signal Triad Gate & DAR Localization Table ([STD]) ]----------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `func_track_disc_triad_gate` & Quad-State DAR Coordinates ] - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Signal Semantics (Catch/Throw/Tripwire)             | || [A.3] SIG_QUAD  ||
// || | DAR_MAP: +1:PROCEED -> 246/0xF6 (0) | 0:AWAIT -> 245/0xF5 (203) | -1:ROLLBACK -> 248 (201) | NULL -> 243 (204)  | || [A.3] DAR_MAP   ||
/**
 * Maps [`FuncTrackDiscStatus`] onto `(t4_weight, tryte5_octet, dar_subcode)`.
 *
 * # Arguments
 * - `st`: Observed Stage-1 leaf status from [`eval_func_track_disc_status`].
 *
 * # Returns
 * Tuple `(i8, u8, u16)` localizing Tryte5 sentinel (`243..=248`) and DAR subcode (`0/201..204`).
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub const fn func_track_disc_triad_gate(st: FuncTrackDiscStatus) -> (i8, u8, u16) {                                  // | || [A.3] FN_TG     ||
    match st {                                                                                                       // | || [A.3] TG_M      ||
        FuncTrackDiscStatus::Proceed => (1, Tryte5Trunk::Proceed.as_u8(), 0),                                        // | || [A.3] TG_P      ||
        FuncTrackDiscStatus::Await => (0, Tryte5Trunk::Await.as_u8(), 203),                                          // | || [A.3] TG_A      ||
        FuncTrackDiscStatus::Rollback => (-1, Tryte5Trunk::TrapBus.as_u8(), 201),                                    // | || [A.3] TG_R      ||
        FuncTrackDiscStatus::Halt => (-2, Tryte5Trunk::Halt.as_u8(), 204),                                           // | || [A.3] TG_H      ||
    }                                                                                                                // | || [A.3] TG_ME     ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Four-Section Ontological Functional Tests | Z=0 TESTS ]---------------------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Runs Sec 1 Always Pass, Sec 2 Never Fail, Sec 3 Live Polarity & Sec 4 Emergence `#[test]`s.         | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Exercises `src/auditors/track/discovery.rs` 1:1 inside Cargo's `functional_tests` binary.           | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Four thin `#[test]` functions invoking Block 3 probes and Block 4/5 Proof Sheet & Flight Card.      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section `#[test]` Suite (`Sec 1..Sec 4`) ([MIN/REQ]) ]---------------------------------------- | || [A.4.1] TESTS   ||
// || | - - [ Group A.4.1.a: `track::discovery` Stage-1 Functional Test Cases ] - - - - - - - - - - - - - - - - - - -   | || [GRP] A.4.1.a   ||
#[test]                                                                                                              // | || [A.4] T1_ATTR   ||
fn test_func_track_disc_sec1_always_pass_walk_skip_and_dedup() {                                                     // | || [A.4] T1_FN     ||
    assert!(sample_clean_track_disc_probes());                                                                       // | || [A.4] T1_A1     ||
    let rcpt = func_track_discovery_filter_receipt();                                                                // | || [A.4] T1_RC     ||
    assert_eq!(rcpt.tier_rank, FILTER_TIER_FUNCTIONAL);                                                              // | || [A.4] T1_A2     ||
    assert_eq!(rcpt.earned_baton, TRACK_DISCOVERY_BATON_BIT);                                                        // | || [A.4] T1_A3     ||
}                                                                                                                    // | || [A.4] T1_END    ||
#[test]                                                                                                              // | || [A.4] T2_ATTR   ||
fn test_func_track_disc_sec2_never_fail_missing_dir_and_read_error() {                                               // | || [A.4] T2_FN     ||
    assert!(sample_fault_track_disc_probes());                                                                       // | || [A.4] T2_A1     ||
    assert_eq!(func_track_disc_triad_gate(FuncTrackDiscStatus::Rollback).2, 201);                                    // | || [A.4] T2_A2     ||
    assert_eq!(func_track_disc_triad_gate(FuncTrackDiscStatus::Halt).2, 204);                                        // | || [A.4] T2_A3     ||
}                                                                                                                    // | || [A.4] T2_END    ||
#[test]                                                                                                              // | || [A.4] T3_ATTR   ||
fn test_func_track_disc_sec3_invariants_four_diag_trck_disc_polarities() {                                           // | || [A.4] T3_FN     ||
    assert_tryte5_polarity(DIAG_TRCK_DISC_IO_READ_FAIL, Tryte5Trunk::TrapBus, -1, "0201");                           // | || [A.4] T3_A1     ||
    assert_tryte5_polarity(DIAG_TRCK_DISC_TRAVERSAL_OR_SKIP, Tryte5Trunk::NullSentinel, -2, "0202");                 // | || [A.4] T3_A2     ||
    assert_tryte5_polarity(DIAG_TRCK_DISC_ORDER_OR_DEDUP, Tryte5Trunk::TrapParityCrc, -1, "0203");                   // | || [A.4] T3_A3     ||
    assert_tryte5_polarity(DIAG_TRCK_DISC_SELF_AUDIT_HALT, Tryte5Trunk::Halt, -2, "0204");                           // | || [A.4] T3_A4     ||
    assert_eq!(func_track_discovery_filter_receipt().error_code_links, FUNC_TRCK_DISC_LINK_COUNT);                   // | || [A.4] T3_A5     ||
}                                                                                                                    // | || [A.4] T3_END    ||
#[test]                                                                                                              // | || [A.4] T4_ATTR   ||
fn test_func_track_disc_sec4_emergence_proof_sheet_and_commit() {                                                    // | || [A.4] T4_FN     ||
    let ps = func_track_disc_proof_sheet();                                                                          // | || [A.4] T4_PS     ||
    assert_proof_released(ps.earned_baton, ps.validity, ps.t4_verdict, "func_track_disc");                           // | || [A.4] T4_A1     ||
    assert!(is_func_track_disc_ready());                                                                             // | || [A.4] T4_A2     ||
    let card = func_track_disc_flight_card();                                                                        // | || [A.4] T4_FC     ||
    assert_eq!(commit_func_track_disc_verdict(&card), Ok(FUNC_TRCK_DISC_BIT as u32));                                // | || [A.4] T4_A3     ||
}                                                                                                                    // | || [A.4] T4_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 1x 16-Byte Proof Sheet Synthesizer | Z=0 PROOF ]------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `FuncTrackDiscProofSheet` from `A.1..A.4` once (`1x`).                              | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Separates Validity from Soundness cleanly before Block 5 releases leaf bit `0x02`.                  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Monotone meet (`min`) across `sec1..sec4` with fail-closed `earned_baton = 0` on error.             | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Single-Pass Proof Sheet Synthesizer ([STD]) ]------------------------------------------------------ | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `func_track_disc_proof_sheet` 16B POD Emitter ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
/**
 * Synthesizes the 16-byte [`FuncTrackDiscProofSheet`] for `functional::auditors::track::discovery`.
 *
 * # Returns
 * 16B `#[repr(C)]` POD releasing `(0x0002 << 16) | (sound << 8) | 0x000F` strictly when valid.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn func_track_disc_proof_sheet() -> FuncTrackDiscProofSheet {                                                    // | || [A.5] FN_PS     ||
    let sec1: i8 = if FUNC_TRCK_DISC_REV == 5 && FUNC_TRCK_DISC_BIT == 0x0002 { 1 } else { -2 };                     // | || [A.5] PS_S1     ||
    let sec2: i8 = if func_track_disc_self_audit().is_ok() { 1 } else { -2 };                                        // | || [A.5] PS_S2     ||
    let rcpt = func_track_discovery_filter_receipt();                                                                // | || [A.5] PS_RC     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 {                                                                         // | || [A.5] PS_S3A    ||
        eval_func_track_disc_status(&rcpt) as i8                                                                     // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3     ||
    let sec4: i8 = if sec1 > 0 && sec2 > 0 && sec3 >= 0 && FUNC_TRCK_DISC_SEALED == 1 {                              // | || [A.5] PS_S4A    ||
        1                                                                                                            // | || [A.5] PS_S4B    ||
    } else { sec3 };                                                                                                 // | || [A.5] PS_S4     ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if sec1 >= 0 { mask |= 0x0001; }                                                                                 // | || [A.5] PS_M1     ||
    if sec2 >= 0 { mask |= 0x0002; }                                                                                 // | || [A.5] PS_M2     ||
    if sec3 >= 0 { mask |= 0x0004; }                                                                                 // | || [A.5] PS_M3     ||
    if sec4 >= 0 { mask |= 0x0008; }                                                                                 // | || [A.5] PS_M4     ||
    let t4 = sec1.min(sec2).min(sec3).min(sec4);                                                                     // | || [A.5] PS_T4     ||
    let validity: i8 = if mask == 0x000F && t4 >= 0 { 1 } else if mask == 0x000F { -2 } else { -1 };                 // | || [A.5] PS_VAL    ||
    let soundness: i8 = if validity == 1 && t4 == 1 { 1 } else if validity == 1 { 0 } else { -1 };                   // | || [A.5] PS_SND    ||
    let esc: u16 = if validity > 0 { 0 } else if sec1 <= 0 || sec2 <= 0 { 204 } else { 201 };                        // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_B0     ||
        (u32::from(FUNC_TRCK_DISC_BIT) << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                          // | || [A.5] PS_B1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_BE     ||
    FuncTrackDiscProofSheet {                                                                                        // | || [A.5] PS_LIT    ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_L1A    ||
        sec1_verify: sec1, sec2_validate: sec2, sec3_triad: sec3, sec4_emerge: sec4,                                 // | || [A.5] PS_L1B    ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_L2     ||
    }                                                                                                              // ==| || [A.5] PS_RET    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves Track folder walking stays alphabetical, skips caches, and catches I/O faults.  : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pins 5 calipers, `func_track_disc_self_audit`, Signal Triad, 4 `#[test]`s &      : || [A.6] INTERMED  ||
// ||   :   16B `func_track_disc_proof_sheet` certifying all 4 `DIAG_TRCK_DISC_*` polarities inside Block 4.            : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Stage-1 Clean Water Filter leaf (`0x02`) anchoring             : || [A.6] ENGINE    ||
// ||   :   `src/auditors/track/discovery.rs` soundness ahead of Tier-2 unit isolation (`0x001F -> 0x0400`).            : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Leaf Readiness : `func_track_disc_flight_card`, `is_func_track_disc_ready` & st.    | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors : Live Double-Rail & Tryte5 projectors + 4 safe-stop exits.          | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Leaf Seal      : `FUNC_TRCK_DISC_MODULE_ID`, `FUNC_TRCK_DISC_SEALED` & A.5 ref.     | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate    : `can_commit_func_track_disc`, `commit_func_track_disc_verdict`.    | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.        | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Leaf Flight Card & Readiness Port (`main()` [OMITTED]) | Z=0 EXEC ]----------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Populates 12B `FuncTrackDiscFlightCard` & publishes `is_func_track_disc_ready` & status port.       | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Stage-1 `track::discovery` readiness telemetry O(1) while Cargo runs Block 4 `#[test]`s.      | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Block 4 `func_track_disc_proof_sheet()` once (`1x`) strictly on stack.                    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Leaf Flight Card & Readiness Handshake ([MIN/REQ]) ]----------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Rollup & Status Port ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * Populates a 12-byte stack [`FuncTrackDiscFlightCard`] from
 * [`func_track_disc_proof_sheet`] (`1x`).
 *
 * # Returns
 * Zero-padding 12B flight card summarizing `track::discovery` Stage-1 calipers and tests.
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn func_track_disc_flight_card() -> FuncTrackDiscFlightCard {                                                    // | || [C.1] FN_FC     ||
    let ps = func_track_disc_proof_sheet();                                                                          // | || [C.1] FC_PS     ||
    FuncTrackDiscFlightCard {                                                                                        // | || [C.1] FC_LIT    ||
        static_asserts: 5, unit_tests: 4, macro_cpi: ps.sec2_validate, micro_si: ps.t4_verdict,                      // | || [C.1] FC_F1     ||
        sections: 4, reserved: 0,                                                                                    // | || [C.1] FC_F2     ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when the Stage-1 `track::discovery` leaf earns its `0x02` baton.
 *
 * # Returns
 * `true` strictly when [`func_track_disc_proof_sheet`] emits a non-zero baton.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_func_track_disc_ready() -> bool {                                                                          // | || [C.1] FN_RDY    ||
    func_track_disc_proof_sheet().earned_baton != 0                                                                  // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for Stage-1 `track::discovery` leaf diagnostics.
 *
 * # Returns
 * Static readiness label suitable for Clean Water Filter Stage-1 reports.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn func_track_disc_status() -> &'static str {                                                                    // | || [C.1] FN_STS    ||
    if is_func_track_disc_ready() { "READY" } else { "UNAVAILABLE" }                                                 // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || | NOTE (Test Harness): Custom `fn main()` is intentionally [OMITTED]; `cargo test` drives Block 4 `#[test]`s.     | || [C.1] OMIT_NOTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Live Double-Rail DAR Projectors | Z=0 PROJECT ]--------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `FuncTrackDiscFlightCard` onto 4 safe-stop T4 exits, Double-Rail labels & Tryte5 octets.   | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Stage-1 Track directory walk and read faults legible before Tier-2 unit isolation runs.       | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors reverse-walk `Closing <-- Audit <-- track::discovery` onto `CLEAR/THROW/TRIP`.     | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live Projectors ([MIN/REQ]) ]----------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Reverse-Walk Rails & Projection Functions ] - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Stage-1 `track::discovery` clears all 4 `DIAG_TRCK_DISC_*` codes -> bit `0x02` )    | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Functional `track::discovery` leaf resting calmly at Tryte5 245 pending review )    | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Walk/read fault -> reverse-walk Closing <-- Audit back to `0201` )                  | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken caliper or self-audit halts leaf closed at `0204` Tryte5 243 )               | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`FuncTrackDiscFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` label.
 *
 * # Arguments
 * - `card`: 12-byte [`FuncTrackDiscFlightCard`] populated from Block 4 `A.5`.
 *
 * # Returns
 * One of `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or `"CLEAR:PROCEED"`.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_func_track_disc_double_rail(card: &FuncTrackDiscFlightCard) -> &'static str {                   // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (FuncTrackDiscStatus::Halt as i8) { "TRIP:HALT" }                     // | || [C.2] PRL_H     ||
    else if card.micro_si == (FuncTrackDiscStatus::Rollback as i8) { "THROW:ROLLBACK" }                              // | || [C.2] PRL_R     ||
    else if card.micro_si == (FuncTrackDiscStatus::Await as i8) { "CLEAR:AWAIT" }                                    // | || [C.2] PRL_A     ||
    else { "CLEAR:PROCEED" }                                                                                       // ==| || [C.2] PRL_P     ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`FuncTrackDiscFlightCard`] onto its Tryte5 sentinel octet (`243..=246`).
 *
 * # Arguments
 * - `card`: 12-byte [`FuncTrackDiscFlightCard`] populated from Block 4 `A.5`.
 *
 * # Returns
 * Tryte5 sentinel octet matching `Tryte5Trunk::{Halt, Rollback, Await, Proceed}`.
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_func_track_disc_tryte5(card: &FuncTrackDiscFlightCard) -> u8 {                                  // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= (FuncTrackDiscStatus::Halt as i8) {                                   // | || [C.2] PT5_H     ||
        Tryte5Trunk::Halt.as_u8()                                                                                    // | || [C.2] PT5_HR    ||
    } else if card.micro_si == (FuncTrackDiscStatus::Rollback as i8) {                                               // | || [C.2] PT5_R     ||
        Tryte5Trunk::Rollback.as_u8()                                                                                // | || [C.2] PT5_RR    ||
    } else if card.micro_si == (FuncTrackDiscStatus::Await as i8) {                                                  // | || [C.2] PT5_A     ||
        Tryte5Trunk::Await.as_u8()                                                                                   // | || [C.2] PT5_AR    ||
    } else {                                                                                                         // | || [C.2] PT5_P     ||
        Tryte5Trunk::Proceed.as_u8()                                                                               // ==| || [C.2] PT5_PR    ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Leaf Identity Seal & Earned Baton | Z=0 RECORD ]------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `FUNC_TRCK_DISC_MODULE_ID` matching Block 1 `@id` & `FUNC_TRCK_DISC_SEALED` (`1`).        | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Allows `tests/functional/auditors/track/mod.rs` to pin leaf closure at compile time (`0x02`).       | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Leaf Identity Constant & Seal Baton ([MIN/REQ]) ]-------------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Leaf ID & Seal Baton ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated identity matching Block 1 `@id` for
 * `functional.auditors.track.discovery`.
 *
 * # Value & Invariants
 * Verified non-empty inside Block 4 `A.2` `func_track_disc_self_audit()`.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const FUNC_TRCK_DISC_MODULE_ID: &str =                                                                           // | || [C.3] SEAL_ID0  ||
    "omnicode.track7.validator.omnicheck.tests.functional.auditors.track.discovery";                                 // | || [C.3] SEAL_ID   ||
/**
 * Compile-time verification baton certifying Stage-1 `track::discovery` leaf closure (`1`).
 *
 * # Value & Invariants
 * Fixed at `1u32`; checked by `can_commit_func_track_disc`.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const FUNC_TRCK_DISC_SEALED: u32 = 1;                                                                          // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Leaf Commit Gate & @closing_contract | Z=0 COMMIT ]------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in `const fn` (`can_commit_func_track_disc` & `commit_*_verdict`).              | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases child leaf bit `0x02` ONLY when all 4 functional sections clear with zero padding drift.   | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_func_track_disc` checks 12B POD pins; `commit_*_verdict` returns `Ok(0x02)`.            | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Child Leaf Bit Emitter ([STD]) ]-------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On Predicate & Atomic Stage-1 Leaf Gate ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release leaf bit `0x02`.
 *
 * # Arguments
 * - `card`: 12-byte [`FuncTrackDiscFlightCard`] evaluated from Block 4 `A.5`.
 *
 * # Returns
 * `true` strictly when sealed, unpadded, and all 4 functional sections hold.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_func_track_disc(card: &FuncTrackDiscFlightCard) -> bool {                                    // | || [C.4] FN_CAN    ||
    FUNC_TRCK_DISC_SEALED == 1 && !FUNC_TRCK_DISC_MODULE_ID.is_empty()                                               // | || [C.4] CAN_SLD   ||
        && card.static_asserts == 5 && card.unit_tests == 4 && card.sections == 4                                    // | || [C.4] CAN_CNT   ||
        && card.macro_cpi > 0 && card.micro_si >= (FuncTrackDiscStatus::Await as i8)                                 // | || [C.4] CAN_MC    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_func_track_disc`] before releasing leaf bit `0x02`.
 *
 * # Arguments
 * - `card`: 12-byte [`FuncTrackDiscFlightCard`] evaluated from Block 4 `A.5`.
 *
 * # Returns
 * `Ok(0x02)` when `card` clears Commit Law.
 *
 * # Errors
 * Returns `Err("0204")` on halt or `Err("0201")` on rollback.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_func_track_disc_verdict(                                                                         // | || [C.4] FN_CMT0   ||
    card: &FuncTrackDiscFlightCard,                                                                                  // | || [C.4] FN_CMT1   ||
) -> Result<u32, &'static str> {                                                                                     // | || [C.4] FN_CMT    ||
    if !can_commit_func_track_disc(card) {                                                                           // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (FuncTrackDiscStatus::Halt as i8) {                               // | || [C.4] CMT_H     ||
            return Err("0204");                                                                                      // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        return Err("0201");                                                                                          // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(FUNC_TRCK_DISC_BIT as u32)                                                                                  // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to DAR triage.         | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.unit_test | archetype=rust_test_suite | role=unit_test_suite               | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=test_harness | flight_card=true | readiness_probe=true | module_id=true            | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms Track directory walks stay calm and sorted before unit isolation begins.      : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Feeds 12B `FuncTrackDiscFlightCard` from Block 4 `A.5` (`1x`), projects          : || [C.5] INTERMED  ||
// ||   :   Double-Rail/Tryte5 & releases leaf bit `0x02` (`4` coded links) into `functional/auditors/track/mod.rs`.    : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Stage-1 Clean Water Filter leaf closing `src/auditors/track/discovery`  : || [C.5] ENGINE    ||
// ||   :   surface verification with ALGO-02 V2 3rd key witness ahead of Tier-2 unit mirrors (`0x001F -> 0x0400`).     : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Stage-1 `track::discovery` clears all 4 `DIAG_TRCK_DISC_*` codes (`0x02`). : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Functional `track::discovery` leaf rests calmly at Tryte5 245 safely.      : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Walk/read drift localizes cleanly back to `track::discovery` via `0201`.   : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken caliper or self-audit halts leaf closed via `0204`.                 : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Psalms 20:4 (open:WEB) [C58.95[0-00+]]                                                   : || [C.5] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
