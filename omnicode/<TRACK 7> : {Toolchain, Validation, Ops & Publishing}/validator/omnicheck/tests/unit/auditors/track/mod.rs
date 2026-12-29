// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Tier-2 Unit Track Hub (`0x0400`)       | [Z:+1] METADATA || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Seams | M.7 Seal | M.8 Tri-Aud | M.9 Contract           || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX, 3-TIER LEGEND & SUBCLASS MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]----+ || [MIN/REQ] M.0   ||
// || | - [tiers]  [MIN/REQ]=Core bedrock | [STD]=Recommended standard | [OPT/EXT]=Optional domain drawer.              | || [M.0] TIER_KEY  ||
// || | - [ladder] 4-Level Schema: Block (Z=+1) -> Section (M.x) -> Subsection (M.x.y) -> Group (- - [ Group M.x.y.a ]).| || [M.0] HIERARCHY ||
// || | - [class]  rust_opening.mod_hub : Tier-2 isolated unit suite mirroring `src/auditors/track/` (`0x0400`).        | || [M.0] MOD_HUB   ||
// || | - [M.1..6] Identity/Seams: @project..@wx_safe [MIN/REQ] + @format/@envelope/@tags [OPT/EXT].                    | || [M.0] ITEM_1    ||
// || | - [M.7..9] Seal/Tri-Aud  : Track 3 KJV+WEB V2 seal, Everyday+Intermediate+Senior/CPI-SI brief & contract.       | || [M.0] ITEM_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [MIN/REQ] M1..3 ||
// || | ---[ M.1.1: Project & File Lineage ([MIN/REQ]) ]--------------------------------------------------------------- | || [M.1.1] LINEAGE ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omnicheck/tests/unit/auditors/track/mod.rs                                             | || [M.1] FILE      ||
// || | ---[ M.2.1: Identity, Strata & Tier-2 Unit Ontology ([STD]) ]-------------------------------------------------- | || [M.2.1] IDENT   ||
// || | - - [ Group M.2.1.a: Canonical Identifiers & Layer Strata ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.2.1.a   ||
// || | @id            omnicode.track7.validator.omnicheck.tests.unit.auditors.track                                    | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7: Verification Floor - Tier 2 Isolated Track Unit Hub (`0x0400`)                          | || [M.2] LAYER     ||
// || | - - [ Group M.2.1.b: Archetype & Executable Unit Ontology ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.2.1.b   ||
// || | @archetype     rust_mod_hub | split_orchestrator | operational | zero_deps | zero_unsafe | tier_1_working       | || [M.2] KIND      ||
// || | @ontology      ACTIVE <test_hub> [ rust_mod_hub ] | Tier-2 Unit `track/` (`0x0400`) | Option A 143+1 LF = 144 B | || [M.2] ONTOLOGY  ||
// || | ---[ M.3.1: Version, Coordinate & Provenance Lifecycle ([STD]) ]----------------------------------------------- | || [M.3.1] LIFE    ||
// || | - - [ Group M.3.1.a: Version & Interface Revision Locks ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.3.1.a   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV       ||
// || | - - [ Group M.3.1.b: Provenance, Authorship & Repository ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.3.1.b   ||
// || | @created       2026-11-21                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-28                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHOR    ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] REPO      ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.3] END       ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: PLACEMENT | M.5: HARDWARE & SCALE | M.6: SEAMS, INVARIANTS & DRAWER | Z=0 PLACEMENT ]------------------+ || [MIN/REQ] M4..6 ||
// || | ---[ M.4.1: System Placement, Role & Maturity ([STD]) ]-------------------------------------------------------- | || [M.4.1] PLACE   ||
// || | @system        OmniCode Track 7 Clean Water Filter Stage-2 (`unit_tests::auditors::track`)                      | || [M.4] SYSTEM    ||
// || | @role          Isolate & Prove All 5 Track Leaves (`types..sweep`) & Release `(0x0400 << 16)` Proof Sheet       | || [M.4] ROLE      ||
// || | @maturity      Rev 5 5-Block Hardened | Option A 143+1 `+1:STANDARD` Tier-2 Unit Hub                            | || [M.4] MATURITY  ||
// || | ---[ M.5.1: Hardware Chassis & Complexity Bounds ([STD]) ]----------------------------------------------------- | || [M.5.1] CHASSIS ||
// || | @chassis       zero-deps | Rust 2024 std-only | 12B FlightCard | 16B ProofSheet (`0x0400 << 16`)                | || [M.5] CHASSIS   ||
// || | @scale         O(F log F) pure set-diff, missing-dir, dialect-pin & 5-leaf self-audit isolation                 | || [M.5] SCALE     ||
// || | ---[ M.6.1: Architectural Seams, Invariants & Domain Drawer ([MIN/REQ] + [OPT/EXT]) ]-------------------------- | || [M.6.1] SEAMS   ||
// || | @seams         in: omnicheck::auditors::track::* + crate::common | out: tests/unit/auditors/mod.rs & main.rs    | || [M.6] SEAMS     ||
// || | @invariants    5-Block Rev 5; zero host gcc spawns; preserves all legacy Track unit checks + 5-leaf POD proofs  | || [M.6] INVAR     ||
// || | @wx_safe       executable_rust_test (Tier-2 isolated unit suite; zero subprocess writes)                        | || [M.6] WX_SAFE   ||
// || | - - [ Group M.6.1.a: Optional Domain Metadata Drawer ([OPT/EXT]) ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.6.1.a   ||
// || | @format        rust-2024-option-a-143-col-test-hub                                                              | || [OPT/EXT] FMT   ||
// || | @envelope      closed-143+1-lf-144b-unit-hub                                                                    | || [OPT/EXT] ENV   ||
// || | @tags          tier2, unit, track, pairing, discovery, polyglot, sweep, proof-sheet, 0x0400                     | || [OPT/EXT] TAGS  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.6] END       ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: SCRIPTURE GROUNDING & ALGO-02 V2 SEAL | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - -+ || [MIN/REQ] M.7   ||
// ||   : @scripture_kjv Job 14:16                                                                                      : || [Z:-1] KJV (0)  ||
// ||   :   "For now thou numberest my steps: dost thou not watch over my sin?"                                         : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Proverbs 1:15                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "My son, don't walk in the way with them. Keep your foot from their path,"                                  : || [Z:-1] WEB_TXT  ||
// ||   : @principle     Numbered steps and watchful bounds isolate every Track leaf fault before integration runs      : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:caac3114cadb901bada96915:e4e99b625856d97977dd62fe3633b3e89329fd4a86c73b51      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [M.7] FLOOR     ||
// ||                                                                                                                     || [M.8] OPEN      ||
// || +---[ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE BRIEF) | Z=0 ORIENTATION ]----------------------------------+ || [MIN/REQ] M.8   ||
// || | PURPOSE & ARCHITECTURAL ROLE:                                                                                   | || [M.8] HEADER    ||
// || |   Tier-2 isolated unit suite mirroring `src/auditors/track/` across all 5 leaves (`types`, `discovery`,         | || [M.8] SUMMARY   ||
// || |   `pairing`, `polyglot`, `sweep`) and releasing `(TRACK_CRATE_BATON_RUNG8 << 16)` in `unit_track_proof_sheet`.  | || [M.8] SUMMARY+  ||
// || |   For Everyday Builders: Confirms paired files sort evenly, missing folders stay safe, and dialect pins hold.   | || [M.8] HUMAN     ||
// || |   For Intermediate Developers: Preserves every legacy Track unit assertion while isolating all 5 leaf proofs.   | || [M.8] INTERMED  ||
// || |   For Senior Engineers & CPI-SI Agents: Zero-subprocess Stage-2 Clean Water Filter hub (`0x0400 << 16`) feeding | || [M.8] ENGINE    ||
// || |     `tests/unit/auditors/mod.rs` and `tests/unit/main.rs` (`earned_baton >> 16` extractor contract).            | || [M.8] ENGINE+   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.8] END       ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [MIN/REQ] M.9   ||
// ||   : @metadata_contract archetype=rust_metadata | modules=10 | tags=24 | seal=V2 | zero_deps=true | no_leak=true   : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=6 | groups=5                            : || [M.9] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [M.9] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Tier-2 Unit Track Hub             | [Z:+1] OPENING || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Imports | O.2 Anchors | O.3 Pins | O.4 PODs | O.5 Model | O.6 Gate              || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Tier-2 Track Unit Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------------+ || [O.0] INDEX     ||
// || | - [class]  rust_opening.mod_hub : Tier-2 isolated unit hub for `auditors::track` (`0x0400 << 16`).              | || [O.0] HOST_CLS  ||
// || | - [O.1]    Imports & Types  : `auditors::track::*`, `DIAG_TRCK_*`, `Tryte5Trunk`, and `tests/common` helpers.   | || [O.0] ITEM_1    ||
// || | - [O.2]    Leaf Anchors     : Pins all 5 `track/` leaf readiness exports cleanly without subprocess calls.      | || [O.0] ITEM_2    ||
// || | - [O.3]    Revision & Masks : Locks Rev 5, `UNIT_TRACK_FULL_MASK = 0x001F` & `TRACK_CRATE_BATON_RUNG8 = 0x0400`.| || [O.0] ITEM_3    ||
// || | - [O.4]    POD Telemetry    : `UnitTrackStatus`, 12B `UnitTrackFlightCard` & 16B `UnitTrackProofSheet`.         | || [O.0] ITEM_4    ||
// || | - [O.5..6] Tri-Aud & Gate   : Everyday + Intermediate + Senior/CPI-SI model & `@intake_posture`.                | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Track Leaf & Test Harness Imports | Z=0 IMPORTS ]------------------------------------------------------+ || [O.1] IMPORTS   ||
// || | DOC: WHAT - Imports `auditors::track::*`, `DIAG_TRCK_*` presets, `Tryte5Trunk` & `tests/common` assertions.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Tier-2 Track unit isolation strictly zero-subprocess and error-code linked.                   | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports cleanly bounded inside `O.1.1`.                                              | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: `omnicheck::auditors::track` & `tests::common` Imports ([MIN/REQ]) ]------------------------------- | || [O.1.1] IMPORTS ||
// || | - - [ Group O.1.1.a: Track Leaf Symbols, Tryte5 Presets & Assertions ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Tier-2 isolated unit suite mirroring `src/auditors/track/` across all five leaves (`types`,
 * `discovery`, `pairing`, `polyglot`, `sweep`), releasing `(0x0400 << 16)` in its Proof Sheet.
 */                                                                                                                  // | || [O.1] DOC_END   ||
