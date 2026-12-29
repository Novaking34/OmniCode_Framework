// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Rung-8 Track Directory Discovery Leaf    | [Z:+1] META   || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, Track filesystem walker chassis & seams.  | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Library Ontology ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omnicheck/src/auditors/track/discovery.rs                                              | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.track.discovery                                     | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 8 - Deterministic Track Tree Walker & Item Reader Leaf (`0x02`)                     | || [M.2] LAYER     ||
// || | @archetype     rust_lib | operational | zero_deps | zero_unsafe | tier_1_working                                | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_lib ] | Option A 143+1 LF = 144 B | Rust 2024                              | || [M.2] ONTOLOGY  ||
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
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Discovery Seams ([MIN/REQ]) ]------------------------------- | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck`)                                              | || [M.4] SYSTEM    ||
// || | @role          Discover Clean-Room Track Files, Manifests & Layer Trees Lexically (`0x02`)                      | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-8 Track Discovery Leaf)                      | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(F log F) deterministic recursive filesystem walk skipping `.git`, `target`, `.aliases`         | || [M.5] SCALE     ||
// || | @format        rust_vault_lib                                                                                   | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=empty dir | IDEAL=sorted tree | MAX=deduped multi-root scan                 | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: types, core, rules, error | out: sweep, track/mod.rs, lib.rs                                 | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Sorted deterministic traversal skipping `.git`, `target` & `.aliases`; safe read error catch. | || [M.6] INVAR 2   ||
// || |                3. Links `E-TRCK-0201..0204` & releases Leaf 0x02 baton via 16B `TrackDiscoveryProofSheet`.      | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Isaiah 49:11                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "And I will make all my mountains a way, and my highways shall be exalted."                                 : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Proverbs 15:19                                                                                 : || [Z:-1] WEB (+1) ||
// ||   :   "The way of the sluggard is like a thorn patch, but the path of the upright is a highway."                  : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C76.179[+-0++]] (Isaiah 49:11) | [C69.59[-+-0+]] (Proverbs 15:19) dual-witness coordinates    : || [Z:-1] ANCHOR   ||
// ||   : @principle     Clear sorted highways let discovery gather every Track file reliably without hidden thorns     : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:d4a8d5891cb32a7066d663ee:31f0e947dc838febfd87e55516e4584aed1d624bb5ad2b2f      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Finds every source, config, and manual inside a Track folder in predictable          : || [M.8] HUMAN     ||
// ||   :     alphabetical order while skipping temporary build caches and git internals automatically.                 : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `collect_files_by_ext`, `collect_files_by_name`, `dedup_sorted`,    : || [M.8] INTERMED  ||
// ||   :     and `read_track_item_with_rules`, re-exporting `is_track_root_manifest` and `is_skipped_scan_dir`.        : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Rung-8 Leaf `0x02` decoupling deterministic filesystem walking from   : || [M.8] ENGINE    ||
// ||   :     pairing and compiler sweeps with 12B/16B PODs & `DIAG_TRCK_DISC_*` (`E-TRCK-0201..0204`).                 : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Rung-8 Track discovery ontology, and ALGO-02 V2 placeholder locked; yielding Static Hemisphere X.   : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Track Discovery Firewall & PODs   | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Imports | O.3 Pins | O.4 PODs | O.5 Model | O.6 Gate              || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Discovery Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Rung-8 Leaf `0x02` isolating lexical Track directory walking and file reading.    | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Mod Rustdoc   : Closed `/*! ... */` docs with `E-TRCK-0201..0204` DAR codes.               | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Firewall      : Std fs/path, `super::types`, `CheckReport`, `RuleSet` & `DIAG_TRCK_DISC_*`.| || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Leaf Pins     : `TRACK_DISCOVERY_REV = 5` & `TRACK_DISCOVERY_BATON_BIT = 0x02`.            | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Proof PODs    : 12B `TrackDiscoveryFlightCard` & 16B `TrackDiscoveryProofSheet`.           | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Model & Gate  : Tri-Audience mental model + verified `@intake_posture` into Block 3.       | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module-Level Multi-Line Rustdoc Header | Z=0 THRESHOLD ]-----------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Documents Rung-8 Leaf `0x02` (`auditors::track::discovery`) lexical tree walkers and readers.       | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps filesystem traversal deterministic across OSes and strictly apart from pairing and compilers. | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed `/*! ... */` docstring window (`<= 96` cols) verified clean under `cargo doc -D warnings`.   | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Rung-8 Track Discovery Rustdoc & Covered DAR Codes ] - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Rung-8 Track directory discovery and deterministic item reader leaf
 * (`auditors::track::discovery`, leaf baton `0x02`).
 *
 * # Purpose
 * Walks Track directories lexically while skipping VCS and build caches (`.git`, `target`,
 * `.aliases`), deduplicates overlapping roots, and safely reads Track artifacts into memory.
 *
 * # Diagnostic & DAR Codes
 * - `[E-TRCK-0201 | Tryte5 248/0xF8 TrapBus]`: Failed to read Track file or manifest on disk.
 * - `[E-TRCK-0202 | Tryte5 255/0xFF NullSentinel]`: Traversal or disallowed scan root.
 * - `[E-TRCK-0203 | Tryte5 251/0xFB TrapParityCrc]`: Lexical sort or deduplication drift.
 * - `[E-TRCK-0204 | Tryte5 243/0xF3 Halt]`: `track::discovery` static or self-audit halt.
 */                                                                                                                  // | || [O.1] MOD_DOCE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-Dep Downward Import Firewall | Z=0 FIREWALL ]-----------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Imports std path/fs/BTreeSet, `super::types` classifiers, `CheckReport`, `RuleSet` & DAR presets.   | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves backward-compatible `discovery::is_track_root_manifest` & `is_skipped_scan_dir` paths.    | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Named imports + curated `pub use super::types::*` confined strictly to `O.2.1`.                     | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library, Track Types & DAR Bindings ([MIN/REQ]) ]----------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Std, `super::types` Re-Exports & `DIAG_TRCK_DISC_0201..0204` ] - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::collections::BTreeSet;                                                                                      // | || [O.2] USE_SET   ||
use std::fs;                                                                                                         // | || [O.2] USE_FS    ||
use std::path::{Path, PathBuf};                                                                                      // | || [O.2] USE_PATH  ||
pub use super::types::{is_skipped_scan_dir, is_track_root_manifest};                                                 // | || [O.2] RE_TY0    ||
use super::types::{TRACK_TYPES_SEALED, TrackLeafStatus};                                                             // | || [O.2] USE_TY    ||
use crate::core::CheckReport;                                                                                        // | || [O.2] USE_CORE  ||
pub use crate::error::{                                                                                              // | || [O.2] RE_ER0    ||
    DIAG_TRCK_DISC_IO_READ_FAIL, DIAG_TRCK_DISC_ORDER_OR_DEDUP, DIAG_TRCK_DISC_SELF_AUDIT_HALT,                      // | || [O.2] RE_ER1    ||
    DIAG_TRCK_DISC_TRAVERSAL_OR_SKIP,                                                                                // | || [O.2] RE_ER2    ||
};                                                                                                                   // | || [O.2] RE_ERE    ||
use crate::rules::RuleSet;                                                                                         // ==| || [O.2] USE_RULE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Leaf Revision & Baton Bitmask Pins | Z=0 PINS ]----------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks `TRACK_DISCOVERY_REV = 5` and intra-folder leaf baton bit `0x02`.                             | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Coordinates Leaf `0x02` cleanly inside `auditors::track`'s 5-leaf `0x1F` convergence mask.          | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Compile-time `pub const` pins verified statically in Block 4 `A.1`.                                 | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Discovery Revision & Baton Bit ([MIN/REQ]) ]------------------------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Immutable Discovery Leaf Constants ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/**
 * Interface revision pin for `auditors::track::discovery` (`Rev 5`).
 *
 * # Value & Invariants
 * - Fixed at `5u32`; asserted at compile time in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-TRCK-0204 | Tryte5 243/0xF3 Halt]`: Revision drift halts baton release.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const TRACK_DISCOVERY_REV: u32 = 5;                                                                            // ==| || [PIN] REV=5     ||
/**
 * Intra-folder child baton bit owned by `auditors::track::discovery` (`0x02`).
 *
 * # Value & Invariants
 * - Fixed at `0x02u32`; bitwise-disjoint from sibling `track/` leaves (`0x01`, `0x04..0x10`).
 *
 * # Diagnostic & DAR Codes
 * - `[W-TRCK-0603 | Tryte5 245/0xF5 Await]`: Missing bit yields partial hub mask.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const TRACK_DISCOVERY_BATON_BIT: u32 = 0x02;                                                                   // ==| || [PIN] BIT=02    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: 12B Flight Card & 16B Proof Sheet C-ABI PODs | Z=0 ONTOLOGY ]------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines 12B `TrackDiscoveryFlightCard` and 16B `TrackDiscoveryProofSheet` stack PODs.               | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Reports Leaf `0x02` readiness and DAR fault localization without heap allocation.                   | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` zero-padding PODs pinned statically to `12` and `16` bytes in Block 4 `A.1`.           | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Discovery Flight Card & Proof Sheet PODs ([STD]) ]------------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: 12B FlightCard & 16B ProofSheet ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD emitted by `track::discovery` `C.1`.
 *
 * # Fields
 * - `rev`, `baton_mask`: interface Rev 5 pin and earned Leaf `0x02` baton (`0` on fault).
 * - `macro_cpi`, `micro_si`, `dar_code`: Double-Rail state and numeric DAR fault ID.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]` POD (`12` bytes, alignment `4`), pinned statically in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `dar_code == 0` clean; `201..=204` maps `[E-TRCK-0201..0204]`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct TrackDiscoveryFlightCard {                                                                                // | || [O.4] FC_DEF    ||
    /** Interface revision stamped at preflight (`TRACK_DISCOVERY_REV == 5`). */                                     // | || [O.4] FC_F1     ||
    pub rev: u32,                                                                                                    // | || [POD] REV       ||
    /** Earned leaf baton bit (`0x02` when clear, `0x00` on fault). */                                               // | || [O.4] FC_F2     ||
    pub baton_mask: u32,                                                                                             // | || [POD] BATON     ||
    /** Macro CPI- rail ground clarity (`+1` clear, `-2` tripwire). */                                               // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /** Micro -SI rail leaf verdict (`+1`, `0`, `-1`, `-2`). */                                                      // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /** Numeric DAR fault indicator (`0` clean, `201..=204` on fault). */                                            // | || [O.4] FC_F5     ||
    pub dar_code: u16,                                                                                               // | || [POD] DAR       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized by `track::discovery` `A.5`.
 *
 * # Fields
 * - `earned_baton`, `criteria_mask`, `escalation_code`: O(1) baton relay & DAR escalation slot.
 * - `sec1_verify..sec4_emerge`, `validity`, `soundness`, `t4_verdict`, `reserved`: proof lattice.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]` POD (`16` bytes, alignment `4`), pinned statically in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - Stamps `escalation_code = 204` (`[E-TRCK-0204 | Tryte5 243/0xF3 Halt]`) on audit trip.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct TrackDiscoveryProofSheet {                                                                                // | || [O.4] PS_DEF    ||
    /** Earned Leaf `0x02` baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`). */                         // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across `A.1..A.4` (`0x000F` when all 4 sections hold). */                                 // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else DAR subcode (`201..=204`). */                                                          // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 (`A.1` static calipers) T4 verdict (`+1` or `-2`). */                                              // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 (`A.2` self-audit probe) T4 verdict (`+1` or `-2`). */                                             // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 (`A.3` triad gate) T4 verdict (`+1`, `0`, `-1`, `-2`). */                                          // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /** Section 4 (`A.4` emergent readiness) T4 verdict (`+1`, `0`, `-1`, `-2`). */                                  // | || [O.4] PS_F7     ||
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
// ||   : For Everyday Builders: Prepares clean folder walking rules before scanning any Track directory on disk.       : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Re-exports `is_track_root_manifest`/`is_skipped_scan_dir`, locks Rev 5 & `0x02`, : || [O.5] INTERMED  ||
// ||   :   and defines 12B/16B PODs ahead of Block 3 `collect_files_by_*`, `dedup_sorted` & `read_track_item`.         : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-8 Leaf `0x02` gated on `TRACK_TYPES_SEALED == 1` with zero glob    : || [O.5] ENGINE    ||
// ||   :   imports and coded DAR presets `DIAG_TRCK_DISC_0201..0204`.                                                  : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | repr_c=true | zero_unsafe=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Lexical Tree Walkers & Track Reader      | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Chambers: [B.0] Map | B.1 Recursive Collectors | B.2 Safe Reader, Dedup & T4 Gate | B.3 WHY & Contract      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Body Index & Discovery Map (class=rust_body.lib | B.1..B.2 -> B.3 | BODY --> AUDIT) | Z=0 INDEX ]------+ || [REQ] B.0 INDEX ||
// || | - [B.1] [Square]   [MIN/REQ] Tree Collectors  : `collect_files_by_ext` & `collect_files_by_name` sorted walkers.| || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Read/Dedup/Gate  : `read_track_item_with_rules`, `dedup_sorted` & T4 status gate.  | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Tri-Aud WHY/Gate : Deterministic traversal boundary + `@body_contract` handoff.    | || [B.0] ITEM_3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Deterministic Recursive Extension & Basename Collectors | Z=0 WALK ]--------------------------+ || [B.1] WALK      ||
// || | DOC: WHAT - Walks Track subtrees lexically, collecting files by extension or exact basename without caches.     | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates OS filesystem ordering nondeterminism and never descends into `.git`, `target`, etc.     | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Sorts each `read_dir` level before recursing; missing optional dirs return calmly without panic.    | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `collect_files_by_ext` & `collect_files_by_name` ([MIN/REQ]) ]------------------------------------- | || [B.1.1] WALKERS ||
// || | - - [ Group B.1.1.a: Lexical Recursive Track File Collectors ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Recursively collects files ending with `ext` (without leading `.`) in lexical path order.
 *
 * # Arguments
 * - `dir`: Root directory to traverse; missing or unreadable paths return silently.
 * - `ext`: Target extension without a leading dot (for example `"rs"`, `"h"`, `"toml"`).
 * - `out`: Accumulator vector receiving matched [`PathBuf`] entries in deterministic order.
 *
 * # Returns
 * Unit `()`; matched paths are appended lexically onto `out`.
 *
 * # Panics & Invariants
 * Never panics; skips `.git`, `target`, and `.aliases` via [`is_skipped_scan_dir`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-TRCK-0202 | Tryte5 255/0xFF NullSentinel]`: Unreadable optional roots degrade safely.
 */                                                                                                                  // | || [B.1] DOC_EXT   ||
pub fn collect_files_by_ext(dir: &Path, ext: &str, out: &mut Vec<PathBuf>) {                                         // | || [B.1] FN_EXT    ||
    let Ok(entries) = fs::read_dir(dir) else { return; };                                                            // | || [B.1] EXT_RD    ||
    let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();                                     // | || [B.1] EXT_COL   ||
    paths.sort();                                                                                                    // | || [B.1] EXT_SRT   ||
    for p in paths {                                                                                                 // | || [B.1] EXT_LP    ||
        if p.is_dir() {                                                                                              // | || [B.1] EXT_DIR   ||
            if !is_skipped_scan_dir(&p) {                                                                            // | || [B.1] EXT_SKP   ||
                collect_files_by_ext(&p, ext, out);                                                                  // | || [B.1] EXT_REC   ||
            }                                                                                                        // | || [B.1] EXT_SKPE  ||
        } else if p.extension().and_then(|e| e.to_str()) == Some(ext) {                                              // | || [B.1] EXT_MCH   ||
            out.push(p);                                                                                             // | || [B.1] EXT_PSH   ||
        }                                                                                                            // | || [B.1] EXT_IRE   ||
    }                                                                                                                // | || [B.1] EXT_LPE   ||
}                                                                                                                    // | || [B.1] FN_EXTE   ||
/**
 * Recursively collects files whose exact basename matches `target_name` in lexical order.
 *
 * # Arguments
 * - `dir`: Root directory to traverse; missing or unreadable paths return silently.
 * - `target_name`: Exact filename to match (for example `"go.mod"` or `"CMakeLists.txt"`).
 * - `out`: Accumulator vector receiving matched [`PathBuf`] entries in deterministic order.
 *
 * # Returns
 * Unit `()`; matched paths are appended lexically onto `out`.
 *
 * # Panics & Invariants
 * Never panics; skips `.git`, `target`, and `.aliases` via [`is_skipped_scan_dir`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-TRCK-0202 | Tryte5 255/0xFF NullSentinel]`: Unreadable optional roots degrade safely.
 */                                                                                                                  // | || [B.1] DOC_NAM   ||