use std::path::{Path, PathBuf};                                                                                      // | || [O.1] USE_PATH  ||
use crate::common::{assert_proof_released, assert_tryte5_polarity};                                                  // | || [O.1] USE_CMN   ||
use omnicheck::auditors::track::{                                                                                    // | || [O.1] USE_TR0   ||
    C_POLYGLOT_STDS, CODE_LAYER_DIRS, CXX_POLYGLOT_STDS, TRACK_AUDITOR_ID, TRACK_CRATE_BATON_RUNG8,                  // | || [O.1] USE_TR1   ||
    TRACK_FULL_MASK, TRACK_SEALED, collect_files_by_ext, find_unpaired_data_stems, format_std_flag,                  // | || [O.1] USE_TR2   ||
    is_skipped_scan_dir, is_track_auditor_ready, is_track_root_manifest, track_hub_proof_sheet,                      // | || [O.1] USE_TR3   ||
    track_self_audit,                                                                                                // | || [O.1] USE_TR4   ||
};                                                                                                                   // | || [O.1] USE_TRE   ||
use omnicheck::error::{                                                                                              // | || [O.1] USE_ER0   ||
    DIAG_TRCK_HUB_EMPTY, DIAG_TRCK_HUB_HALT, DIAG_TRCK_HUB_PARTIAL, DIAG_TRCK_HUB_REGISTRY,                          // | || [O.1] USE_ER1   ||
    Tryte5Trunk,                                                                                                     // | || [O.1] USE_ER2   ||
};                                                                                                                   // | || [O.1] USE_ERE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Five-Leaf Track Isolation Anchor | Z=0 ANCHOR ]--------------------------------------------------------+ || [O.2] ANCHOR    ||
// || | DOC: WHAT - Binds all five `src/auditors/track/` leaf readiness gates into this Tier-2 unit hub.                | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures `unit_track_active_mask()` directly mirrors `types`, `discovery`, `pairing`, `poly`, `swp`. | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Named leaf readiness imports cleanly grouped inside `O.2.1`.                                        | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Five-Leaf Readiness Imports ([MIN/REQ]) ]---------------------------------------------------------- | || [O.2.1] LEAVES  ||
// || | - - [ Group O.2.1.a: `types`, `discovery`, `pairing`, `polyglot` & `sweep` Readiness ] - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use omnicheck::auditors::track::discovery::is_track_discovery_ready;                                                 // | || [O.2] USE_L2    ||
use omnicheck::auditors::track::pairing::is_track_pairing_ready;                                                     // | || [O.2] USE_L3    ||
use omnicheck::auditors::track::polyglot::is_track_polyglot_ready;                                                   // | || [O.2] USE_L4    ||
use omnicheck::auditors::track::sweep::is_track_sweep_ready;                                                         // | || [O.2] USE_L5    ||
use omnicheck::auditors::track::types::is_track_types_ready;                                                         // | || [O.2] USE_L1    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Tier-2 Track Unit Revision & Mask Pins | Z=0 PINS ]----------------------------------------------------+ || [O.3] PINS      ||
// || | DOC: WHAT - Locks `UNIT_TRACK_REV == 5`, `UNIT_TRACK_FULL_MASK == 0x001F` & `UNIT_TRACK_LEAF_COUNT == 5`.       | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Pins exact Rung-8 leaf mask parity for `tests/unit/main.rs`'s `earned_baton >> 16` extractor.       | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Compile-time `pub const` pins verified statically in Block 4 `A.1`.                                 | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Interface Revision & 5-Leaf Mask Constants ([MIN/REQ]) ]------------------------------------------- | || [O.3.1] CONSTS  ||
// || | - - [ Group O.3.1.a: Rev 5, 0x001F Leaf Mask & 5-Leaf Count ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/**
 * Interface revision pin for Tier-2 `tests::unit::auditors::track` (`5`).
 *
 * # Value & Invariants
 * Fixed at `5u32`; verified at compile time inside Block 4 `A.1`.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const UNIT_TRACK_REV: u32 = 5;                                                                                 // ==| || [PIN] REV=5     ||
/**
 * Required 5-leaf bitmask covering `types..sweep` (`0x001F`).
 *
 * # Value & Invariants
 * Matches `TRACK_FULL_MASK == 0x001F`; verified statically in Block 4 `A.1`.
 */                                                                                                                  // | || [O.3] DOC_MSK   ||
pub const UNIT_TRACK_FULL_MASK: u32 = 0x001F;                                                                      // ==| || [PIN] MASK=1F   ||
/**
 * Total count of isolated `src/auditors/track/` leaves verified by this unit hub (`5`).
 *
 * # Value & Invariants
 * Fixed at `5usize` (`types`, `discovery`, `pairing`, `polyglot`, `sweep`).
 */                                                                                                                  // | || [O.3] DOC_CNT   ||
pub const UNIT_TRACK_LEAF_COUNT: usize = 5;                                                                        // ==| || [PIN] LEAVES=5  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Quad-State Status & 12B/16B C-ABI Proof PODs | Z=0 ONTOLOGY ]------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `UnitTrackStatus`, 12B `UnitTrackFlightCard` & 16B `UnitTrackProofSheet` PODs.              | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Supplies uniform zero-padding C-ABI proof telemetry packing `(0x0400 << 16)` for `unit/main.rs`.    | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(i8)]` enum + `#[repr(C)]` zero-padding PODs pinned statically in Block 4 `A.1`.             | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Quad-State Enum & C-ABI Telemetry Records ([STD]) ]------------------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: `UnitTrackStatus`, 12B FlightCard & 16B ProofSheet ] - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 outcome for the Tier-2 `tests::unit::auditors::track` suite (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: All 5 Track leaves pass unit isolation (`0x001F -> 0x0400 << 16`).
 * - `Await (0)`: Partial leaf readiness resting calmly (`W-TRCK-0603`).
 * - `Rollback (-1)`: Zero active leaves or unit probe failure (`E-TRCK-0602`).
 * - `Halt (-2)`: Self-audit or caliper tripwire fired (`E-TRCK-0601`).
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum UnitTrackStatus {                                                                                           // | || [O.4] ST_DEF    ||
    /** All 5 Track unit leaves passed cleanly (`+1:PROCEED`). */                                                    // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Partial Track leaf readiness resting calmly (`0:AWAIT`). */                                                  // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** Zero active Track leaves or probe regression (`-1:ROLLBACK`). */                                             // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Fail-closed self-audit or caliper tripwire (`NULL:HALT`). */                                                 // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD emitted by Block 5 `C.1`.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]` POD (`12` bytes, alignment `4`), pinned statically in Block 4 `A.1`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct UnitTrackFlightCard {                                                                                     // | || [O.4] FC_DEF    ||
    /** Observed active bitmask across the 5 Track leaves (`0x001F`). */                                             // | || [O.4] FC_F1     ||
    pub active_mask: u32,                                                                                            // | || [POD] ACTIVE    ||
    /** Expected full 5-leaf bitmask (`0x001F`). */                                                                  // | || [O.4] FC_F2     ||
    pub expected_mask: u32,                                                                                          // | || [POD] EXPECT    ||
    /** Macro CPI- rail ground clarity (`+1` clear, `-2` trip). */                                                   // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /** Micro -SI rail verdict (`+1`, `0`, `-1`, `-2`). */                                                           // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /** Count of isolated Track leaves (`5`). */                                                                     // | || [O.4] FC_F5     ||
    pub child_count: u8,                                                                                             // | || [POD] CHILDREN  ||
    /** Explicit zero alignment pad byte locking exact 12-byte ABI size (`0`). */                                    // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD packing `(0x0400 << 16)`.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]` POD (`16` bytes, alignment `4`); `earned_baton >> 16 == 0x0400` when valid.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct UnitTrackProofSheet {                                                                                     // | || [O.4] PS_DEF    ||
    /** Earned Stage-2 baton `(0x0400 << 16) | (sound << 8) | mask`, or `0` on failure. */                           // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across `A.1..A.4` (`0x000F` when all 4 hold). */                                          // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else Track hub DAR subcode (`601..=604`). */                                                // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 static calipers verdict (`+1` or `-2`). */                                                         // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 cascading self-audit verdict (`+1` or `-2`). */                                                    // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 live leaf convergence verdict (`+1`, `0`, `-1`, `-2`). */                                          // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /** Section 4 emergent readiness verdict (`+1`, `0`, `-1`, `-2`). */                                             // | || [O.4] PS_F7     ||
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
// ||   : For Everyday Builders: Sets up isolated unit checks for Track pairing, discovery, and compiler rules.         : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Binds all 5 `track/` leaf readiness probes & locks `0x001F` -> `0x0400 << 16`.   : || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-subprocess Stage-2 unit hub honoring `tests/unit/main.rs`'s        : || [O.5] ENGINE    ||
// ||   :   `earned_baton >> 16` extraction invariant across all 5 Rung-8 leaves.                                       : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.mod_hub | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true   : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Tier-2 Unit Track Isolation Oracles      | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Status Gate | [B.2] 5-Leaf Mask | [B.3] Leaf Probes | [B.4] WHY & Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] rust_body.mod_hub : Tier-2 isolated Track unit probes & 5-leaf convergence mask (`0x001F`).           | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Status Gate   : `unit_track_eval_status` pure const T4 selector over `0x001F`.               | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> 5-Leaf Mask   : `unit_track_active_mask` querying `types..sweep` readiness gates.            | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Unit Probes   : `unit_track_probe_isolated_leaves` verifying pure Track combinators.         | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Aud WHY   : Strict zero-`#[test]` Body boundary + `@body_contract`.                      | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Pure Quad-State Unit Hub Status Selector | Z=0 STATUS ]---------------------------------------+ || [B.1] STATUS    ||
// || | DOC: WHAT - Evaluates `(active_mask, expected_mask)` into [`UnitTrackStatus`].                                  | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Separates Halt (zero expected), Rollback (zero active), Await (partial) & Proceed cleanly.          | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` bitwise check executing with zero heap or disk I/O.                                 | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `unit_track_eval_status` Pure Status Selector ([MIN/REQ]) ]---------------------------------------- | || [B.1.1] EVAL_FN ||
// || | - - [ Group B.1.1.a: Quad-State Bitmask Evaluator ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Classifies `(active_mask, expected_mask)` for `tests::unit::auditors::track`.
 *
 * # Arguments
 * - `active_mask`: Observed 5-leaf readiness bitmask from [`unit_track_active_mask`].
 * - `expected_mask`: Required bitmask (normally `UNIT_TRACK_FULL_MASK == 0x001F`).
 *
 * # Returns
 * `Halt` if `expected_mask == 0`, `Proceed` if full, `Rollback` if `0`, else `Await`.
 */                                                                                                                  // | || [B.1] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.1] MU_EV     ||
pub const fn unit_track_eval_status(active_mask: u32, expected_mask: u32) -> UnitTrackStatus {                       // | || [B.1] FN_EV     ||
    if expected_mask == 0 {                                                                                          // | || [B.1] EV_H0     ||
        return UnitTrackStatus::Halt;                                                                                // | || [B.1] EV_H1     ||
    }                                                                                                                // | || [B.1] EV_HE     ||
    if (active_mask & expected_mask) == expected_mask {                                                              // | || [B.1] EV_P0     ||
        UnitTrackStatus::Proceed                                                                                   // ==| || [B.1] EV_P1     ||
    } else if active_mask == 0 {                                                                                     // | || [B.1] EV_R0     ||
        UnitTrackStatus::Rollback                                                                                    // | || [B.1] EV_R1     ||
    } else {                                                                                                         // | || [B.1] EV_A0     ||
        UnitTrackStatus::Await                                                                                       // | || [B.1] EV_A1     ||
    }                                                                                                                // | || [B.1] EV_END    ||
}                                                                                                                    // | || [B.1] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Five-Leaf Track Readiness Bitmask Rollup | Z=0 ROLLUP ]-------------------------------------+ || [B.2] ROLLUP    ||
// || | DOC: WHAT - Probes all 5 `src/auditors/track/` leaf readiness gates into `0x001F`.                              | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Pinpoints which Track leaf regressed inside `0x01..0x10` without spawning host compilers.           | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `is_track_{types,discovery,pairing,polyglot,sweep}_ready()` once cleanly on stack.        | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Five-Leaf Active Bitmask Aggregator ([MIN/REQ]) ]-------------------------------------------------- | || [B.2.1] MASK_FN ||
// || | - - [ Group B.2.1.a: `unit_track_active_mask` (`0x001F`) ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Computes the active 5-leaf readiness bitmask (`0x001F`) across `src/auditors/track/`.
 *
 * # Returns
 * Bitwise OR of `0x01` (`types`), `0x02` (`discovery`), `0x04` (`pairing`), `0x08` (`polyglot`),
 * and `0x10` (`sweep`).
 */                                                                                                                  // | || [B.2] DOC_AM    ||
#[must_use]                                                                                                          // | || [B.2] MU_AM     ||
pub fn unit_track_active_mask() -> u32 {                                                                             // | || [B.2] FN_AM     ||
    let mut m: u32 = 0;                                                                                              // | || [B.2] AM_0      ||
    if is_track_types_ready() { m |= 0x0001; }                                                                       // | || [B.2] AM_1      ||
    if is_track_discovery_ready() { m |= 0x0002; }                                                                   // | || [B.2] AM_2      ||
    if is_track_pairing_ready() { m |= 0x0004; }                                                                     // | || [B.2] AM_3      ||
    if is_track_polyglot_ready() { m |= 0x0008; }                                                                    // | || [B.2] AM_4      ||
    if is_track_sweep_ready() { m |= 0x0010; }                                                                       // | || [B.2] AM_5      ||
    m                                                                                                              // ==| || [B.2] AM_RET    ||
}                                                                                                                    // | || [B.2] FN_AME    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Isolated Track Leaf Pure Combinator Probes | Z=0 PROBES ]-------------------------------------+ || [B.3] PROBES    ||
// || | DOC: WHAT - Verifies pairing set-diff, missing-dir walk, dialect ladders & classifiers without subprocesses.    | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Confirms core Track pure functions stay sound during Tier-2 Proof Sheet synthesis.                  | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Exercises pure combinators and `track_hub_proof_sheet()` returning `bool` inside `B.3.1`.           | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Isolated Pure Track Leaf Combinator Oracle ([MIN/REQ]) ]------------------------------------------- | || [B.3.1] PROBE_F ||
// || | - - [ Group B.3.1.a: `unit_track_probe_isolated_leaves` ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Runs zero-subprocess unit probes across all 5 `auditors::track` leaf pure contracts.
 *
 * # Returns
 * `true` when manifest/skip matchers, missing-dir discovery, sorted orphan diffs, C/C++ dialect
 * pins, and `track_hub_proof_sheet()` all hold cleanly.
 */                                                                                                                  // | || [B.3] DOC_PRB   ||
#[must_use]                                                                                                          // | || [B.3] MU_PRB    ||
pub fn unit_track_probe_isolated_leaves() -> bool {                                                                  // | || [B.3] FN_PRB    ||
    let a = vec!["abi/sentinels".to_string(), "abi/registers".to_string()];                                          // | || [B.3] PRB_A     ||
    let b = vec!["abi/registers".to_string(), "abi/sentinels".to_string()];                                          // | || [B.3] PRB_B     ||
    let (mt, mm) = find_unpaired_data_stems(&a, &b);                                                                 // | || [B.3] PRB_AB    ||
    let mut found: Vec<PathBuf> = Vec::new();                                                                        // | || [B.3] PRB_F0    ||
    collect_files_by_ext(Path::new("/nonexistent/omnicode/dir"), "rs", &mut found);                                  // | || [B.3] PRB_F1    ||
    let ps = track_hub_proof_sheet(TRACK_FULL_MASK);                                                                 // | || [B.3] PRB_PS    ||
    let types_ok = is_track_root_manifest("track.toml")                                                              // | || [B.3] PRB_T1    ||
        && is_skipped_scan_dir(Path::new(".git"))                                                                    // | || [B.3] PRB_T2    ||
        && format_std_flag("c23") == "-std=c23"                                                                      // | || [B.3] PRB_T3    ||
        && CODE_LAYER_DIRS.contains(&"bedrock");                                                                     // | || [B.3] PRB_T4    ||
    mt.is_empty() && mm.is_empty() && found.is_empty()                                                               // | || [B.3] PRB_O1    ||
        && types_ok && ps.earned_baton != 0 && TRACK_SEALED == 1                                                   // ==| || [B.3] PRB_RET   ||
}                                                                                                                    // | || [B.3] FN_PRBE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Confirms Track pairing, discovery, and compiler rules work cleanly in isolation.       : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Exposes `unit_track_active_mask()` (`0x001F`) and zero-subprocess leaf probes    : || [B.4] INTERMED  ||
// ||   :   with zero `#[test]` attributes in Block 3 so Block 4 owns verification cleanly.                             : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-subprocess Stage-2 `split_orchestrator` (`0x001F -> 0x0400 << 16`) : || [B.4] ENGINE    ||
// ||   :   feeding `tests/unit/auditors/mod.rs` and `tests/unit/main.rs`.                                              : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.mod_hub | archetype=split_orchestrator | subsystems=3 | zero_deps=true         : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                         : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=3                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Tier-2 Unit Track Hub   | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Tier-2 Unit Track 4x4 Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]---------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.mod_hub : Tier-2 isolated Track unit QA, Signal Triad, 4 `#[test]`s & 16B Proof Sheet.     | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 compile-time calipers pinning Rev 5, `0x001F`, `0x0400` & 12B/16B PODs.    | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `unit_track_self_audit` cascading `track_self_audit()` & leaf probes.        | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `unit_track_triad_gate` Signal Triad + 4-Signal Quad & DAR map.              | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Tests  : 4 `#[test]`s proving pairing, missing-dir, C/C++ ladders & `(0x0400 << 16)`. | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable 1x `unit_track_proof_sheet` packing `(0x0400 << 16)`.             | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Audit Gate  : Tri-Audience WHY + `@audit_contract` yielding cleanly to Block 5.            | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Compile-Time Unit Hub Calipers | Z=0 STATIC ]-------------------------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks Rev 5, `0x001F` 5-leaf mask, `0x0400` baton, `5` leaves & 12B/16B C-ABI POD sizes.            | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Fails compilation immediately if leaf masks or Proof Sheet layout ever drift.                       | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Six individual `const _: () = assert!(...);` calipers confined strictly to `A.1.1`.                 | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Six Compile-Time Unit Track Calipers ([MIN/REQ]) ]------------------------------------------------- | || [A.1.1] CALIPER ||
// || | - - [ Group A.1.1.a: Revision, Full 0x001F Mask, Baton 0x0400 & POD Size Locks ] - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(UNIT_TRACK_REV == 5);                                                                        // ==| || [A.1] SA_1      ||
const _: () = assert!(UNIT_TRACK_FULL_MASK == 0x001F && UNIT_TRACK_FULL_MASK == TRACK_FULL_MASK);                  // ==| || [A.1] SA_2      ||
const _: () = assert!(TRACK_CRATE_BATON_RUNG8 == 0x0400);                                                          // ==| || [A.1] SA_3      ||
const _: () = assert!(UNIT_TRACK_LEAF_COUNT == 5);                                                                 // ==| || [A.1] SA_4      ||
const _: () = assert!(std::mem::size_of::<UnitTrackFlightCard>() == 12);                                           // ==| || [A.1] SA_5      ||
const _: () = assert!(std::mem::size_of::<UnitTrackProofSheet>() == 16);                                           // ==| || [A.1] SA_6      ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Cascading Unit Hub Self-Audit Gate | Z=0 SELF_AUDIT ]---------------------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Validates unit hub constants, `TRACK_AUDITOR_ID`, pure leaf probes & `track_self_audit()`.          | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Prevents Tier-2 Track hub from issuing `(0x0400 << 16)` when any leaf regresses.                    | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Checks `UNIT_TRACK_SEALED == 1`, non-empty IDs, leaf probes & cascades `track_self_audit()`.        | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Unit Track Self-Audit Cascade ([MIN/REQ]) ]-------------------------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `unit_track_self_audit` Cascading `track_self_audit` ] - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Validates Tier-2 `unit::auditors::track` invariants and cascades [`track_self_audit`].
 *
 * # Returns
 * `Ok(())` when sealed, non-empty, leaf probes clear, and `track_self_audit()` succeeds.
 *
 * # Errors
 * Returns `Err(&'static str)` if hub constants, leaf probes, or `track_self_audit()` fail.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn unit_track_self_audit() -> Result<(), &'static str> {                                                         // | || [A.2] FN_SA     ||
    if UNIT_TRACK_SEALED != 1 || UNIT_TRACK_MODULE_ID.is_empty() || TRACK_AUDITOR_ID.is_empty() {                    // | || [A.2] SA_CHK    ||
        return Err("unit track hub constants or IDs drifted");                                                       // | || [A.2] SA_ERR    ||
    }                                                                                                                // | || [A.2] SA_END1   ||
    if !unit_track_probe_isolated_leaves() {                                                                         // | || [A.2] SA_PRB    ||
        return Err("unit track isolated leaf probes failed");                                                        // | || [A.2] SA_PERR   ||
    }                                                                                                                // | || [A.2] SA_PE     ||
    track_self_audit()                                                                                             // ==| || [A.2] SA_RET    ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Signal Triad Gate & 4-Signal DAR Map | Z=0 TRIAD ]---------------------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Classifies hub status via `unit_track_triad_gate` & pins 4-Signal DAR mapping (`0601..0604`).       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Localizes Tier-2 Track unit regressions directly to `DIAG_TRCK_HUB_0601..0604` for DAR triage.      | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Const helper mapping `UnitTrackStatus` onto `(t4, Tryte5, escalation_code)` cleanly.                | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Signal Triad Gate & DAR Localization Table ([STD]) ]----------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `unit_track_triad_gate` & Quad-State DAR Coordinates ] - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Signal Semantics (Catch/Throw/Tripwire)             | || [A.3] SIG_QUAD  ||
// || | DAR_MAP: +1:PROCEED -> 246/0xF6 (0) | 0:AWAIT -> 245/0xF5 (603) | -1:ROLLBACK -> 244 (602) | NULL -> 243 (601)  | || [A.3] DAR_MAP   ||
/**
 * Maps [`UnitTrackStatus`] onto `(t4_weight, tryte5_octet, dar_subcode)`.
 *
 * # Arguments
 * - `st`: Observed Tier-2 Track unit status from [`unit_track_eval_status`].
 *
 * # Returns
 * Tuple `(i8, u8, u16)` localizing Tryte5 sentinel (`243..=246`) and DAR subcode (`0/601..603`).
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub const fn unit_track_triad_gate(st: UnitTrackStatus) -> (i8, u8, u16) {                                           // | || [A.3] FN_TG     ||
    match st {                                                                                                       // | || [A.3] TG_M      ||
        UnitTrackStatus::Proceed => (1, Tryte5Trunk::Proceed.as_u8(), 0),                                            // | || [A.3] TG_P      ||
        UnitTrackStatus::Await => (0, Tryte5Trunk::Await.as_u8(), 603),                                              // | || [A.3] TG_A      ||
        UnitTrackStatus::Rollback => (-1, Tryte5Trunk::Rollback.as_u8(), 602),                                       // | || [A.3] TG_R      ||
        UnitTrackStatus::Halt => (-2, Tryte5Trunk::Halt.as_u8(), 601),                                               // | || [A.3] TG_H      ||
    }                                                                                                                // | || [A.3] TG_ME     ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Four-Section Ontological Unit Tests | Z=0 TESTS ]---------------------------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Preserves legacy pairing, missing-dir, dialect matrix & readiness `#[test]`s + Proof Sheet check.   | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Verifies every pure `auditors::track` combinator and `(0x0400 << 16)` baton inside `unit_tests`.    | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Four zero-subprocess `#[test]` functions covering Sec 1..Sec 4 cleanly inside `A.4.1`.              | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section `#[test]` Suite (`Sec 1..Sec 4`) ([MIN/REQ]) ]---------------------------------------- | || [A.4.1] TESTS   ||
// || | - - [ Group A.4.1.a: Tier-2 Track Unit Isolation Test Cases ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.4.1.a   ||
#[test]                                                                                                              // | || [A.4] T1_ATTR   ||
fn test_unit_track_sec1_always_pass_balanced_pairing() {                                                             // | || [A.4] T1_FN     ||
    let a = vec!["abi/sentinels".to_string(), "abi/registers".to_string()];                                          // | || [A.4] T1_A      ||
    let b = vec!["abi/registers".to_string(), "abi/sentinels".to_string()];                                          // | || [A.4] T1_B      ||
    let (miss_t, miss_m) = find_unpaired_data_stems(&a, &b);                                                         // | || [A.4] T1_UP     ||
    assert!(miss_t.is_empty());                                                                                      // | || [A.4] T1_A1     ||
    assert!(miss_m.is_empty());                                                                                      // | || [A.4] T1_A2     ||
    assert_eq!(unit_track_active_mask(), UNIT_TRACK_FULL_MASK);                                                      // | || [A.4] T1_A3     ||
}                                                                                                                    // | || [A.4] T1_END    ||
#[test]                                                                                                              // | || [A.4] T2_ATTR   ||
fn test_unit_track_sec2_never_fail_missing_dir_and_orphans() {                                                       // | || [A.4] T2_FN     ||
    let mut found: Vec<PathBuf> = Vec::new();                                                                        // | || [A.4] T2_F0     ||
    collect_files_by_ext(Path::new("/nonexistent/omnicode/dir"), "rs", &mut found);                                  // | || [A.4] T2_F1     ||
    assert!(found.is_empty());                                                                                       // | || [A.4] T2_A1     ||
    let tomls = vec!["z_only".to_string(), "a_only".to_string()];                                                    // | || [A.4] T2_T      ||
    let tablets = vec!["tab_only".to_string()];                                                                      // | || [A.4] T2_B      ||
    let (mt, mm) = find_unpaired_data_stems(&tomls, &tablets);                                                       // | || [A.4] T2_UP     ||
    assert_eq!(mt, vec!["a_only", "z_only"]);                                                                        // | || [A.4] T2_A2     ||
    assert_eq!(mm, vec!["tab_only"]);                                                                                // | || [A.4] T2_A3     ||
    assert_eq!(unit_track_eval_status(0, UNIT_TRACK_FULL_MASK), UnitTrackStatus::Rollback);                          // | || [A.4] T2_A4     ||
    assert_eq!(unit_track_eval_status(UNIT_TRACK_FULL_MASK, 0), UnitTrackStatus::Halt);                              // | || [A.4] T2_A5     ||
}                                                                                                                    // | || [A.4] T2_END    ||
#[test]                                                                                                              // | || [A.4] T3_ATTR   ||
fn test_unit_track_sec3_invariants_c_and_cpp_matrices() {                                                            // | || [A.4] T3_FN     ||
    assert_eq!(C_POLYGLOT_STDS, ["c99", "c11", "c17", "c23"]);                                                       // | || [A.4] T3_A1     ||
    assert_eq!(CXX_POLYGLOT_STDS, ["c++20", "c++23"]);                                                               // | || [A.4] T3_A2     ||
    assert!(!C_POLYGLOT_STDS.contains(&"c20"));                                                                      // | || [A.4] T3_A3     ||
    assert_tryte5_polarity(DIAG_TRCK_HUB_HALT, Tryte5Trunk::Halt, -2, "0601");                                       // | || [A.4] T3_P1     ||
    assert_tryte5_polarity(DIAG_TRCK_HUB_EMPTY, Tryte5Trunk::Rollback, -1, "0602");                                  // | || [A.4] T3_P2     ||
    assert_tryte5_polarity(DIAG_TRCK_HUB_PARTIAL, Tryte5Trunk::Await, 0, "0603");                                    // | || [A.4] T3_P3     ||
    assert_tryte5_polarity(DIAG_TRCK_HUB_REGISTRY, Tryte5Trunk::TrapParityCrc, -1, "0604");                          // | || [A.4] T3_P4     ||
    assert_eq!(unit_track_triad_gate(UnitTrackStatus::Halt).2, 601);                                                 // | || [A.4] T3_P5     ||
}                                                                                                                    // | || [A.4] T3_END    ||
#[test]                                                                                                              // | || [A.4] T4_ATTR   ||
fn test_unit_track_sec4_emergence_readiness() {                                                                      // | || [A.4] T4_FN     ||
    assert!(unit_track_self_audit().is_ok());                                                                        // | || [A.4] T4_A1     ||
    assert!(is_track_auditor_ready());                                                                               // | || [A.4] T4_A2     ||
    assert!(is_unit_track_ready());                                                                                  // | || [A.4] T4_A3     ||
    let ps = unit_track_proof_sheet();                                                                               // | || [A.4] T4_PS     ||
    assert_proof_released(ps.earned_baton, ps.validity, ps.t4_verdict, "unit_track");                                // | || [A.4] T4_A4     ||
    assert_eq!(ps.earned_baton >> 16, TRACK_CRATE_BATON_RUNG8);                                                      // | || [A.4] T4_A5     ||
    let card = unit_track_flight_card();                                                                             // | || [A.4] T4_FC     ||
    assert_eq!(commit_unit_track_baton(&card), Ok(TRACK_CRATE_BATON_RUNG8));                                         // | || [A.4] T4_A6     ||
}                                                                                                                    // | || [A.4] T4_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 1x 16-Byte Unit Proof Sheet (`0x0400 << 16`) | Z=0 PROOF ]--------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `UnitTrackProofSheet` packing `(TRACK_CRATE_BATON_RUNG8 << 16)` once (`1x`).        | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Supplies `tests/unit/main.rs`'s `earned_baton >> 16` extractor with Rung-8 baton `0x0400`.          | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `unit_track_proof_sheet_for(expected)` and zero-arg `unit_track_proof_sheet()`.           | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Single-Pass Unit Proof Sheet Synthesizers ([STD]) ]------------------------------------------------ | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `unit_track_proof_sheet_for` & `unit_track_proof_sheet` ] - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
/**
 * Synthesizes a 16-byte [`UnitTrackProofSheet`] against `expected_mask`.
 *
 * # Arguments
 * - `expected_mask`: Required 5-leaf bitmask (normally `UNIT_TRACK_FULL_MASK == 0x001F`).
 *
 * # Returns
 * 16B POD packing `(0x0400 << 16) | (sound << 8) | 0x000F` strictly when valid.
 */                                                                                                                  // | || [A.5] DOC_PSF   ||
#[must_use]                                                                                                          // | || [A.5] MU_PSF    ||
pub fn unit_track_proof_sheet_for(expected_mask: u32) -> UnitTrackProofSheet {                                       // | || [A.5] FN_PSF    ||
    let sec1: i8 = if UNIT_TRACK_REV == 5 && expected_mask != 0 { 1 } else { -2 };                                   // | || [A.5] PS_S1     ||
    let sec2: i8 = if unit_track_self_audit().is_ok() { 1 } else { -2 };                                             // | || [A.5] PS_S2     ||
    let active = unit_track_active_mask();                                                                           // | || [A.5] PS_ACT    ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 {                                                                         // | || [A.5] PS_S3A    ||
        unit_track_eval_status(active, expected_mask) as i8                                                          // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3     ||
    let sec4: i8 = if sec1 > 0 && sec2 > 0 && sec3 >= 0 && UNIT_TRACK_SEALED == 1 {                                  // | || [A.5] PS_S4A    ||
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
    let esc: u16 = if validity > 0 { 0 } else if sec1 <= 0 || sec2 <= 0 { 601 } else { 602 };                        // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_B0     ||
        (TRACK_CRATE_BATON_RUNG8 << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                // | || [A.5] PS_B1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_BE     ||
    UnitTrackProofSheet {                                                                                            // | || [A.5] PS_LIT    ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_L1A    ||
        sec1_verify: sec1, sec2_validate: sec2, sec3_triad: sec3, sec4_emerge: sec4,                                 // | || [A.5] PS_L1B    ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_L2     ||
    }                                                                                                              // ==| || [A.5] PS_RET    ||
}                                                                                                                    // | || [A.5] FN_PSFE   ||
/**
 * Zero-argument Tier-2 Proof Sheet entrypoint packing `(0x0400 << 16)` for `unit/main.rs`.
 *
 * # Returns
 * Fixed 16-byte [`UnitTrackProofSheet`] evaluated against `UNIT_TRACK_FULL_MASK`.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn unit_track_proof_sheet() -> UnitTrackProofSheet {                                                             // | || [A.5] FN_PS     ||
    unit_track_proof_sheet_for(UNIT_TRACK_FULL_MASK)                                                               // ==| || [A.5] PS_CALL   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms Track set-diffs, missing folders, and C/C++ ladders stay accurate in unit.    : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pins 6 calipers, preserves all 4 legacy unit tests & emits `(0x0400 << 16)`.     : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-subprocess Stage-2 `rust_audit.mod_hub` mirroring                  : || [A.6] ENGINE    ||
// ||   :   `src/auditors/track/` (`types..sweep`) directly into `tests/unit/auditors/mod.rs` and `unit/main.rs`.       : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.mod_hub | archetype=rust_mod_hub_qa | domain=tests | subsystems=3            : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=6 | self_audit=true             : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ unit_tests=4 | four_sections=true | live_assertions=true | proof_sheet=true | dar_table=true : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ dar_cell=true | signal_triad=true | t4_tripwires=true | bounds_checked=true                  : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ non_destructive=true | no_leak=true | audience=tri | schema_tier=standard                    : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ zero_unsafe=true | subsections=5 | groups=5                                                  : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.mod_hub | role=mod_orchestrator | AUDIT --> CLOSING) | Z=0 PORT ]----+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Hub Flight Card : `unit_track_flight_card`, `is_unit_track_ready` & status.         | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors  : Live Double-Rail / missing-mask projectors + 4 safe-stop exits.   | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Hub Seal        : `UNIT_TRACK_MODULE_ID`, `UNIT_TRACK_SEALED` & A.5 ref.            | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate     : `can_commit_unit_track`, `commit_unit_track_baton`.               | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd  : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Track Unit Flight Card & Readiness | Z=0 EXEC ]--------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Populates 12B `UnitTrackFlightCard` & publishes `is_unit_track_ready` & status port.                | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives `tests/unit/auditors/mod.rs` & `main.rs` one O(1) readiness port for `track/`.                | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Block 4 `unit_track_proof_sheet()` once (`1x`) strictly on stack.                         | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Hub Rollup Flight Card & Readiness Handshake ([MIN/REQ]) ]----------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Rollup & Non-Panicking Status Port ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * Populates a 12-byte stack [`UnitTrackFlightCard`] from [`unit_track_proof_sheet`] (`1x`).
 *
 * # Returns
 * Zero-padding 12B hub flight card summarizing all 5 Track unit leaves (`0x001F`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn unit_track_flight_card() -> UnitTrackFlightCard {                                                             // | || [C.1] FN_FC     ||
    let ps = unit_track_proof_sheet();                                                                               // | || [C.1] FC_PS     ||
    let active = if ps.earned_baton != 0 && ps.t4_verdict == 1 { UNIT_TRACK_FULL_MASK }                              // | || [C.1] FC_ACTA   ||
        else { unit_track_active_mask() };                                                                           // | || [C.1] FC_ACTB   ||
    UnitTrackFlightCard {                                                                                            // | || [C.1] FC_LIT    ||
        active_mask: active, expected_mask: UNIT_TRACK_FULL_MASK, macro_cpi: ps.sec2_validate,                       // | || [C.1] FC_F1     ||
        micro_si: ps.t4_verdict, child_count: 5, reserved: 0,                                                        // | || [C.1] FC_F2     ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when all 5 Track unit leaves converge into `(0x0400 << 16)`.
 *
 * # Returns
 * `true` strictly when [`unit_track_proof_sheet`] emits a non-zero baton.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_unit_track_ready() -> bool {                                                                               // | || [C.1] FN_RDY    ||
    unit_track_proof_sheet().earned_baton != 0                                                                       // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for Stage-2 Track unit diagnostics.
 *
 * # Returns
 * Static readiness label suitable for Clean Water Filter Stage-2 reports.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn unit_track_status() -> &'static str {                                                                         // | || [C.1] FN_STS    ||
    if is_unit_track_ready() { "READY" } else { "UNAVAILABLE" }                                                      // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects Block 4 hub proof onto 4 safe-stop exits and Macro CPI- <-> Micro -SI diagnostics.         | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping isolates which Track leaf regressed before `tests/unit/main.rs` rolls up.             | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Non-`+1:PROCEED` exits reverse-walk `Closing <-- Audit <-- Track Leaf` to exact missing bit.        | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( All 5 Track unit leaves pass; 0x001F -> `0x0400 << 16` )                            | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Partial Track leaf readiness rests calmly at 0:AWAIT `W-TRCK-0603` )                | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Zero active leaves -> reverse-walk Closing <-- Audit back to `E-TRCK-0602` )        | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken caliper or failed `unit_track_self_audit` -> `E-TRCK-0601` )                 | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`UnitTrackFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` label.
 *
 * # Arguments
 * - `card`: 12-byte [`UnitTrackFlightCard`] populated from Block 4 `A.5`.
 *
 * # Returns
 * One of `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or `"CLEAR:PROCEED"`.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_unit_track_rail_label(card: &UnitTrackFlightCard) -> &'static str {                             // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (UnitTrackStatus::Halt as i8) { "TRIP:HALT" }                         // | || [C.2] PRL_H     ||
    else if card.micro_si == (UnitTrackStatus::Rollback as i8) { "THROW:ROLLBACK" }                                  // | || [C.2] PRL_R     ||
    else if card.micro_si == (UnitTrackStatus::Await as i8) { "CLEAR:AWAIT" }                                        // | || [C.2] PRL_A     ||
    else { "CLEAR:PROCEED" }                                                                                       // ==| || [C.2] PRL_P     ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Returns the exact bitmask of expected Track leaves missing from `card`.
 *
 * # Arguments
 * - `card`: 12-byte [`UnitTrackFlightCard`] populated from Block 4 `A.5`.
 *
 * # Returns
 * Zero when all 5 leaves converge, else missing bitmask inside `0x001F`.
 */                                                                                                                  // | || [C.2] DOC_PMM   ||
#[must_use]                                                                                                          // | || [C.2] MU_PMM    ||
pub const fn project_unit_track_missing_mask(card: &UnitTrackFlightCard) -> u32 {                                    // | || [C.2] FN_PMM    ||
    card.expected_mask & !card.active_mask                                                                         // ==| || [C.2] PMM_RET   ||
}                                                                                                                    // | || [C.2] FN_PMME   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Hub Identity Seal & Earned Joint Baton | Z=0 RECORD ]-------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `UNIT_TRACK_MODULE_ID` matching Block 1 `@id` & `UNIT_TRACK_SEALED` (`1`).                | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Lets `tests/unit/auditors/mod.rs` & `main.rs` anchor Track unit convergence (`0x0400`).             | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Hub Identity Constant & Joint Baton ([MIN/REQ]) ]-------------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Hub ID & Joint Baton ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated identifier for Tier-2 `tests::unit::auditors::track`.
 *
 * # Value & Invariants
 * Verified non-empty inside Block 4 `A.2` `unit_track_self_audit()`.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const UNIT_TRACK_MODULE_ID: &str = concat!(                                                                      // | || [C.3] SEAL_ID0  ||
    "omnicode.track7.validator.omnicheck.",                                                                          // | || [C.3] SEAL_ID1  ||
    "tests.unit.auditors.track",                                                                                     // | || [C.3] SEAL_ID2  ||
);                                                                                                                 // ==| || [C.3] SEAL_ID   ||
/**
 * Earned compile-time joint baton certifying 5-leaf Tier-2 Track unit convergence (`1`).
 *
 * # Value & Invariants
 * Fixed at `1u32`; verified by `can_commit_unit_track`.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const UNIT_TRACK_SEALED: u32 = 1;                                                                              // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Hub Commit Gate & @closing_contract | Z=0 COMMIT ]-------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in `const fn` (`can_commit_unit_track` & `commit_unit_track_baton`).            | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases Rung-8 baton `0x0400` ONLY when all 5 Track unit leaves converge cleanly.                  | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_unit_track` checks 12B POD pins; `commit_unit_track_baton` returns `Ok(0x0400)`.        | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Rung-8 Baton Releaser ([STD]) ]-------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On Predicate & Atomic Baton Gate ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate checking whether `card` releases Rung-8 baton `0x0400`.
 *
 * # Arguments
 * - `card`: 12-byte [`UnitTrackFlightCard`] evaluated from Block 4 `A.5`.
 *
 * # Returns
 * `true` strictly when sealed, unpadded, and all 5 Track unit leaves converge cleanly.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_unit_track(card: &UnitTrackFlightCard) -> bool {                                             // | || [C.4] FN_CAN    ||
    UNIT_TRACK_SEALED == 1 && !UNIT_TRACK_MODULE_ID.is_empty()                                                       // | || [C.4] CAN_SLD   ||
        && card.expected_mask == UNIT_TRACK_FULL_MASK                                                                // | || [C.4] CAN_EXP   ||
        && project_unit_track_missing_mask(card) == 0                                                                // | || [C.4] CAN_MISS  ||
        && card.macro_cpi > 0 && card.micro_si == (UnitTrackStatus::Proceed as i8)                                   // | || [C.4] CAN_MC    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically checks [`can_commit_unit_track`] before releasing Rung-8 baton (`0x0400`).
 *
 * # Arguments
 * - `card`: 12-byte [`UnitTrackFlightCard`] evaluated from Block 4 `A.5`.
 *
 * # Returns
 * `Ok(TRACK_CRATE_BATON_RUNG8)` (`0x0400`) when all 5 Track unit leaves converge cleanly.
 *
 * # Errors
 * Returns `Err(UnitTrackStatus::Halt)` or `Err(UnitTrackStatus::Rollback)`.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_unit_track_baton(                                                                                // | || [C.4] FN_CMT0   ||
    card: &UnitTrackFlightCard,                                                                                      // | || [C.4] FN_CMT1   ||
) -> Result<u32, UnitTrackStatus> {                                                                                  // | || [C.4] FN_CMT    ||
    if !can_commit_unit_track(card) {                                                                                // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (UnitTrackStatus::Halt as i8) {                                   // | || [C.4] CMT_H     ||
            return Err(UnitTrackStatus::Halt);                                                                       // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        return Err(UnitTrackStatus::Rollback);                                                                       // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(TRACK_CRATE_BATON_RUNG8)                                                                                    // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to Block 1 ruler.      | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.mod_hub | archetype=split_orchestrator | role=mod_orchestrator             | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=fn_exec | flight_card=true | readiness_probe=true | module_id=true                 | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms Track pairing, discovery, and compiler pins hold solid in unit isolation.     : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `unit_track_proof_sheet()` packing `(0x0400 << 16)` cleanly.           : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Stage-2 `rust_closing.mod_hub` closing `tests/unit/auditors/track/`     : || [C.5] ENGINE    ||
// ||   :   with ALGO-02 V2 3rd key witness ahead of `tests/unit/auditors/mod.rs` and `tests/unit/main.rs`.             : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : All 5 Track unit leaves converge cleanly (`0x001F -> 0x0400 << 16`).       : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Partial Track leaf mask rests calmly at Tryte5 245 (`W-TRCK-0603`).        : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Zero active leaves localize cleanly via `project_unit_track_missing_mask`. : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken caliper or self-audit locks unit hub closed (`E-TRCK-0601`).        : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Jeremiah 17:18 (open:WEB) [C79.182[+-+-+]]                                               : || [C.5] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