pub fn collect_files_by_name(dir: &Path, target_name: &str, out: &mut Vec<PathBuf>) {                                // | || [B.1] FN_NAM    ||
    let Ok(entries) = fs::read_dir(dir) else { return; };                                                            // | || [B.1] NAM_RD    ||
    let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();                                     // | || [B.1] NAM_COL   ||
    paths.sort();                                                                                                    // | || [B.1] NAM_SRT   ||
    for p in paths {                                                                                                 // | || [B.1] NAM_LP    ||
        if p.is_dir() {                                                                                              // | || [B.1] NAM_DIR   ||
            if !is_skipped_scan_dir(&p) {                                                                            // | || [B.1] NAM_SKP   ||
                collect_files_by_name(&p, target_name, out);                                                         // | || [B.1] NAM_REC   ||
            }                                                                                                        // | || [B.1] NAM_SKPE  ||
        } else if p.file_name().and_then(|n| n.to_str()) == Some(target_name) {                                      // | || [B.1] NAM_MCH   ||
            out.push(p);                                                                                             // | || [B.1] NAM_PSH   ||
        }                                                                                                            // | || [B.1] NAM_IRE   ||
    }                                                                                                                // | || [B.1] NAM_LPE   ||
}                                                                                                                    // | || [B.1] FN_NAME   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Safe Track Item Reader, Lexical Dedup & Leaf T4 Evaluator | Z=0 GATE ]----------------------+ || [B.2] GATE      ||
// || | DOC: WHAT - Reads Track artifacts with coded DAR I/O errors, deduplicates path lists & grades Leaf `0x02`.      | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Prevents duplicate audits across overlapping roots and routes read errors onto `E-TRCK-0201`.       | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - `fs::read` + `push_coded_error`, `BTreeSet` dedup-sort, and pure `const fn` T4 status check.        | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `read_track_item_with_rules`, `dedup_sorted` & `eval_track_discovery_status` ([MIN/REQ]) ]--------- | || [B.2.1] READER  ||
// || | - - [ Group B.2.1.a: Safe Coded Item Reader, BTreeSet Dedup & Pure T4 Evaluator ] - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * Reads `path` bytes, invokes `audit_fn`, and appends `(path, bytes)` into `collected_docs`.
 *
 * # Arguments
 * - `path`: Target Track file path on disk.
 * - `rules`: Effective [`RuleSet`] governing the target Track.
 * - `collected_docs`: Shared Track-wide document buffer feeding Scripture uniqueness checks.
 * - `report`: Mutable [`CheckReport`] recording language audit findings or I/O errors.
 * - `audit_fn`: Language-specific auditor callback executed on the loaded bytes.
 *
 * # Returns
 * Unit `()`; emits `[E-TRCK-0201]` onto `report` if `fs::read` fails.
 *
 * # Panics & Invariants
 * Never panics; failed reads record coded diagnostics without poisoning `collected_docs`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-TRCK-0201 | Tryte5 248/0xF8 TrapBus]`: Emitted via `push_coded_error` on read error.
 */                                                                                                                  // | || [B.2] DOC_RDI   ||
pub fn read_track_item_with_rules(                                                                                   // | || [B.2] FN_RDI0   ||
    path: &Path, rules: &RuleSet, collected_docs: &mut Vec<(PathBuf, Vec<u8>)>,                                      // | || [B.2] FN_RDI1   ||
    report: &mut CheckReport,                                                                                        // | || [B.2] FN_RDI2   ||
    audit_fn: impl FnOnce(&Path, &[u8], &RuleSet, &mut CheckReport),                                                 // | || [B.2] FN_RDI3   ||
) {                                                                                                                  // | || [B.2] FN_RDI    ||
    match fs::read(path) {                                                                                           // | || [B.2] RDI_M0    ||
        Ok(bytes) => {                                                                                               // | || [B.2] RDI_OK    ||
            audit_fn(path, &bytes, rules, report);                                                                   // | || [B.2] RDI_AUD   ||
            collected_docs.push((path.to_path_buf(), bytes));                                                        // | || [B.2] RDI_PSH   ||
        }                                                                                                            // | || [B.2] RDI_OKE   ||
        Err(e) => report.push_coded_error(                                                                           // | || [B.2] RDI_ERR0  ||
            path, None, DIAG_TRCK_DISC_IO_READ_FAIL,                                                                 // | || [B.2] RDI_ERR1  ||
            format!("Failed to read Track item: {e}"),                                                               // | || [B.2] RDI_ERR2  ||
        ),                                                                                                           // | || [B.2] RDI_ERRE  ||
    }                                                                                                                // | || [B.2] RDI_ME    ||
}                                                                                                                    // | || [B.2] FN_RDIE   ||
/**
 * Deduplicates and sorts collected [`PathBuf`] entries lexically in place across overlapping roots.
 *
 * # Arguments
 * - `paths`: Mutable path list possibly containing duplicates or unsorted entries.
 *
 * # Returns
 * Unit `()`; `paths` is replaced with strictly sorted, pairwise-unique entries.
 *
 * # Panics & Invariants
 * Never panics; deterministic `BTreeSet` canonicalization.
 *
 * # Diagnostic & DAR Codes
 * - `[E-TRCK-0203 | Tryte5 251/0xFB TrapParityCrc]`: Verified inside `discovery_self_audit()`.
 */                                                                                                                  // | || [B.2] DOC_DD    ||
pub fn dedup_sorted(paths: &mut Vec<PathBuf>) {                                                                      // | || [B.2] FN_DD     ||
    let unique: BTreeSet<PathBuf> = paths.drain(..).collect();                                                       // | || [B.2] DD_SET    ||
    paths.extend(unique);                                                                                          // ==| || [B.2] DD_EXT    ||
}                                                                                                                    // | || [B.2] FN_DDE    ||
/**
 * Evaluates [`TrackLeafStatus`] for `auditors::track::discovery` from revision and check flags.
 *
 * # Arguments
 * - `rev`: Observed leaf interface revision (expected `TRACK_DISCOVERY_REV == 5`).
 * - `predicates_ok`: `true` when manifest and skip-dir classification holds.
 * - `dedup_ok`: `true` when `dedup_sorted` preserves strict lexical uniqueness.
 *
 * # Returns
 * - [`TrackLeafStatus::Halt`] (`-2`) if `TRACK_TYPES_SEALED != 1` or `rev != 5`.
 * - [`TrackLeafStatus::Rollback`] (`-1`) if either `predicates_ok` or `dedup_ok` is `false`.
 * - [`TrackLeafStatus::Proceed`] (`+1`) when all invariants pass cleanly.
 *
 * # Panics & Invariants
 * Pure `const fn` with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-TRCK-0204]`: Halt; `[E-TRCK-0203]`: Lexical ordering or predicate drift rollback.
 */                                                                                                                  // | || [B.2] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.2] MU_EV     ||
pub const fn eval_track_discovery_status(                                                                            // | || [B.2] FN_EV0    ||
    rev: u32, predicates_ok: bool, dedup_ok: bool,                                                                   // | || [B.2] FN_EV1    ||
) -> TrackLeafStatus {                                                                                               // | || [B.2] FN_EV     ||
    if TRACK_TYPES_SEALED != 1 || rev != TRACK_DISCOVERY_REV {                                                       // | || [B.2] EV_C1     ||
        TrackLeafStatus::Halt                                                                                        // | || [B.2] EV_H      ||
    } else if !predicates_ok || !dedup_ok {                                                                          // | || [B.2] EV_C2     ||
        TrackLeafStatus::Rollback                                                                                    // | || [B.2] EV_R      ||
    } else {                                                                                                         // | || [B.2] EV_C3     ||
        TrackLeafStatus::Proceed                                                                                   // ==| || [B.2] EV_P      ||
    }                                                                                                                // | || [B.2] EV_END    ||
}                                                                                                                    // | || [B.2] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||   + - [ B.3: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.3] CONTRACT  ||
// ||   : For Everyday Builders: Walks Track directories cleanly in sorted order while skipping build caches safely.    : || [B.3] HUMAN     ||
// ||   : For Intermediate Developers: Implements `collect_files_by_ext`, `collect_files_by_name`, `dedup_sorted`,      : || [B.3] INTERMED  ||
// ||   :   and coded `read_track_item_with_rules` beneath `auditors::track::sweep`.                                    : || [B.3] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-8 Leaf `0x02` `rust_body.lib` emitting `DIAG_TRCK_DISC_0201..0204`.: || [B.3] ENGINE    ||
// ||   : @body_contract class=rust_body.lib | zero_deps=true | zero_unsafe=true | sorted_walk=true | no_leak=true      : || [B.3] CONTR_1   ||
// ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=2                                : || [B.3] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.3] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT BLOCK | [V-SPACE] +1 VERITAS | BODY --> AUDIT | Track Discovery Calipers & Proof     | [Z:+1] AUDIT  || [Z:+1] AUDIT    ||
// || Level 2 Proofs: [A.0] Index | [A.1] VERIFY | [A.2] VALIDATE | [A.3] ASSERT | [A.4] EMERGE | [A.5] PROOF | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: AUDIT INDEX (class=rust_audit.lib | 4x4 Fractal DAR | BODY --> AUDIT) | Z=0 INDEX ]--------------------+ || [REQ] A.0 INDEX ||
// || | - [A.1] [VERIFY]   [MIN/REQ] Static Calipers  : 12B/16B PODs, Rev 5, bit `0x02`, Leaf `0x01` seal & DAR codes.  | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] [MIN/REQ] Self-Audit Probe : `discovery_self_audit()` preserving public entrypoint in O(1).  | || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   [STD]     DAR Table & Laws : Quad-state DAR mapping (`E-TRCK-0201..0204` -> Tryte5).         | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   [STD]     Inline 4-Sec Mod : `#[cfg(test)]` 4-section ontological tests (`Sec 1..Sec 4`).    | || [A.0] ITEM_4    ||
// || | - [A.5] [PROOF]    [STD]     16B Proof Sheet  : `track_discovery_proof_sheet()` synthesizing Leaf `0x02` baton. | || [A.0] ITEM_5    ||
// || | - [A.6] [WHY]      [MIN/REQ] Audit Contract   : Tri-Audience WHY + `@audit_contract`.                           | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Compile-Time ABI, Bitmask & Downward-Seal Calipers | Z=0 STATIC ]-----------------------------+ || [A.1] STATIC    ||
// || | DOC: WHAT - Pins 12B/16B POD layouts, Rev 5, bit `0x02`, `TRACK_TYPES_SEALED == 1` & `DIAG_TRCK_DISC_*`.        | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures Leaf `0x02` never drifts from `types` (`0x01`) or `track/mod.rs` (`0x1F`) expectations.     | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - `const _: () = assert!(...)` calipers paired with `pub const fn track_discovery_static_proof()`.    | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static POD, Pin, Seal & DAR Subcode Calipers ([MIN/REQ]) ]----------------------------------------- | || [A.1.1] CALIPER ||
// || | - - [ Group A.1.1.a: `size_of`/`align_of`, `0x02` Bit & `DIAG_TRCK_DISC_0201..0204` ] - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(core::mem::size_of::<TrackDiscoveryFlightCard>() == 12);                                       // | || [A.1] SZ_FC     ||
const _: () = assert!(core::mem::align_of::<TrackDiscoveryFlightCard>() == 4);                                       // | || [A.1] AL_FC     ||
const _: () = assert!(core::mem::size_of::<TrackDiscoveryProofSheet>() == 16);                                       // | || [A.1] SZ_PS     ||
const _: () = assert!(core::mem::align_of::<TrackDiscoveryProofSheet>() == 4);                                       // | || [A.1] AL_PS     ||
const _: () = assert!(TRACK_DISCOVERY_REV == 5 && TRACK_DISCOVERY_BATON_BIT == 0x02);                                // | || [A.1] PIN_REV   ||
const _: () = assert!(TRACK_TYPES_SEALED == 1);                                                                      // | || [A.1] PIN_DN    ||
const _: () = assert!(                                                                                               // | || [A.1] PIN_D0    ||
    DIAG_TRCK_DISC_IO_READ_FAIL.subcode == 201 && DIAG_TRCK_DISC_TRAVERSAL_OR_SKIP.subcode == 202                    // | || [A.1] PIN_D1    ||
        && DIAG_TRCK_DISC_ORDER_OR_DEDUP.subcode == 203                                                              // | || [A.1] PIN_D2    ||
        && DIAG_TRCK_DISC_SELF_AUDIT_HALT.subcode == 204                                                             // | || [A.1] PIN_D3    ||
);                                                                                                                   // | || [A.1] PIN_DE    ||
/**
 * Compile-time `const` proof certifying `track::discovery` POD layouts, bit `0x02`, and seals.
 *
 * # Arguments
 * None (evaluates compile-time ABI, revision, baton bit, and downward seal constants).
 *
 * # Returns
 * `true` when every Leaf `0x02` static caliper holds, else `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-TRCK-0204 | Tryte5 243/0xF3 Halt]`: Failure withholds Leaf `0x02` baton.
 */                                                                                                                  // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn track_discovery_static_proof() -> bool {                                                                // | || [A.1] FN_SP     ||
    core::mem::size_of::<TrackDiscoveryFlightCard>() == 12                                                           // | || [A.1] SP_FC     ||
        && core::mem::size_of::<TrackDiscoveryProofSheet>() == 16                                                    // | || [A.1] SP_PS     ||
        && TRACK_DISCOVERY_REV == 5                                                                                  // | || [A.1] SP_REV    ||
        && TRACK_DISCOVERY_BATON_BIT == 0x02                                                                         // | || [A.1] SP_BIT    ||
        && TRACK_TYPES_SEALED == 1                                                                                 // ==| || [A.1] SP_DN     ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Non-Destructive O(1) Track Discovery Self-Audit Probe | Z=0 VALIDATE ]----------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies manifest/skip predicates and `dedup_sorted` determinism for `auditors::track::discovery`.  | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves public `discovery_self_audit()` entrypoint invoked by `lib.rs` and `track/mod.rs`.        | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Zero-disk-I/O check returning `Ok(())` or coded DAR tag (`"E-TRCK-0204"` / `"E-TRCK-0203"`).        | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: `discovery_self_audit` Runtime Probe ([MIN/REQ]) ]------------------------------------------------- | || [A.2.1] SELF    ||
// || | - - [ Group A.2.1.a: `discovery_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Verifies root manifest classification, skip filters, and lexical `dedup_sorted` determinism.
 *
 * # Arguments
 * None (executes pure in-memory checks without touching disk).
 *
 * # Returns
 * `Ok(())` when manifest/skip predicates and lexical deduplication hold cleanly.
 *
 * # Errors
 * Returns `Err("E-TRCK-0204")` on caliper/predicate drift or `Err("E-TRCK-0203")` on dedup drift.
 *
 * # Panics & Invariants
 * Pure zero-I/O probe; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-TRCK-0203 | 0204]`: Lexical ordering or caliper regression.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn discovery_self_audit() -> Result<(), &'static str> {                                                          // | || [A.2] FN_SA     ||
    if !track_discovery_static_proof() { return Err("E-TRCK-0204"); }                                                // | || [A.2] SA_SP     ||
    if !is_track_root_manifest("track.toml")                                                                         // | || [A.2] SA_M1     ||
        || is_track_root_manifest("random.txt")                                                                      // | || [A.2] SA_M2     ||
        || !is_skipped_scan_dir(Path::new("target"))                                                                 // | || [A.2] SA_S1     ||
        || is_skipped_scan_dir(Path::new("include"))                                                                 // | || [A.2] SA_S2     ||
    {                                                                                                                // | || [A.2] SA_ME     ||
        return Err("E-TRCK-0204");                                                                                   // | || [A.2] SA_MERR   ||
    }                                                                                                                // | || [A.2] SA_MX     ||
    let mut paths = vec![PathBuf::from("z.rs"), PathBuf::from("a.rs"), PathBuf::from("z.rs")];                       // | || [A.2] SA_P0     ||
    dedup_sorted(&mut paths);                                                                                        // | || [A.2] SA_DD     ||
    if paths != vec![PathBuf::from("a.rs"), PathBuf::from("z.rs")] {                                                 // | || [A.2] SA_C0     ||
        return Err("E-TRCK-0203");                                                                                   // | || [A.2] SA_CERR   ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Track Discovery Triad Laws & DAR Fault Routing Table | Z=0 ASSERT ]---------------------------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Maps `TrackLeafStatus` verdicts onto `DIAG_TRCK_DISC_0201..0204` and Tryte5 sentinels.              | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Leaf `0x02` Proof Sheet and Block 5 projectors aligned to one DAR escalation table.           | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Static 4-row DAR table paired with `const fn track_discovery_dar_subcode`.                          | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: DAR Routing Matrix & Subcode Mapper ([STD]) ]------------------------------------------------------ | || [A.3.1] DAR_TBL ||
// || | - - [ Group A.3.1.a: `track_discovery_dar_subcode` & Four-Row DAR Matrix ] - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// || | +1:PROCEED -> 0 (CLEAR) | 0:AWAIT -> 202 (E-TRCK-0202) | -1:ROLLBACK -> 203 (E-TRCK-0203) | NULL -> 204         | || [A.3] DAR_MAP   ||
/**
 * Maps a [`TrackLeafStatus`] verdict onto its canonical Leaf `0x02` DAR escalation subcode.
 *
 * # Arguments
 * - `st`: Observed [`TrackLeafStatus`] verdict from [`eval_track_discovery_status`].
 *
 * # Returns
 * `0` (`Proceed`), `202` (`Await`), `203` (`Rollback`), or `204` (`Halt`).
 *
 * # Panics & Invariants
 * Pure total `const fn` over all 4 enum variants; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps directly onto `DIAG_TRCK_DISC_0202..0204`.
 */                                                                                                                  // | || [A.3] DOC_DC    ||
#[must_use]                                                                                                          // | || [A.3] MU_DC     ||
pub const fn track_discovery_dar_subcode(st: TrackLeafStatus) -> u16 {                                               // | || [A.3] FN_DC     ||
    match st {                                                                                                       // | || [A.3] DC_M0     ||
        TrackLeafStatus::Proceed => 0,                                                                               // | || [A.3] DC_P      ||
        TrackLeafStatus::Await => DIAG_TRCK_DISC_TRAVERSAL_OR_SKIP.subcode,                                          // | || [A.3] DC_A      ||
        TrackLeafStatus::Rollback => DIAG_TRCK_DISC_ORDER_OR_DEDUP.subcode,                                          // | || [A.3] DC_R      ||
        TrackLeafStatus::Halt => DIAG_TRCK_DISC_SELF_AUDIT_HALT.subcode,                                             // | || [A.3] DC_H      ||
    }                                                                                                              // ==| || [A.3] DC_ME     ||
}                                                                                                                    // | || [A.3] FN_DCE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Inline Four-Section Ontological Unit Tests | Z=0 TESTS ]--------------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Verifies Sec 1 sorted dedup, Sec 2 missing dir/read DAR error, Sec 3 ABI & Sec 4 baton release.     | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Certifies Leaf `0x02` filesystem walkers degrade calmly and emit `[E-TRCK-0201]` on read failure.   | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Four thin `#[test]` hooks (`Sec 1..Sec 4`) exercising walkers, reader, and 16B Proof Sheet.         | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: `#[cfg(test)] mod tests` Four-Section Suite ([STD]) ]---------------------------------------------- | || [A.4.1] TESTS   ||
// || | - - [ Group A.4.1.a: Sec 1 Pass, Sec 2 Faults, Sec 3 Calipers & Sec 4 Proof Emergence ] - - - - - - - - - - -   | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TST   ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW     ||
mod tests {                                                                                                          // | || [A.4] MOD_TST   ||
    use super::*;                                                                                                    // | || [A.4] USE_SUP   ||
    /**
     * Section 1 (Always Pass): Verifies `dedup_sorted` lexical canonicalization on duplicate paths.
     *
     * # Invariants
     * Duplicates collapse cleanly into strictly ascending path order.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] ATTR_T1   ||
    fn test_track_discovery_sec1_dedup_sorted() {                                                                    // | || [A.4] FN_T1     ||
        let mut p = vec![PathBuf::from("c.rs"), PathBuf::from("a.rs"), PathBuf::from("c.rs")];                       // | || [A.4] T1_1      ||
        dedup_sorted(&mut p);                                                                                        // | || [A.4] T1_2      ||
        assert_eq!(p, vec![PathBuf::from("a.rs"), PathBuf::from("c.rs")]);                                           // | || [A.4] T1_3      ||
    }                                                                                                                // | || [A.4] FN_T1E    ||
    /**
     * Section 2 (Never Fail): Verifies missing dirs degrade cleanly & missing files emit `0201`.
     *
     * # Invariants
     * `collect_files_by_ext` stays empty on absent dir; `read_track_item_with_rules` tags `0201`.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] ATTR_T2   ||
    fn test_track_discovery_sec2_missing_dir_and_read_error() {                                                      // | || [A.4] FN_T2     ||
        let missing = Path::new("/nonexistent_omnicheck_track_discovery_probe_dir");                                 // | || [A.4] T2_1      ||
        let mut out = Vec::new();                                                                                    // | || [A.4] T2_2      ||
        collect_files_by_ext(missing, "rs", &mut out);                                                               // | || [A.4] T2_3      ||
        collect_files_by_name(missing, "go.mod", &mut out);                                                          // | || [A.4] T2_4      ||
        assert!(out.is_empty());                                                                                     // | || [A.4] T2_5      ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T2_6      ||
        let mut docs = Vec::new();                                                                                   // | || [A.4] T2_7      ||
        let mut report = CheckReport::default();                                                                     // | || [A.4] T2_8      ||
        read_track_item_with_rules(missing, &rules, &mut docs, &mut report, |_, _, _, _| {});                        // | || [A.4] T2_9      ||
        assert_eq!(report.error_count(), 1);                                                                         // | || [A.4] T2_10     ||
        assert!(docs.is_empty());                                                                                    // | || [A.4] T2_11     ||
        assert_eq!(eval_track_discovery_status(4, true, true), TrackLeafStatus::Halt);                               // | || [A.4] T2_12     ||
        assert_eq!(eval_track_discovery_status(5, false, true), TrackLeafStatus::Rollback);                          // | || [A.4] T2_13     ||
    }                                                                                                                // | || [A.4] FN_T2E    ||
    /**
     * Section 3 (Invariants): Verifies static calipers, re-exports, and 12B/16B POD layouts.
     *
     * # Invariants
     * `track_discovery_static_proof()` holds; PODs remain `12` and `16` bytes.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] ATTR_T3   ||
    fn test_track_discovery_sec3_invariants_and_pod_sizes() {                                                        // | || [A.4] FN_T3     ||
        assert!(track_discovery_static_proof());                                                                     // | || [A.4] T3_1      ||
        assert_eq!(core::mem::size_of::<TrackDiscoveryFlightCard>(), 12);                                            // | || [A.4] T3_2      ||
        assert_eq!(core::mem::size_of::<TrackDiscoveryProofSheet>(), 16);                                            // | || [A.4] T3_3      ||
        assert_eq!(track_discovery_dar_subcode(TrackLeafStatus::Rollback), 203);                                     // | || [A.4] T3_4      ||
    }                                                                                                                // | || [A.4] FN_T3E    ||
    /**
     * Section 4 (Emergence): Verifies 1x Proof Sheet, Flight Card, and Leaf `0x02` baton commit.
     *
     * # Invariants
     * Proof Sheet earns `0x02`, `discovery_self_audit()` is `Ok`, and Commit Law releases `0x02`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] ATTR_T4   ||
    fn test_track_discovery_sec4_emergence_proof_and_commit() {                                                      // | || [A.4] FN_T4     ||
        assert!(discovery_self_audit().is_ok());                                                                     // | || [A.4] T4_1      ||
        let ps = track_discovery_proof_sheet();                                                                      // | || [A.4] T4_2      ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_3      ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_4      ||
        let card = track_discovery_flight_card();                                                                    // | || [A.4] T4_5      ||
        assert_eq!(commit_track_discovery_baton(&card), Ok(TRACK_DISCOVERY_BATON_BIT));                              // | || [A.4] T4_6      ||
    }                                                                                                                // | || [A.4] FN_T4E    ||
}                                                                                                                    // | || [A.4] MOD_TSTE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16-Byte C-ABI Proof Sheet Synthesizer | Z=0 PROOF ]---------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16-byte `TrackDiscoveryProofSheet` once (`1x`) packing Leaf `0x02` baton & verdicts.    | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Gives `track/mod.rs` and `C.1` Flight Card single-pass verification without re-running checks.      | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `A.1..A.3` once, computes `t4 = min(s1..s4)`, and releases `0x02 << 16` iff valid/sound.  | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: `track_discovery_proof_sheet` Synthesizer ([STD]) ]------------------------------------------------ | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: 16B `TrackDiscoveryProofSheet` Synthesis ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Synthesizes a 16-byte [`TrackDiscoveryProofSheet`] for Leaf `0x02` in a single pass (`1x`).
 *
 * # Arguments
 * None (evaluates static proof, `discovery_self_audit()`, and status gate once).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`TrackDiscoveryProofSheet`] with `earned_baton != 0` iff valid/sound.
 *
 * # Panics & Invariants
 * Pure zero-I/O single-pass synthesis; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Clean -> `escalation_code = 0`; fault -> `202..=204` (`DIAG_TRCK_DISC_*`).
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn track_discovery_proof_sheet() -> TrackDiscoveryProofSheet {                                                   // | || [A.5] FN_PS     ||
    let s1: i8 = if track_discovery_static_proof() { 1 } else { -2 };                                                // | || [A.5] PS_S1     ||
    let ok = discovery_self_audit().is_ok();                                                                         // | || [A.5] PS_OK     ||
    let s2: i8 = if ok { 1 } else { -2 };                                                                            // | || [A.5] PS_S2     ||
    let st = eval_track_discovery_status(TRACK_DISCOVERY_REV, ok, ok);                                               // | || [A.5] PS_ST     ||
    let s3: i8 = if s1 > 0 { st as i8 } else { -2 };                                                                 // | || [A.5] PS_S3     ||
    let s4: i8 = if s1 == 1 && s2 == 1 && TRACK_DISCOVERY_SEALED == 1 { s3 } else { -2 };                            // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let validity: i8 = if s1 == 1 && s2 == 1 { 1 } else { -2 };                                                      // | || [A.5] PS_VAL    ||
    let soundness: i8 = if t4 >= 1 { 1 } else if t4 == 0 { 0 } else { -1 };                                          // | || [A.5] PS_SND    ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if s1 >= 0 { mask |= 0x0001; }                                                                                   // | || [A.5] PS_M1     ||
    if s2 >= 0 { mask |= 0x0002; }                                                                                   // | || [A.5] PS_M2     ||
    if s3 >= 0 { mask |= 0x0004; }                                                                                   // | || [A.5] PS_M3     ||
    if s4 >= 0 { mask |= 0x0008; }                                                                                   // | || [A.5] PS_M4     ||
    let esc: u16 = if t4 >= 1 { 0 } else if t4 == 0 { 202 } else if t4 == -1 { 203 } else { 204 };                   // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 1 {                                                                   // | || [A.5] PS_E0     ||
        (TRACK_DISCOVERY_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                        // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    TrackDiscoveryProofSheet {                                                                                       // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RET    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms folder walking stays alphabetically sorted and skips temporary caches.        : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Certifies `discovery_self_audit()`, 12B/16B PODs & Leaf `0x02` baton cleanly.    : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O `rust_audit.lib` bench anchoring `auditors::track` Leaf `0x02`.: || [A.6] ENGINE    ||
// ||   : @audit_contract class=rust_audit.lib | domain=toolchain | verify=true | validate=true                         : || [A.6] CONTR_1   ||
// ||   : @audit_contract+ four_sections=true | proof_sheet=true | dar_table=true | no_leak=true | audience=tri         : || [A.6] CONTR_2   ||
// ||   : @audit_contract+ schema_tier=standard | subsections=5 | groups=5                                              : || [A.6] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | PLAY->PROJECT->RECORD->COMMIT->WITNESS) | Z=0 T4 PORT ]--------+ || [REQ] C.0 INDEX ||
// || | - [C.1] [PLAY]    Flight & Ready   : `track_discovery_flight_card`, `is_track_discovery_ready` & status.        | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] Leaf Projectors  : `project_track_discovery_{rail,diag_tag,tryte5}` zero-heap projectors.     | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  Identity & Seal  : `TRACK_DISCOVERY_MODULE_ID` & compile-time `TRACK_DISCOVERY_SEALED = 1`.   | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  Leaf 0x02 Gate   : `can_commit_track_discovery` & `commit_track_discovery_baton` (`0x02`).    | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] 4 Voices & 3rd   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live 1x Flight Card & Readiness Probes | Z=0 PLAY ]--------------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12B `TrackDiscoveryFlightCard` from `track_discovery_proof_sheet` once (`1x`).          | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives `sweep` and `track/mod.rs` zero-double-eval Leaf `0x02` readiness telemetry.                  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only 12B POD constructor plus boolean readiness and `"READY"` / `"UNAVAILABLE"` labels.       | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `track_discovery_flight_card`, `is_track_discovery_ready` & status ([MIN/REQ]) ]------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: 1x Leaf Flight Card & Readiness Probes ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes the 12-byte [`TrackDiscoveryFlightCard`] from [`track_discovery_proof_sheet`].
 *
 * # Arguments
 * None (evaluates [`track_discovery_proof_sheet`] once cleanly).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`TrackDiscoveryFlightCard`] carrying Rev 5, baton `0x02` & DAR.
 *
 * # Panics & Invariants
 * Pure zero-I/O single-pass synthesis; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Clean -> `dar_code = 0`; fault -> `201..=204` (`DIAG_TRCK_DISC_*`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn track_discovery_flight_card() -> TrackDiscoveryFlightCard {                                                   // | || [C.1] FN_FC     ||
    let ps = track_discovery_proof_sheet();                                                                          // | || [C.1] FC_PS     ||
    TrackDiscoveryFlightCard {                                                                                       // | || [C.1] FC_0      ||
        rev: TRACK_DISCOVERY_REV,                                                                                    // | || [C.1] FC_1      ||
        baton_mask: if ps.earned_baton != 0 { TRACK_DISCOVERY_BATON_BIT } else { 0 },                                // | || [C.1] FC_2      ||
        macro_cpi: if ps.validity > 0 { 1 } else { -2 },                                                             // | || [C.1] FC_3      ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_4      ||
        dar_code: ps.escalation_code,                                                                                // | || [C.1] FC_5      ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when Leaf `0x02` (`auditors::track::discovery`) earns its baton cleanly.
 *
 * # Arguments
 * None (evaluates [`track_discovery_proof_sheet`] once).
 *
 * # Returns
 * `true` when `earned_baton != 0`, else `false`.
 *
 * # Panics & Invariants
 * Pure zero-I/O readiness check; never panics.
 *
 * # Diagnostic & DAR Codes
 * Returns `false` whenever Leaf `0x02` self-audit or calipers trip (`E-TRCK-0203/0204`).
 */                                                                                                                  // | || [C.1] DOC_RD    ||
#[must_use]                                                                                                          // | || [C.1] MU_RD     ||
pub fn is_track_discovery_ready() -> bool { track_discovery_proof_sheet().earned_baton != 0 }                      // ==| || [C.1] FN_RD     ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for `auditors::track::discovery` telemetry.
 *
 * # Arguments
 * None (queries [`is_track_discovery_ready`]).
 *
 * # Returns
 * `"READY"` when Leaf `0x02` passes cleanly, else `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * Zero-allocation static label projection; never panics.
 *
 * # Diagnostic & DAR Codes
 * `"UNAVAILABLE"` signals Leaf `0x02` baton is withheld (`E-TRCK-0201..0204`).
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn track_discovery_status() -> &'static str {                                                                    // | || [C.1] FN_STS    ||
    if is_track_discovery_ready() { "READY" } else { "UNAVAILABLE" }                                               // ==| || [C.1] STS_RET   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Zero-Heap Double-Rail, DAR Tag & Tryte5 Projectors | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `TrackDiscoveryFlightCard` onto Double-Rail label, DAR tag & Tryte5 sentinel byte.         | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets callers inspect Leaf `0x02` outcome in O(1) without heap allocation.                           | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors reverse-walk `Closing <-- Audit` grounded on `crate::error::Tryte5Trunk`.          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail, DAR Tag & Tryte5 Projectors ([STD]) ]------------------------------------------------- | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: `project_track_discovery_{rail,diag_tag,tryte5}` ] - - - - - - - - - - - - - - - - - - -   | || [GRP] C.2.1.a   ||
/**
 * Projects [`TrackDiscoveryFlightCard`] onto its CPI-/SI Double-Rail status label.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`TrackDiscoveryFlightCard`].
 *
 * # Returns
 * `"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"THROW:ROLLBACK"`, or `"TRIPWIRE:HALT"`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps `-2` -> `E-TRCK-0204`, `-1` -> `E-TRCK-0203`, `0` -> `E-TRCK-0202`, `+1` -> `CLEAR`.
 */                                                                                                                  // | || [C.2] DOC_RL    ||
#[must_use]                                                                                                          // | || [C.2] MU_RL     ||
pub const fn project_track_discovery_rail(card: &TrackDiscoveryFlightCard) -> &'static str {                         // | || [C.2] FN_RL     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { "TRIPWIRE:HALT" }                                                // | || [C.2] RL_H      ||
    else if card.micro_si == -1 { "THROW:ROLLBACK" }                                                                 // | || [C.2] RL_R      ||
    else if card.micro_si == 0 { "CLEAR:AWAIT" }                                                                     // | || [C.2] RL_A      ||
    else { "CLEAR:PROCEED" }                                                                                       // ==| || [C.2] RL_P      ||
}                                                                                                                    // | || [C.2] FN_RLE    ||
/**
 * Maps [`TrackDiscoveryFlightCard`] onto its canonical static DAR diagnostic tag string.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`TrackDiscoveryFlightCard`].
 *
 * # Returns
 * `"E-TRCK-0204"`, `"E-TRCK-0203"`, `"E-TRCK-0202"`, or `"CLEAR"`.
 *
 * # Panics & Invariants
 * Pure `const fn` with zero allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps directly onto `DIAG_TRCK_DISC_0202..0204`.
 */                                                                                                                  // | || [C.2] DOC_TAG   ||
#[must_use]                                                                                                          // | || [C.2] MU_TAG    ||
pub const fn project_track_discovery_diag_tag(card: &TrackDiscoveryFlightCard) -> &'static str {                     // | || [C.2] FN_TAG    ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 || card.rev != TRACK_DISCOVERY_REV {                               // | || [C.2] TAG_H0    ||
        "E-TRCK-0204"                                                                                                // | || [C.2] TAG_H1    ||
    } else if card.micro_si == -1 || card.baton_mask == 0 {                                                          // | || [C.2] TAG_R0    ||
        "E-TRCK-0203"                                                                                                // | || [C.2] TAG_R1    ||
    } else if card.micro_si == 0 {                                                                                   // | || [C.2] TAG_A0    ||
        "E-TRCK-0202"                                                                                                // | || [C.2] TAG_A1    ||
    } else {                                                                                                         // | || [C.2] TAG_P0    ||
        "CLEAR"                                                                                                      // | || [C.2] TAG_P1    ||
    }                                                                                                              // ==| || [C.2] TAG_END   ||
}                                                                                                                    // | || [C.2] FN_TAGE   ||
/**
 * Projects [`TrackDiscoveryFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`TrackDiscoveryFlightCard`].
 *
 * # Returns
 * `246` (`Proceed`), `245` (`Await`), `244` (`Rollback`), or `243` (`Halt`).
 *
 * # Panics & Invariants
 * Pure `const fn` grounded on `crate::error::Tryte5Trunk::as_u8`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps directly onto Track 0 Tryte5 sentinels (`243/0xF3` through `246/0xF6`).
 */                                                                                                                  // | || [C.2] DOC_T5    ||
#[must_use]                                                                                                          // | || [C.2] MU_T5     ||
pub const fn project_track_discovery_tryte5(card: &TrackDiscoveryFlightCard) -> u8 {                                 // | || [C.2] FN_T5     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { crate::error::Tryte5Trunk::Halt.as_u8() }                        // | || [C.2] T5_H      ||
    else if card.micro_si == -1 { crate::error::Tryte5Trunk::Rollback.as_u8() }                                      // | || [C.2] T5_R      ||
    else if card.micro_si == 0 { crate::error::Tryte5Trunk::Await.as_u8() }                                          // | || [C.2] T5_A      ||
    else { crate::error::Tryte5Trunk::Proceed.as_u8() }                                                            // ==| || [C.2] T5_P      ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Leaf Identity & Compile-Time Joint Baton | Z=0 RECORD ]-----------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Seals `TRACK_DISCOVERY_MODULE_ID` and `TRACK_DISCOVERY_SEALED = 1` for `sweep` & `track/mod.rs`.    | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives `sweep` and `track/mod.rs` O(1) compile-time proof of Leaf `0x02` closure.                    | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Exports `TRACK_DISCOVERY_MODULE_ID` matching Block 1 `@id` alongside `TRACK_DISCOVERY_SEALED = 1`.  | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity & Compile-Time Seal ([MIN/REQ]) ]-------------------------------------------------- | || [C.3.1] BATON   ||
// || | - - [ Group C.3.1.a: `TRACK_DISCOVERY_MODULE_ID` & `TRACK_DISCOVERY_SEALED` ] - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated module identity for `auditors::track::discovery`.
 *
 * # Value & Invariants
 * Matches Block 1 `@id` verbatim; registered at slot `1` of `track::TRACK_SUBMODULES`.
 *
 * # Diagnostic & DAR Codes
 * Empty identity trips `[E-TRCK-0604 | Tryte5 251/0xFB TrapParityCrc]`.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const TRACK_DISCOVERY_MODULE_ID: &str =                                                                          // | || [C.3] ID_0      ||
    "omnicode.track7.validator.omnicheck.auditors.track.discovery";                                                // ==| || [C.3] SEAL_ID   ||
/**
 * Earned compile-time joint baton certifying `track::discovery` Leaf `0x02` closure (`1`).
 *
 * # Value & Invariants
 * Fixed at `1`; asserted statically by `sweep` and `track/mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * Any non-`1` drift halts downstream compile-time assertions (`E-TRCK-0204`).
 */                                                                                                                  // | || [C.3] DOC_SL    ||
pub const TRACK_DISCOVERY_SEALED: u32 = 1;                                                                         // ==| || [PIN] SEALED=1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Leaf 0x02 Commit Law Gate | Z=0 COMMIT ]-----------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Releases `TRACK_DISCOVERY_BATON_BIT` (`0x02`) strictly when `card` clears Commit Law invariants.    | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses Leaf `0x02` promotion on any revision, rail, or DAR fault.                                  | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_track_discovery` pure predicate gating `commit_track_discovery_baton`.                  | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Release ([MIN/REQ]) ]------------------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: `can_commit_track_discovery` & `commit_track_discovery_baton` ] - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release Leaf `0x02` baton.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`TrackDiscoveryFlightCard`].
 *
 * # Returns
 * `true` strictly when `TRACK_DISCOVERY_SEALED == 1`, `rev == 5`, `baton_mask == 0x02`,
 * `macro_cpi > 0`, `micro_si == +1`, and `dar_code == 0`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal routes onto `project_track_discovery_diag_tag(card)`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_track_discovery(card: &TrackDiscoveryFlightCard) -> bool {                                   // | || [C.4] FN_CAN    ||
    TRACK_DISCOVERY_SEALED == 1                                                                                      // | || [C.4] CAN_1     ||
        && !TRACK_DISCOVERY_MODULE_ID.is_empty()                                                                     // | || [C.4] CAN_2     ||
        && card.rev == TRACK_DISCOVERY_REV                                                                           // | || [C.4] CAN_3     ||
        && card.baton_mask == TRACK_DISCOVERY_BATON_BIT                                                              // | || [C.4] CAN_4     ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_5     ||
        && card.micro_si == (TrackLeafStatus::Proceed as i8)                                                         // | || [C.4] CAN_6     ||
        && card.dar_code == 0                                                                                      // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_track_discovery`] before releasing Leaf `0x02` baton bit.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`TrackDiscoveryFlightCard`] seeking baton release.
 *
 * # Returns
 * `Ok(TRACK_DISCOVERY_BATON_BIT)` (`0x02`) when Commit Law clears cleanly.
 *
 * # Errors
 * Returns `Err("E-TRCK-0204")`, `Err("E-TRCK-0203")`, or `Err("E-TRCK-0202")` on refusal.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal routes cleanly onto `DIAG_TRCK_DISC_*`.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_track_discovery_baton(                                                                           // | || [C.4] FN_CMT0   ||
    card: &TrackDiscoveryFlightCard,                                                                                 // | || [C.4] FN_CMT1   ||
) -> Result<u32, &'static str> {                                                                                     // | || [C.4] FN_CMT    ||
    if can_commit_track_discovery(card) { Ok(TRACK_DISCOVERY_BATON_BIT) }                                            // | || [C.4] CMT_OK    ||
    else { Err(project_track_discovery_diag_tag(card)) }                                                           // ==| || [C.4] CMT_ERR   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes lexical Track folder scanning so every file is visited in clean sorted order.   : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `TRACK_DISCOVERY_MODULE_ID`, `TRACK_DISCOVERY_SEALED = 1` & `0x02`.    : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-8 Leaf `0x02` closing port feeding `sweep` and `track/mod.rs`.     : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=rust_closing_port | t4_state=+1:PROCEED                  : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4 | double_rail=true | proof_bound=true | commit_mode=pass_on | no_leak=true  : || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ witness_states=4 | audience=tri | schema_tier=standard | third_key=true                    : || [C.5] CONTR_3   ||
// ||   : @closing_contract+ subsections=4 | groups=4                                                                   : || [C.5] CONTR_4   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Lexical directory walkers & coded reader earn Leaf `0x02` cleanly.         : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Absent optional subtree (`E-TRCK-0202`) returns empty calmly at `0:AWAIT`. : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Read or lexical sort fault (`E-TRCK-0201/0203`) isolates cleanly.          : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : ABI or downward seal drift (`E-TRCK-0204`) locks closed.                   : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Ezekiel 22:4 (open:WEB) [C86.87[0--+-]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "You have become guilty in your blood that you have shed, and are defiled in your idols which you have      : || [C.5] 3RD_TXT   ||
// ||   :    made; and you have caused your days to draw near, and are come even to your years: therefore have I made   : || [C.5] 3RD_TXT+  ||
// ||   :    you a reproach to the nations, and a mocking to all the countries."                                        : || [C.5] 3RD_TXT2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
