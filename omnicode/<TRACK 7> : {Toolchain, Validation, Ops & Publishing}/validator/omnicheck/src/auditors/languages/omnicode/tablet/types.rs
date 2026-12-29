// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7C .tablet Auditor Types Leaf      | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, std-only zero_deps chassis, seams & laws. | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Identity Ontology ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omnicheck/src/auditors/languages/omnicode/tablet/types.rs                              | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.languages.omnicode.tablet.types                     | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.omnicode.tablet                                    | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7C (`0x0008`) - Native `.tablet` Vault Geometry Types & DAR Constants (`0x01`)      | || [M.2] LAYER     ||
// || | @archetype     rust_lib | rust_auditor | std_only | zero_deps | zero_unsafe | tier_1_working                    | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_module ] | Option A 143+1 LF = 144 B | Rust 2024                           | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-27                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-27                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Rust Seams ([MIN/REQ]) ]------------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck` Wing 7C Native `.tablet` Capsule)             | || [M.4] SYSTEM    ||
// || | @role          Define `.tablet` Auditor Identity, Pillar Columns, Sample Builder & `DIAG_OMNI_TABLET_*` Codes   | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7C `.tablet` Types Leaf)                     | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(1) stack POD contracts & `16B` Proof Sheet across 100-col & 143-col `.tablet` vault steles     | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x01 (types) | IDEAL=Pillars [1,3,75,77,100] | MAX=Track 0 43-Pair Vaults   | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: tablet/mod.rs | below: Rungs 1..6 (`0x007F`) | out: tablet/scan.rs, tablet/verify.rs     | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Strict downward DAG over Rungs 1..6 (`0x007F`); zero external crates or shell AWK helpers.    | || [M.6] INVAR 2   ||
// || |                3. Pins `TABLET_AUDITOR_ID`, pillar coordinates, `TabletScanOutcome`, and `DIAG_OMNI_TABLET_*`.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 1 Chronicles 29:29                                                                             : || [Z:-1] KJV (0)  ||
// ||   :   "Now the acts of David the king, first and last, behold, they are written in the book of Samuel the seer,   : || [Z:-1] KJV_TXT  ||
// ||   :    and in the book of Nathan the prophet, and in the book of Gad the seer,"                                   : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Isaiah 54:11                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "You afflicted, tossed with storms, and not comforted, behold, I will set your stones in beautiful colors,  : || [Z:-1] WEB_TXT  ||
// ||   :    and lay your foundations with sapphires."                                                                  : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C46.15[--0+-]] (1 Chronicles 29:29) | [C77.23[--+0+]] (Isaiah 54:11) dual-witness anchor      : || [Z:-1] ANCHOR   ||
// ||   : @principle     Precise `.tablet` pillar constants set every engraved stone foundation flush and immovable     : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:1dd3c3f60e6e9a148cc46628:caf0d05be85d941f2e011db97323b53dafaafc0f2290eb53      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Lists the exact architectural measurements for engraved `.tablet` data cabinets --   : || [M.8] HUMAN     ||
// ||   :     outer walls, central pillar column, inner rooms, and passive W^X safety.                                  : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Centralizes `TABLET_AUDITOR_ID`, `TabletGeometryClass`, `TabletScanOutcome`,   : || [M.8] INTERMED  ||
// ||   :     and canonical roof/sample fixture builders shared cleanly between `tablet::scan` and `tablet::verify`.    : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Wing-7C `.tablet` types leaf (`0x01`) binding `DIAG_OMNI_TABLET_*`    : || [M.8] ENGINE    ||
// ||   :     (`0401..0404`), 12B FlightCard & 16B ProofSheet PODs strictly downward over Rungs `1..6` (`0x007F`).      : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, `.tablet` geometry taxonomy, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.: || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Native .tablet Geometry Taxonomy  | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Mod Doc | [O.2] Imports | [O.3] Pins | [O.4] Ontology | [O.5..6] Posture      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index (class=rust_opening.lib | O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------------+ || [MIN/REQ] O.0   ||
// || | - [O.1] Module Doc  : Inner `/*! ... */` documentation for Wing-7C `omnicode::tablet::types`.                   | || [O.0] ITEM_1    ||
// || | - [O.2] Imports     : Downward Rung-1 `error` (`DIAG_OMNI_TABLET_*`) & Rung-3 `core` vault column rulers.       | || [O.0] ITEM_2    ||
// || | - [O.3] Pins        : Rev 5, leaf `0x01`, capsule `0x0008`, `TABLET_AUDITOR_ID` & minimum line floor (`5`).     | || [O.0] ITEM_3    ||
// || | - [O.4] Ontology    : `TabletLeafStatus`, `TabletGeometryClass`, `TabletScanOutcome` & 12B/16B C-ABI PODs.      | || [O.0] ITEM_4    ||
// || | - [O.5..6] Posture  : Tri-Audience mental model and `@intake_posture` gate into Block 3.                        | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module-Level Rustdoc Header | Z=0 DOCS ]---------------------------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Documents Wing-7C `omnicode::tablet::types` vault geometry taxonomy, outcomes & proof PODs.         | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Anchors 100-col, 140-col legacy, and 143-col Option A `.tablet` rulers & DAR `0401..0404` once.     | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Inner `/*! ... */` module rustdoc verified cleanly under `cargo doc -D warnings`.                   | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Inner Module Documentation ([MIN/REQ]) ]----------------------------------------------------------- | || [O.1.1] DOC     ||
// || | - - [ Group O.1.1.a: `omnicode::tablet::types` Module Rustdoc ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Geometry taxonomy, roof constants, scan outcomes, and C-ABI proof PODs for native `.tablet`
 * stone-vault verification (`auditors::languages::omnicode::tablet::types`).
 *
 * # Purpose
 * Declares `TABLET_AUDITOR_ID`, `TabletLeafStatus`, `TabletGeometryClass`, read-only
 * `TabletScanOutcome`, and fixed 12B/16B `#[repr(C)]` PODs consumed downward by `scan`,
 * `verify`, and `tablet/mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0401 | Tryte5 249/0xF9 TrapBounds]`: Outer wall, pillar, roof, or width fracture.
 * - `[E-OMNI-0402 | Tryte5 251/0xFB TrapParityCrc]`: Missing sibling `<stem>.toml` pair reference.
 * - `[E-OMNI-0403 | Tryte5 244/0xF4 Rollback]`: Inner room, banner order, W^X, or stele drift.
 * - `[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`: `.tablet` self-audit or Proof Sheet tripwire.
 */                                                                                                                  // | || [O.1] MOD_DOCE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Approved Downward Crate Imports | Z=0 IMPORTS ]--------------------------------------------------------+ || [O.2] IMPORTS   ||
// || | DOC: WHAT - Imports Rung-1 `ERROR_SEALED`/`DIAG_OMNI_TABLET_*` and Rung-3 `core` vault column rulers.           | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `tablet::types` strictly downward over Rungs `1..3` with zero external or upward coupling.    | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports and re-exports only (`zero_deps`, zero glob imports).                        | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Rung-1 Error & Rung-3 Core Vault Imports ([MIN/REQ]) ]--------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Downward `crate::core` & `crate::error` Re-Exports ] - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use crate::core::{                                                                                                   // | || [O.2] USE_CR0   ||
    LEGACY_VAULT_COLS, TABLET_VAULT_COLS, vault_pillar_idx_for_width,                                                // | || [O.2] USE_CR1   ||
    vault_room_right_idx_for_width,                                                                                  // | || [O.2] USE_CR2   ||
};                                                                                                                   // | || [O.2] USE_CRE   ||
pub use crate::error::{                                                                                              // | || [O.2] USE_ER0   ||
    DIAG_OMNI_TABLET_PAIR_PARITY, DIAG_OMNI_TABLET_SELF_AUDIT_HALT, DIAG_OMNI_TABLET_STELE_OR_CLASS,                 // | || [O.2] USE_ER1   ||
    DIAG_OMNI_TABLET_WALL_OR_BLANK,                                                                                  // | || [O.2] USE_ER2   ||
};                                                                                                                   // | || [O.2] USE_ERE   ||
use crate::error::ERROR_SEALED;                                                                                      // | || [O.2] USE_ES    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Baton & Tablet Identity Pins | Z=0 CONSTANTS ]-------------------------------------+ || [O.3] PINS      ||
// || | DOC: WHAT - Locks Rev 5, leaf `0x01`, capsule `0x0008`, `TABLET_AUDITOR_ID` & `TABLET_MIN_LINES = 5`.           | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives `tablet::{scan,verify,mod}` and `omnicode/mod.rs` one immutable authority for `.tablet`.      | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Compile-time `pub const` pins verified statically in Block 4 `A.1`.                                 | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Baton, Identity & Line-Floor Pins ([MIN/REQ]) ]------------------------------------------ | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Immutable Wing-7C `.tablet` Constants ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Interface revision pin locked by Wing-7C `tablet::types` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed to `5u32`; checked at compile time in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`: Revision drift halts leaf commit.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const TABLET_TYPES_INTERFACE_REV: u32 = 5;                                                                     // ==| || [PIN] REV=5     ||
/**
 * Intra-capsule leaf baton bit owned by `tablet::types` (`0x01`).
 *
 * # Value & Invariants
 * Disjoint bit `0x01` OR-ed with `scan` (`0x02`) and `verify` (`0x04`) into `0x07`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`: Unset bit blocks `tablet/mod.rs` rollup.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const TABLET_TYPES_BATON_BIT: u32 = 0x01;                                                                      // ==| || [PIN] BIT=0x01  ||
/**
 * Wing-7C capsule baton bit assigned to `omnicode::tablet` inside `omnicode/mod.rs` (`0x0008`).
 *
 * # Value & Invariants
 * Bit 3 of `OMNICODE_FULL_CHILD_MASK` (`0x003F`), pairwise disjoint from all 5 sibling capsules.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0701 | Tryte5 243/0xF3 Halt]`: Unset bit blocks Wing-7C `0x0200` promotion.
 */                                                                                                                  // | || [O.3] DOC_WBT   ||
pub const TABLET_CAPSULE_BATON_BIT: u32 = 0x0008;                                                                  // ==| || [PIN] WING=0008 ||
/**
 * Canonical public auditor identifier for the native geometric `.tablet` capsule.
 *
 * # Value & Invariants
 * Preserves legacy `"omnicode.track7.validator.omnicheck.auditors.tablet"` verbatim for callers.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0704 | Tryte5 251/0xFB TrapParityCrc]`: Verified unique in `OMNICODE_AUDITORS`.
 */                                                                                                                  // | || [O.3] DOC_AID   ||
pub const TABLET_AUDITOR_ID: &str = "omnicode.track7.validator.omnicheck.auditors.tablet";                         // ==| || [PIN] AUD_ID    ||
/**
 * Canonical dot-separated module identifier for `tablet::types` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Fixed ASCII string:
 * `"omnicode.track7.validator.omnicheck.auditors.languages.omnicode.tablet.types"`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`: Verified non-empty in Block 4 `A.1`.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const TABLET_TYPES_MODULE_ID: &str =                                                                             // | || [O.3] MID_0     ||
    "omnicode.track7.validator.omnicheck.auditors.languages.omnicode.tablet.types";                                // ==| || [PIN] MOD_ID    ||
/**
 * Minimum line floor required for a structurally complete `.tablet` stone vault (`5` lines).
 *
 * # Value & Invariants
 * Fixed at `5usize` covering top roof, content rows, and closing bottom floor.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0401 | Tryte5 249/0xF9 TrapBounds]`: Inputs below `5` lines reject immediately.
 */                                                                                                                  // | || [O.3] DOC_MIN   ||
pub const TABLET_MIN_LINES: usize = 5;                                                                             // ==| || [PIN] MIN_LN=5  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Tablet Ontology, Scan Outcome & 12B/16B C-ABI Proof PODs | Z=0 ONTOLOGY ]------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Declares `TabletLeafStatus`, `TabletGeometryClass`, `TabletScanOutcome` & 12B/16B PODs.             | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Separates read-only geometric observations from policy reporting with zero-padding C-ABI PODs.      | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(i8)]` / `#[repr(u8)]` enums & `#[repr(C)]` PODs verified by `size_of` calipers in `A.1`.    | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Status, Geometry Class, Scan Outcome & Proof PODs ([STD]) ]---------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: `TabletLeafStatus`, `TabletGeometryClass` & `TabletScanOutcome` ] - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 verdict enum shared across all leaves of the Wing-7C `.tablet` capsule.
 *
 * # Variants
 * - `Proceed = 1`: `+1:PROCEED` -- geometric vault checks cleared cleanly.
 * - `Await = 0`: `0:AWAIT` -- partial readiness awaiting completion.
 * - `Rollback = -1`: `-1:ROLLBACK` -- recoverable geometry, room, or pair fault.
 * - `Halt = -2`: `NULL:HALT` -- hard ABI drift or self-audit tripwire (`0404`).
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]`, exact size `1` byte.
 *
 * # Diagnostic & DAR Codes
 * Maps directly onto `Tryte5Trunk` (`243..=246`) and `DIAG_OMNI_TABLET_*` (`0401..0404`).
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum TabletLeafStatus {                                                                                          // | || [O.4] ST_DEF    ||
    /**
     * Clean `+1:PROCEED` leaf verdict (`+1`).
     */                                                                                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                     // | || [+1] PROCEED    ||
    /**
     * Calm `0:AWAIT` leaf verdict (`0`).
     */                                                                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Recoverable `-1:ROLLBACK` leaf verdict (`-1`).
     */                                                                                                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Fail-closed `NULL:HALT` leaf verdict (`-2`).
     */                                                                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Geometric wall-width family classified for a `.tablet` stone vault (`#[repr(u8)]`).
 *
 * # Variants
 * - `Classic100 = 0`: Classic 100-column single-wall `.tablet` (`| | ... | | ... |`).
 * - `Legacy140 = 1`: Legacy 140-column Sovereign Vellum double-wall `.tablet`.
 * - `Sovereign143 = 2`: Option A 143+1 LF = 144 B Sovereign Vellum `.tablet` stele.
 *
 * # ABI & Memory Layout
 * `#[repr(u8)]`, exact size `1` byte.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0401 | Tryte5 249/0xF9 TrapBounds]`: Selects exact expected roof & pillar columns.
 */                                                                                                                  // | || [O.4] DOC_GC    ||
#[repr(u8)]                                                                                                          // | || [O.4] GC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]                                                                // | || [O.4] GC_DRV    ||
pub enum TabletGeometryClass {                                                                                       // | || [O.4] GC_DEF    ||
    /**
     * Classic single-wall 100-col (or custom rule width) `.tablet` vault (`0`).
     */                                                                                                              // | || [O.4] GC_D0     ||
    #[default]                                                                                                       // | || [O.4] GC_DF0    ||
    Classic100 = 0,                                                                                                  // | || [O.4] GC_V0     ||
    /**
     * Legacy 140-col Sovereign Vellum double-wall `.tablet` vault (`1`).
     */                                                                                                              // | || [O.4] GC_D1     ||
    Legacy140 = 1,                                                                                                   // | || [O.4] GC_V1     ||
    /**
     * Option A 143+1 LF = 144 B Sovereign Vellum `.tablet` stele (`2`).
     */                                                                                                              // | || [O.4] GC_D2     ||
    Sovereign143 = 2,                                                                                                // | || [O.4] GC_V2     ||
}                                                                                                                    // | || [O.4] GC_END    ||
/**
 * Read-only observation record produced by `tablet::scan::scan_tablet_content`.
 *
 * # Fields
 * - `geometry_class`: Detected [`TabletGeometryClass`] (`Classic100`, `Legacy140`, `Sovereign143`).
 * - `vault_cols`: Active target line width enforced across every row of the vault.
 * - `pillar_col`: 1-based central divider pillar column (`77` classic, `123` Option A).
 * - `room_left_col` / `room_right_col`: 1-based Inner Room left/right border columns.
 * - `line_count` / `room_count`: Total line count and `ROOM ` occurrence count.
 * - `has_shebang`: `true` when line 1 begins with executable `#!`.
 * - `wall_issues`: 1-based `(line_no, message)` width/wall/pillar geometry faults (`0401`).
 * - `room_issues`: 1-based `(line_no, message)` unclosed or misordered room faults (`0403`).
 *
 * # Diagnostic & DAR Codes
 * Consumed by `tablet::verify` to emit `DIAG_OMNI_TABLET_0401` and `DIAG_OMNI_TABLET_0403`.
 */                                                                                                                  // | || [O.4] DOC_SO    ||
#[derive(Clone, Debug, Default, PartialEq, Eq)]                                                                      // | || [O.4] SO_DRV    ||
pub struct TabletScanOutcome {                                                                                       // | || [O.4] SO_DEF    ||
    /**
     * Detected width class (`Classic100`, `Legacy140`, or `Sovereign143`).
     */                                                                                                              // | || [O.4] SO_F0     ||
    pub geometry_class: TabletGeometryClass,                                                                         // | || [O.4] SO_V0     ||
    /**
     * Active target line width in ASCII columns.
     */                                                                                                              // | || [O.4] SO_F1     ||
    pub vault_cols: usize,                                                                                           // | || [O.4] SO_V1     ||
    /**
     * 1-based central solid divider pillar column.
     */                                                                                                              // | || [O.4] SO_F2     ||
    pub pillar_col: usize,                                                                                           // | || [O.4] SO_V2     ||
    /**
     * 1-based Inner Room left wall column.
     */                                                                                                              // | || [O.4] SO_F3     ||
    pub room_left_col: usize,                                                                                        // | || [O.4] SO_V3     ||
    /**
     * 1-based Inner Room right wall column.
     */                                                                                                              // | || [O.4] SO_F4     ||
    pub room_right_col: usize,                                                                                       // | || [O.4] SO_V4     ||
    /**
     * Total scanned line count.
     */                                                                                                              // | || [O.4] SO_F5     ||
    pub line_count: usize,                                                                                           // | || [O.4] SO_V5     ||
    /**
     * Total count of `ROOM ` Inner Room tokens observed across the file.
     */                                                                                                              // | || [O.4] SO_F6     ||
    pub room_count: usize,                                                                                           // | || [O.4] SO_V6     ||
    /**
     * `true` when line 1 opens with a forbidden `#!` executable shebang.
     */                                                                                                              // | || [O.4] SO_F7     ||
    pub has_shebang: bool,                                                                                           // | || [O.4] SO_V7     ||
    /**
     * Collected 1-based `(line_no, reason)` outer-wall, width, and pillar faults (`0401`).
     */                                                                                                              // | || [O.4] SO_F8     ||
    pub wall_issues: Vec<(usize, String)>,                                                                           // | || [O.4] SO_V8     ||
    /**
     * Collected 1-based `(line_no, reason)` Inner Room box closure and order faults (`0403`).
     */                                                                                                              // | || [O.4] SO_F9     ||
    pub room_issues: Vec<(usize, String)>,                                                                           // | || [O.4] SO_V9     ||
}                                                                                                                    // | || [O.4] SO_END    ||
// || | - - [ Group O.4.1.b: Fixed 12-Byte Flight Card & 16-Byte Proof Sheet PODs ] - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.b   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `tablet::types`.
 *
 * # Fields
 * - `baton_bit`: Disjoint leaf baton (`TABLET_TYPES_BATON_BIT == 0x01`).
 * - `interface_rev`: Locked Rev-5 ABI pin (`5`).
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `trunk_code` / `reserved`: Mapped Tryte5 sentinel (`243..=246`) and zero tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`: Refuses `0x01` commit on ABI or audit drift.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct TabletTypesFlightCard {                                                                                   // | || [O.4] FC_DEF    ||
    /**
     * Disjoint leaf baton bit (`TABLET_TYPES_BATON_BIT == 0x01`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub baton_bit: u32,                                                                                              // | || [POD] BATON     ||
    /**
     * Locked Rev-5 interface revision pin (`5`).
     */                                                                                                              // | || [O.4] FC_F2     ||
    pub interface_rev: u32,                                                                                          // | || [POD] REV       ||
    /**
     * Macro CPI- rail clarity (`+1` clear, `-2` trip).
     */                                                                                                              // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /**
     * Micro -SI execution verdict (`+1`, `0`, `-1`, `-2`).
     */                                                                                                              // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /**
     * Mapped Track-0 Tryte5 sentinel octet (`243..=246`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub trunk_code: u8,                                                                                              // | || [POD] TRUNK     ||
    /**
     * Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized in `tablet::types`.
 *
 * # Fields
 * - `earned_baton`: Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
 * - `criteria_mask`: 4-bit section pass mask (`0x000F` full pass).
 * - `escalation_code`: Zero when clean, else `404` (`DIAG_OMNI_TABLET_SELF_AUDIT_HALT`).
 * - `sec1_verify..sec4_emerge`: Section 1..4 verdicts (`+1/0/-1/-2`).
 * - `validity` / `soundness` / `t4_verdict` / `reserved`: Formal proof summary and zero pad.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `16` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`: Non-zero `escalation_code = 404`.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct TabletTypesProofSheet {                                                                                   // | || [O.4] PS_DEF    ||
    /**
     * Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Section 1..Section 4 (`0x000F` full pass).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else `404` (`DIAG_OMNI_TABLET_SELF_AUDIT_HALT`).
     */                                                                                                              // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /**
     * Section 1 compile-time caliper verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /**
     * Section 2 runtime self-audit verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /**
     * Section 3 triad gate verdict (`+1`, `0`, `-1`, or `-2`).
     */                                                                                                              // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /**
     * Section 4 emergent leaf readiness verdict (`+1`, `0`, `-1`, or `-2`).
     */                                                                                                              // | || [O.4] PS_F7     ||
    pub sec4_emerge: i8,                                                                                             // | || [POD] PS_S4     ||
    /**
     * Formal validity (`+1` VALID, `-1` INVALID, `-2` CONFUSED).
     */                                                                                                              // | || [O.4] PS_F8     ||
    pub validity: i8,                                                                                                // | || [POD] PS_VAL    ||
    /**
     * Live soundness (`+1` SOUND, `0` AWAIT, `-1` UNSOUND).
     */                                                                                                              // | || [O.4] PS_F9     ||
    pub soundness: i8,                                                                                               // | || [POD] PS_SND    ||
    /**
     * Monotone meet (`min`) across `sec1_verify..sec4_emerge`.
     */                                                                                                              // | || [O.4] PS_F10    ||
    pub t4_verdict: i8,                                                                                              // | || [POD] PS_T4     ||
    /**
     * Explicit zero alignment tail locking exact 16-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] PS_F11    ||
    pub reserved: u8,                                                                                                // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Names the wall widths, central pillar coordinates, and safety rules for `.tablet`.     : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Centralizes `TabletGeometryClass`, `TabletScanOutcome`, `TABLET_AUDITOR_ID`,     : || [O.5] INTERMED  ||
// ||   :   and `DIAG_OMNI_TABLET_*` (`0401..0404`) so `scan` and `verify` never duplicate stone-vault constants.       : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Wing-7C leaf (`0x01`) interlocking downward over Rungs `1..3` : || [O.5] ENGINE    ||
// ||   :   with fixed 12B/16B `#[repr(C)]` PODs ahead of Block 3 roof & fixture builders.                              : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=5                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | .tablet Roof Builders & Geometry Helpers  | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Roof & Geometry | [B.2] Sample Builder | [B.3] Status Gate | [B.4] Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION ]---------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Roof & Geometry : `expected_vault_roof{,_cols}`, `classify_tablet_geometry` & `is_clean`.    | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Sample Builder  : `build_valid_sample_tablet` pure 100-col in-memory probe fixture.          | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Status Gate     : `eval_tablet_types_status` mapping ABI rev & audit onto `TabletLeafStatus`.| || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Aud WHY     : Zero-`#[test]` Body boundary + `@body_contract` handoff to Block 4.        | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Canonical Roof Builders, Geometry Classifier & Clean Check | Z=0 GEOMETRY ]-------------------+ || [B.1] GEOMETRY  ||
// || | DOC: WHAT - Builds `cols`-col T-Joint roofs, classifies 100/140/143 geometry & checks `TabletScanOutcome`.      | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps classic 100-col, legacy 140-col, and Option A 143-col column math unified across leaves.      | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Pure deterministic helpers consuming `core` pillar/room column formulas (`zero_unsafe`).            | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Roof Builders & Geometry Classification ([MIN/REQ]) ]---------------------------------------------- | || [B.1.1] ROOF    ||
// || | - - [ Group B.1.1.a: `expected_vault_roof*`, `classify_tablet_geometry` & `is_clean` ] - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Constructs a `cols`-column T-Joint top roof and bottom floor banner (`+===...===+`).
 *
 * # Arguments
 * - `cols`: Total ASCII width of the `.tablet` vault (`>= 2`).
 *
 * # Returns
 * Exact `cols`-byte ASCII string starting and ending with `+` filled with `=`.
 *
 * # Panics & Invariants
 * Uses `saturating_sub(2)` so small `cols` values never underflow or panic.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0401 | Tryte5 249/0xF9 TrapBounds]`: Baseline expected line 1 & last line match.
 */                                                                                                                  // | || [B.1] DOC_RFC   ||
#[must_use]                                                                                                          // | || [B.1] MU_RFC    ||
pub fn expected_vault_roof_cols(cols: usize) -> String {                                                             // | || [B.1] FN_RFC    ||
    format!("+{}+", "=".repeat(cols.saturating_sub(2)))                                                            // ==| || [B.1] RFC_RET   ||
}                                                                                                                    // | || [B.1] FN_RFCE   ||
/**
 * Constructs the canonical 100-column T-Joint top roof and bottom floor banner.
 *
 * # Arguments
 * None (delegates directly to [`expected_vault_roof_cols`] with `TABLET_VAULT_COLS == 100`).
 *
 * # Returns
 * Exact 100-byte ASCII banner `+========...========+`.
 *
 * # Panics & Invariants
 * Pure deterministic string builder; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0401 | Tryte5 249/0xF9 TrapBounds]`: Checked in `tablet_self_audit()`.
 */                                                                                                                  // | || [B.1] DOC_RF    ||
#[must_use]                                                                                                          // | || [B.1] MU_RF     ||
pub fn expected_vault_roof() -> String {                                                                             // | || [B.1] FN_RF     ||
    expected_vault_roof_cols(TABLET_VAULT_COLS)                                                                    // ==| || [B.1] RF_RET    ||
}                                                                                                                    // | || [B.1] FN_RFE    ||
/**
 * Classifies `.tablet` wall geometry from line-1 width and rule defaults into exact 1-based cols.
 *
 * # Arguments
 * - `first_len`: Byte length of line 1 in the `.tablet` buffer.
 * - `rules_vault_cols`: Configured Option A Sovereign Vault width (typically `143`).
 * - `classic_cols`: Configured classic vault width (typically `100`).
 * - `classic_pillar`: Configured 1-based classic central pillar column (`77`).
 * - `classic_room_l`: Configured 1-based classic Inner Room left column (`3`).
 * - `classic_room_r`: Configured 1-based classic Inner Room right column (`75`).
 *
 * # Returns
 * Tuple `(class, vault_cols, pillar_col, room_left_col, room_right_col)`.
 *
 * # Panics & Invariants
 * Pure `const`-safe arithmetic clamping classic widths to `>= 4`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0401 | Tryte5 249/0xF9 TrapBounds]`: Drives collider wall/pillar bounds in `scan`.
 */                                                                                                                  // | || [B.1] DOC_CLS   ||
#[must_use]                                                                                                          // | || [B.1] MU_CLS    ||
pub fn classify_tablet_geometry(                                                                                     // | || [B.1] FN_CLS    ||
    first_len: usize, rules_vault_cols: usize, classic_cols: usize,                                                  // | || [B.1] CLS_A1    ||
    classic_pillar: usize, classic_room_l: usize, classic_room_r: usize,                                             // | || [B.1] CLS_A2    ||
) -> (TabletGeometryClass, usize, usize, usize, usize) {                                                             // | || [B.1] CLS_SIG   ||
    let is_opt_a = first_len == rules_vault_cols && rules_vault_cols >= 123;                                         // | || [B.1] CLS_OA    ||
    let is_leg = !is_opt_a && first_len == LEGACY_VAULT_COLS;                                                        // | || [B.1] CLS_LG    ||
    if is_opt_a {                                                                                                    // | || [B.1] CLS_IF1   ||
        let p = vault_pillar_idx_for_width(rules_vault_cols) + 1;                                                    // | || [B.1] CLS_P1    ||
        let r = vault_room_right_idx_for_width(rules_vault_cols) + 1;                                                // | || [B.1] CLS_R1    ||
        (TabletGeometryClass::Sovereign143, rules_vault_cols, p, 4, r)                                               // | || [B.1] CLS_O1    ||
    } else if is_leg {                                                                                               // | || [B.1] CLS_IF2   ||
        let p = vault_pillar_idx_for_width(LEGACY_VAULT_COLS) + 1;                                                   // | || [B.1] CLS_P2    ||
        let r = vault_room_right_idx_for_width(LEGACY_VAULT_COLS) + 1;                                               // | || [B.1] CLS_R2    ||
        (TabletGeometryClass::Legacy140, LEGACY_VAULT_COLS, p, 4, r)                                                 // | || [B.1] CLS_O2    ||
    } else {                                                                                                         // | || [B.1] CLS_EL    ||
        let vc = classic_cols.max(4);                                                                                // | || [B.1] CLS_VC    ||
        (TabletGeometryClass::Classic100, vc, classic_pillar, classic_room_l, classic_room_r)                      // ==| || [B.1] CLS_O3    ||
    }                                                                                                                // | || [B.1] CLS_END   ||
}                                                                                                                    // | || [B.1] FN_CLSE   ||
impl TabletScanOutcome {                                                                                             // | || [B.1] IMPL_SO   ||
    /**
     * Returns `true` when the `.tablet` scan observed zero shebangs, wall breaks, or room breaks.
     *
     * # Arguments
     * - `self`: Reference to a populated [`TabletScanOutcome`].
     *
     * # Returns
     * `true` when `!has_shebang`, `wall_issues.is_empty()`, and `room_issues.is_empty()`.
     *
     * # Panics & Invariants
     * Pure read-only predicate; never panics.
     *
     * # Diagnostic & DAR Codes
     * - Clean predicate guarantees neither `E-OMNI-0401` nor `E-OMNI-0403` fired during scanning.
     */                                                                                                              // | || [B.1] DOC_CLN   ||
    #[must_use]                                                                                                      // | || [B.1] MU_CLN    ||
    pub fn is_clean(&self) -> bool {                                                                                 // | || [B.1] FN_CLN    ||
        !self.has_shebang && self.wall_issues.is_empty() && self.room_issues.is_empty()                            // ==| || [B.1] CLN_RET   ||
    }                                                                                                                // | || [B.1] FN_CLNE   ||
}                                                                                                                    // | || [B.1] IMPL_END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Canonical 100-Column In-Memory Probe Vault Builder | Z=0 FIXTURE ]--------------------------+ || [B.2] FIXTURE   ||
// || | DOC: WHAT - Synthesizes a valid minimal 100-col 5-Block `.tablet` vault purely in memory.                       | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Shared by `tablet::scan` and `tablet::verify` self-audits with zero disk I/O dependencies.          | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Four private 100-col row formatters composed cleanly into `build_valid_sample_tablet()`.            | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: 100-Col Probe Formatters & `build_valid_sample_tablet` ([STD]) ]----------------------------------- | || [B.2.1] BUILDER ||
// || | - - [ Group B.2.1.a: `probe_*` Helpers & `build_valid_sample_tablet` ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Constructs an aligned 100-column T-Joint divider row splitting column `77`.
 *
 * # Arguments
 * None (uses canonical classic 100-column geometry `[75, 22]`).
 *
 * # Returns
 * Exact 100-byte T-Joint divider `+===...===+===...===+`.
 *
 * # Panics & Invariants
 * Pure string formatter; never panics.
 *
 * # Diagnostic & DAR Codes
 * Used solely by [`build_valid_sample_tablet`] for self-audit probe fixtures.
 */                                                                                                                  // | || [B.2] DOC_PD    ||
fn probe_divider_joint() -> String {                                                                                 // | || [B.2] FN_PD     ||
    format!("+{}+{}+", "=".repeat(75), "=".repeat(22))                                                             // ==| || [B.2] PD_RET    ||
}                                                                                                                    // | || [B.2] FN_PDE    ||
/**
 * Formats a single 100-col vault block header line with right gutter tag.
 *
 * # Arguments
 * - `title`: Block banner text placed in the 73-col left chamber.
 * - `gutter`: Status badge placed in the 20-col right gutter.
 *
 * # Returns
 * Exact 100-byte ASCII header row `| <title> | <gutter> |`.
 *
 * # Panics & Invariants
 * Pure ASCII formatter for short static test labels; never panics.
 *
 * # Diagnostic & DAR Codes
 * Feeds [`build_valid_sample_tablet`] for `[E-OMNI-0404]` self-audit validation.
 */                                                                                                                  // | || [B.2] DOC_PH    ||
fn probe_hdr_line(title: &str, gutter: &str) -> String {                                                             // | || [B.2] FN_PH     ||
    format!("| {:<73} | {:<20} |", title, gutter)                                                                  // ==| || [B.2] PH_RET    ||
}                                                                                                                    // | || [B.2] FN_PHE    ||
/**
 * Formats an aligned 100-col Inner Room top/bottom border (`[3, 75]`).
 *
 * # Arguments
 * - `gutter`: Optional right-gutter label (`<= 20` ASCII chars).
 *
 * # Returns
 * Exact 100-byte Inner Room border row `| +---...---+ | <gutter> |`.
 *
 * # Panics & Invariants
 * Pure ASCII formatter; never panics.
 *
 * # Diagnostic & DAR Codes
 * Feeds [`build_valid_sample_tablet`] room box closure verification.
 */                                                                                                                  // | || [B.2] DOC_PRB   ||
fn probe_room_border(gutter: &str) -> String {                                                                       // | || [B.2] FN_PRB    ||
    format!("| +{}+ | {:<20} |", "-".repeat(71), gutter)                                                           // ==| || [B.2] PRB_RET   ||
}                                                                                                                    // | || [B.2] FN_PRBE   ||
/**
 * Formats an aligned 100-col Inner Room data row with solid pillar at column `77`.
 *
 * # Arguments
 * - `body`: Inner Room text payload (`<= 69` ASCII chars).
 * - `gutter`: Right-gutter status token (`<= 20` ASCII chars).
 *
 * # Returns
 * Exact 100-byte Inner Room data row `| | <body> | | <gutter> |`.
 *
 * # Panics & Invariants
 * Pure ASCII formatter; never panics.
 *
 * # Diagnostic & DAR Codes
 * Feeds [`build_valid_sample_tablet`] central pillar & room wall verification.
 */                                                                                                                  // | || [B.2] DOC_PRR   ||
fn probe_room_row(body: &str, gutter: &str) -> String {                                                              // | || [B.2] FN_PRR    ||
    format!("| | {:<69} | | {:<20} |", body, gutter)                                                               // ==| || [B.2] PRR_RET   ||
}                                                                                                                    // | || [B.2] FN_PRRE   ||
/**
 * Synthesizes a valid minimal 100-col 5-Block `.tablet` vault purely in memory.
 *
 * # Arguments
 * None (constructs a deterministic 19-line classic 100-col stone vault).
 *
 * # Returns
 * Valid 100-col 5-Block `.tablet` string with `wx_safe`, `ROOM 1.1`, and `sample.toml` pair ref.
 *
 * # Panics & Invariants
 * Pure deterministic builder with zero filesystem access; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`: Baseline golden probe for `tablet_self_audit()`.
 */                                                                                                                  // | || [B.2] DOC_SMP   ||
#[must_use]                                                                                                          // | || [B.2] MU_SMP    ||
pub fn build_valid_sample_tablet() -> String {                                                                       // | || [B.2] FN_SMP    ||
    let roof = expected_vault_roof();                                                                                // | || [B.2] SMP_RF    ||
    let div = probe_divider_joint();                                                                                 // | || [B.2] SMP_DV    ||
    [                                                                                                                // | || [B.2] SMP_A0    ||
        roof.clone(),                                                                                                // | || [B.2] SMP_01    ||
        probe_hdr_line("BLOCK 1: METADATA | Sample Table", "[B1] METADATA"),                                         // | || [B.2] SMP_02    ||
        div.clone(),                                                                                                 // | || [B.2] SMP_03    ||
        probe_room_border("[ROOM 1.1]"),                                                                             // | || [B.2] SMP_04    ||
        probe_room_row("ROOM 1.1: passivity = wx_safe | pair = sample.toml", "SCHEMA"),                              // | || [B.2] SMP_05    ||
        probe_room_border(""),                                                                                       // | || [B.2] SMP_06    ||
        probe_hdr_line("BLOCK 2: OPENING | Bounds", "[B2] OPENING"),                                                 // | || [B.2] SMP_07    ||
        div.clone(),                                                                                                 // | || [B.2] SMP_08    ||
        probe_room_row("radix = 243", "BOUNDS"),                                                                     // | || [B.2] SMP_09    ||
        probe_hdr_line("BLOCK 3: BODY | Rows", "[B3] BODY"),                                                         // | || [B.2] SMP_10    ||
        div.clone(),                                                                                                 // | || [B.2] SMP_11    ||
        probe_room_row("row 0 = ok", "[+1:PROCEED]"),                                                                // | || [B.2] SMP_12    ||
        probe_hdr_line("BLOCK 4: AUDIT | Proofs", "[B4] AUDIT"),                                                     // | || [B.2] SMP_13    ||
        div.clone(),                                                                                                 // | || [B.2] SMP_14    ||
        probe_room_row("expected = 1", "PASS"),                                                                      // | || [B.2] SMP_15    ||
        probe_hdr_line("BLOCK 5: CLOSING | Seal", "[B5] CLOSING"),                                                   // | || [B.2] SMP_16    ||
        div,                                                                                                         // | || [B.2] SMP_17    ||
        probe_room_row("status = SAMPLE_SEALED", "SEAL"),                                                            // | || [B.2] SMP_18    ||
        roof,                                                                                                        // | || [B.2] SMP_19    ||
    ]                                                                                                                // | || [B.2] SMP_AE    ||
    .join("\n")                                                                                                    // ==| || [B.2] SMP_RET   ||
}                                                                                                                    // | || [B.2] FN_SMPE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Leaf Status Evaluator | Z=0 GATE ]--------------------------------------------+ || [B.3] GATE      ||
// || | DOC: WHAT - Evaluates Rev 5 and audit readiness into `TabletLeafStatus` (`Proceed/Rollback/Halt`).              | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 triad gate and 16B Proof Sheet synthesis on one pure `const fn`.                    | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Checks `ERROR_SEALED == 1`, `rev == 5`, and `ready` with zero heap allocation.                      | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `eval_tablet_types_status` Pure Evaluator ([MIN/REQ]) ]-------------------------------------------- | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_tablet_types_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Evaluates [`TabletLeafStatus`] for `tablet::types` from ABI revision and self-audit readiness.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 * - `ready`: `true` when `tablet_types_self_audit()` passed all positive and negative checks.
 *
 * # Returns
 * - [`TabletLeafStatus::Halt`] (`-2`) if `ERROR_SEALED != 1` or `rev != 5`.
 * - [`TabletLeafStatus::Rollback`] (`-1`) if `ready` is `false`.
 * - [`TabletLeafStatus::Proceed`] (`+1`) otherwise.
 *
 * # Panics & Invariants
 * Pure `const fn` with zero allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`: Returned on ABI revision or lower-rung drift.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_tablet_types_status(rev: u32, ready: bool) -> TabletLeafStatus {                                   // | || [B.3] FN_EV     ||
    if ERROR_SEALED != 1 || rev != TABLET_TYPES_INTERFACE_REV {                                                      // | || [B.3] EV_C1     ||
        TabletLeafStatus::Halt                                                                                       // | || [B.3] EV_H      ||
    } else if !ready {                                                                                               // | || [B.3] EV_C2     ||
        TabletLeafStatus::Rollback                                                                                   // | || [B.3] EV_R      ||
    } else {                                                                                                         // | || [B.3] EV_C3     ||
        TabletLeafStatus::Proceed                                                                                  // ==| || [B.3] EV_P      ||
    }                                                                                                                // | || [B.3] EV_END    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - + || [B.4] CONTRACT  ||
// ||   : For Everyday Builders: Generates exact `.tablet` roofs and clean sample stone vaults without touching disk.   : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Centralizes `expected_vault_roof*`, `classify_tablet_geometry`, and sample probes: || [B.4] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Pure `rust_body.lib` Wing-7C leaf (`subsystems=3`, zero tests).         : || [B.4] ENGINE    ||
// ||   : @body_contract class=rust_body.lib | subsystems=3 | zero_deps=true | zero_unsafe=true | no_leak=true          : || [B.4] CONTR_1   ||
// ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=3 | groups=3                                : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | `tablet::types` QA      | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Calipers | [A.2] Self-Audit | [A.3] Triad | [A.4] Tests | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX (class=rust_audit.lib | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ATRIUM ]-------------------+ || [MIN/REQ] A.0   ||
// || | - [A.1] [VERIFY]   Calipers    : Compile-time pins for `ERROR_SEALED`, Rev 5, `0x01`/`0x0008` & POD ABI sizes.  | || [A.0] STEP_1    ||
// || | - [A.2] [VALIDATE] Self-Audit  : `tablet_types_self_audit` checking roof lengths, geometry math & `is_clean`.   | || [A.0] STEP_2    ||
// || | - [A.3] [TRIAD]    Triad Gate  : `tablet_types_triad_gate` & O(1) `DAR_MAP` for `DIAG_OMNI_TABLET_*`.           | || [A.0] STEP_3    ||
// || | - [A.4] [UNIT]     Unit Suite  : Four-Section inline tests proving positive/negative/invariant/proof paths.     | || [A.0] STEP_4    ||
// || | - [A.5] [PROOF]    Proof Sheet : 1x executable `tablet_types_proof_sheet` synthesizing 16B Proof Sheet (`0x01`).| || [A.0] STEP_5    ||
// || | - [A.6] [WHY]      Contract    : Tri-Audience WHY + `@audit_contract` sealing Block 4.                          | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 VERIFY ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks `ERROR_SEALED`, Rev 5, batons `0x01`/`0x0008`, line floor & 1B/12B/16B POD sizes.             | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Halts compilation before runtime if any `.tablet` geometry pin or C-ABI layout drifts.              | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Seven zero-cost `const _: () = assert!(...)` assertions verified at build time.                     | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Pins & C-ABI Layout Assertions ([MIN/REQ]) ]------------------------------------------------ | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Seven Compile-Time `tablet::types` Calipers ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(ERROR_SEALED == 1 && TABLET_TYPES_INTERFACE_REV == 5);                                       // ==| || [A.1] REV_PIN   ||
const _: () = assert!(TABLET_TYPES_BATON_BIT == 0x01 && TABLET_CAPSULE_BATON_BIT == 0x0008);                       // ==| || [A.1] BIT_PIN   ||
const _: () = assert!(TABLET_MIN_LINES == 5 && !TABLET_AUDITOR_ID.is_empty());                                     // ==| || [A.1] ID_PIN    ||
const _: () = assert!(!TABLET_TYPES_MODULE_ID.is_empty());                                                         // ==| || [A.1] MID_PIN   ||
const _: () = assert!(core::mem::size_of::<TabletLeafStatus>() == 1);                                              // ==| || [A.1] ENM_PIN   ||
const _: () = assert!(core::mem::size_of::<TabletGeometryClass>() == 1);                                           // ==| || [A.1] CLS_PIN   ||
const _: () = assert!(core::mem::size_of::<TabletTypesFlightCard>() == 12);                                        // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<TabletTypesProofSheet>() == 16);                                        // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (In-Memory Types Self-Audit) | Z=0 VALIDATE ]------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies roof widths, 100/140/143 geometry classification, sample fixture & `is_clean()`.           | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees `tablet::types` helpers stay exact before `scan` or `verify` depend on them.             | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure read-only in-memory probe returning `Ok(())` or static `[E-OMNI-0404]` error string.           | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive `tablet_types_self_audit` Probe ([MIN/REQ]) ]-------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `tablet_types_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Executes O(1) pure in-memory preflight checks over `tablet::types` roofs and geometry math.
 *
 * # Arguments
 * None (evaluates compiled constants and pure helper functions with zero disk I/O).
 *
 * # Returns
 * `Ok(())` when 100/143 roofs, classifier, sample vault, and `is_clean()` all hold.
 *
 * # Errors
 * Returns a static `[E-OMNI-0404]` diagnostic string if any leaf invariant drifts.
 *
 * # Panics & Invariants
 * Pure read-only validation; never panics or touches disk.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`: Emitted on any leaf invariant drift.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn tablet_types_self_audit() -> Result<(), &'static str> {                                                       // | || [A.2] FN_SA     ||
    if expected_vault_roof().len() != TABLET_VAULT_COLS                                                              // | || [A.2] SA_C1A    ||
        || expected_vault_roof_cols(143).len() != 143                                                                // | || [A.2] SA_C1B    ||
    {                                                                                                                // | || [A.2] SA_C1     ||
        return Err("[E-OMNI-0404] tablet::types self-audit failed: roof length drifted");                            // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_C1E    ||
    let (cls, vc, pc, rl, rr) = classify_tablet_geometry(143, 143, 100, 77, 3, 75);                                  // | || [A.2] SA_G1     ||
    if cls != TabletGeometryClass::Sovereign143 || vc != 143 || pc != 123 || rl != 4 || rr != 121 {                  // | || [A.2] SA_C2     ||
        return Err("[E-OMNI-0404] tablet::types self-audit failed: Option A geometry drifted");                      // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_C2E    ||
    let smp = build_valid_sample_tablet();                                                                           // | || [A.2] SA_SM     ||
    if smp.lines().count() < TABLET_MIN_LINES || !smp.lines().all(|l| l.len() == 100) {                              // | || [A.2] SA_C3     ||
        return Err("[E-OMNI-0404] tablet::types self-audit failed: sample 100-col vault drifted");                   // | || [A.2] SA_E3     ||
    }                                                                                                                // | || [A.2] SA_C3E    ||
    let ok = TabletScanOutcome::default();                                                                           // | || [A.2] SA_OK0    ||
    let bad = TabletScanOutcome { has_shebang: true, ..Default::default() };                                         // | || [A.2] SA_BAD    ||
    if !ok.is_clean() || bad.is_clean() {                                                                            // | || [A.2] SA_C4     ||
        return Err("[E-OMNI-0404] tablet::types self-audit failed: is_clean drifted");                               // | || [A.2] SA_E4     ||
    }                                                                                                                // | || [A.2] SA_C4E    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate & Tryte5 DAR Ledger | Z=0 TRIAD ]----------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `tablet_types_triad_gate(rev)` and pins `DAR_MAP` for `DIAG_OMNI_TABLET_*`.                    | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) on revision drift or self-audit fault before releasing `0x01`.                | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `tablet_types_self_audit()` then `eval_tablet_types_status(rev, true)`.                       | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `tablet_types_triad_gate` & O(1) DAR Fault Map ([STD]) ]------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `tablet_types_triad_gate` & O(1) `DAR_MAP` ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
// || | DAR_MAP  : A.1=O.3_pins_12B@R20 | A.2=types_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5             | || [A.3] DAR_MAP   ||
/**
 * Runs the Wing-7C `tablet::types` Signal Triad gate for revision `rev`.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 *
 * # Returns
 * [`TabletLeafStatus::Proceed`] when self-audit passes at Rev 5, else [`TabletLeafStatus::Halt`].
 *
 * # Panics & Invariants
 * Fails closed on any self-audit failure or revision mismatch; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`: Returned whenever self-audit or revision fails.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn tablet_types_triad_gate(rev: u32) -> TabletLeafStatus {                                                       // | || [A.3] FN_TG     ||
    if tablet_types_self_audit().is_err() { return TabletLeafStatus::Halt; }                                         // | || [A.3] TG_SA     ||
    eval_tablet_types_status(rev, true)                                                                            // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [UNIT] Section 4 - Four-Section Inline Unit Tests | Z=0 UNIT_TESTS ]-----------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Verifies roof builders, 100/140/143 geometry, fault rejection & 16B Proof Sheet (`0x01`).           | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Wing-7C `tablet::types` stays deterministic under `cargo test --lib`.                      | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]` with zero test leakage outside Block 4.                      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section `tablet::types` Unit Suite ([STD]) ]-------------------------------------------------- | || [A.4.1] SUITE   ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    /**
     * Section 1 (`Always Pass`) inline test verifying roofs, 100/140/143 geometry & sample vault.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when all three geometry classes and sample builder align cleanly.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` on any geometry regression.
     *
     * # Diagnostic & DAR Codes
     * Confirms clean `+1:PROCEED` `.tablet` taxonomy baseline.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_tablet_types_sec1_always_pass_geometry_and_roofs() {                                                     // | || [A.4] T1_FN     ||
        assert_eq!(expected_vault_roof().len(), 100);                                                                // | || [A.4] T1_A1     ||
        assert_eq!(                                                                                                  // | || [A.4] T1_A20    ||
            classify_tablet_geometry(100, 143, 100, 77, 3, 75).0, TabletGeometryClass::Classic100,                   // | || [A.4] T1_A2     ||
        );                                                                                                           // | || [A.4] T1_A2E    ||
        assert_eq!(                                                                                                  // | || [A.4] T1_A30    ||
            classify_tablet_geometry(140, 143, 100, 77, 3, 75).0, TabletGeometryClass::Legacy140,                    // | || [A.4] T1_A3     ||
        );                                                                                                           // | || [A.4] T1_A3E    ||
        assert_eq!(                                                                                                  // | || [A.4] T1_A40    ||
            classify_tablet_geometry(143, 143, 100, 77, 3, 75).0, TabletGeometryClass::Sovereign143,                 // | || [A.4] T1_A4     ||
        );                                                                                                           // | || [A.4] T1_A4E    ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test verifying status evaluator guards & small-col clamps.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when bad rev halts, `ready=false` rolls back, and `cols=0` never panics.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if any negative guard leaks.
     *
     * # Diagnostic & DAR Codes
     * Verifies `Rollback` and `Halt` (`0404`) boundaries.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_tablet_types_sec2_never_fail_status_and_clamps() {                                                       // | || [A.4] T2_FN     ||
        assert_eq!(expected_vault_roof_cols(0), "++");                                                               // | || [A.4] T2_A1     ||
        assert_eq!(eval_tablet_types_status(4, true), TabletLeafStatus::Halt);                                       // | || [A.4] T2_A2     ||
        assert_eq!(eval_tablet_types_status(5, false), TabletLeafStatus::Rollback);                                  // | || [A.4] T2_A3     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test verifying DAR subcodes `401..=404` & triad gate.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when all 4 `DIAG_OMNI_TABLET_*` subcodes match `401..=404` and triad passes.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` on subcode drift.
     *
     * # Diagnostic & DAR Codes
     * Locks `DIAG_OMNI_TABLET_*` (`401..=404`) against Rung-1 `error::codes`.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_tablet_types_sec3_invariants_dar_codes_and_triad() {                                                     // | || [A.4] T3_FN     ||
        assert_eq!(DIAG_OMNI_TABLET_WALL_OR_BLANK.subcode, 401);                                                     // | || [A.4] T3_A1     ||
        assert_eq!(DIAG_OMNI_TABLET_PAIR_PARITY.subcode, 402);                                                       // | || [A.4] T3_A2     ||
        assert_eq!(DIAG_OMNI_TABLET_STELE_OR_CLASS.subcode, 403);                                                    // | || [A.4] T3_A3     ||
        assert_eq!(DIAG_OMNI_TABLET_SELF_AUDIT_HALT.subcode, 404);                                                   // | || [A.4] T3_A4     ||
        assert_eq!(tablet_types_triad_gate(5), TabletLeafStatus::Proceed);                                           // | || [A.4] T3_A5     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying 16B Proof Sheet, Flight Card & `0x01` commit.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `tablet_types_proof_sheet` packs `0x01` and `commit_tablet_types_baton` succeeds.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on proof or commit law regression.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x01` release without `[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_tablet_types_sec4_emergence_proof_sheet_and_commit() {                                                   // | || [A.4] T4_FN     ||
        let ps = tablet_types_proof_sheet();                                                                         // | || [A.4] T4_PS     ||
        let card = tablet_types_flight_card();                                                                       // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_tablet_types_ready());                                                                            // | || [A.4] T4_RD     ||
        assert_eq!(commit_tablet_types_baton(&card), Ok(TABLET_TYPES_BATON_BIT));                                    // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `TabletTypesProofSheet` evaluating Sec 1..Sec 4 once (`1x`) -> `0x01`.              | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `tablet/mod.rs` verify `tablet::types` in O(1) without re-running leaf probes.                 | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `tablet_types_flight_card` and `is_tablet_types_ready`.                      | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `tablet_types_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `tablet::types` criteria once (`1x`) and synthesizes a 16-byte
 * [`TabletTypesProofSheet`].
 *
 * # Arguments
 * None (evaluates compiled static pins and [`tablet_types_self_audit`] in a single pass).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`TabletTypesProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x01` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 404` (`[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`) on failure.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn tablet_types_proof_sheet() -> TabletTypesProofSheet {                                                         // | || [A.5] FN_PS     ||
    let s1: i8 = if ERROR_SEALED == 1 && TABLET_TYPES_INTERFACE_REV == 5 { 1 } else { -2 };                          // | || [A.5] PS_S1     ||
    let s2: i8 = if tablet_types_self_audit().is_ok() { 1 } else { -2 };                                             // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 {                                                                                        // | || [A.5] PS_S3A    ||
        eval_tablet_types_status(TABLET_TYPES_INTERFACE_REV, true) as i8                                             // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3E    ||
    let s4: i8 = if s1 == 1 && s2 == 1 && TABLET_TYPES_SEALED == 1 { s3 } else { -2 };                               // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let validity: i8 = if s1 == 1 && s2 == 1 { 1 } else { -2 };                                                      // | || [A.5] PS_VAL    ||
    let soundness: i8 = if t4 >= 1 { 1 } else if t4 == 0 { 0 } else { -1 };                                          // | || [A.5] PS_SND    ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if s1 >= 0 { mask |= 0x0001; }                                                                                   // | || [A.5] PS_M1     ||
    if s2 >= 0 { mask |= 0x0002; }                                                                                   // | || [A.5] PS_M2     ||
    if s3 >= 0 { mask |= 0x0004; }                                                                                   // | || [A.5] PS_M3     ||
    if s4 >= 0 { mask |= 0x0008; }                                                                                   // | || [A.5] PS_M4     ||
    let esc: u16 = if t4 < 0 { 404 } else { 0 };                                                                     // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_E0     ||
        (TABLET_TYPES_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                           // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    TabletTypesProofSheet {                                                                                          // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RET    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms `.tablet` wall widths and sample vaults stay accurate before scanning runs.   : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks 12B/16B POD sizes, `0401..0404` subcodes & 4-section unit suite cleanly.   : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Pure 1x Proof Sheet interlock releasing `0x01` strictly when Sound.     : || [A.6] ENGINE    ||
// ||   : @audit_contract class=rust_audit.lib | sections=4 | proof_sheet=16B | baton=0x01 | no_leak=true               : || [A.6] CONTR_1   ||
// ||   : @audit_contract+ audience=tri | schema_tier=standard | subsections=5 | groups=5                               : || [A.6] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] Play | [C.2] Project | [C.3] Record | [C.4] Commit | [C.5] Witness & 3rd Key     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | AUDIT --> CLOSING) | Z=0 T4 OUTPUT PORT ]----------------------+ || [MIN/REQ] C.0   ||
// || | - [C.1] [PLAY]    : `TABLET_TYPES_SEALED = 1` & 1x `is_tablet_types_ready()` readiness probe.                   | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] : Double-Rail CPI-SI projector (`project_tablet_types_rail`) & Tryte5 trunk mapper.           | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  : 1x `tablet_types_flight_card()` packing Block 4 A.5 Proof Sheet into 12B stack POD.         | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  : Pure `const fn` `can_commit_tablet_types` & `commit_tablet_types_baton` (`0x01`).           | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] : Tri-Audience WHY, 4 witness states, `@closing_contract` & `@scripture_third_key`.           | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] Leaf Readiness Seal & Health Handshake | Z=0 PLAY ]---------------------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Publishes `TABLET_TYPES_SEALED = 1` and 1x Proof-bound `is_tablet_types_ready()`.                   | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Lets `tablet::scan`, `tablet::verify`, and `tablet/mod.rs` confirm leaf `0x01` readiness in O(1).   | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `tablet_types_proof_sheet().earned_baton != 0`.                                           | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `TABLET_TYPES_SEALED` & `is_tablet_types_ready` ([MIN/REQ]) ]-------------------------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: Leaf `0x01` Seal & Readiness Probe ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Compile-time seal pin attesting Wing-7C `tablet::types` Option A `5/5 +1:STANDARD` alignment.
 *
 * # Value & Invariants
 * Fixed to `1u8`; checked statically by `tablet::scan`, `tablet::verify`, and `tablet/mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`: Unset seal halts downstream compilation.
 */                                                                                                                  // | || [C.1] DOC_SL    ||
pub const TABLET_TYPES_SEALED: u8 = 1;                                                                             // ==| || [SEAL] TYPES=1  ||
/**
 * Returns `true` when `tablet::types` synthesizes a non-zero earned baton in its 16B Proof Sheet.
 *
 * # Arguments
 * None (evaluates [`tablet_types_proof_sheet`] once).
 *
 * # Returns
 * `true` on clean `+1:PROCEED` baton release, else `false`.
 *
 * # Panics & Invariants
 * Pure read-only readiness probe; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`: Returns `false` if any self-audit check fails.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_tablet_types_ready() -> bool {                                                                             // | || [C.1] FN_RDY    ||
    tablet_types_proof_sheet().earned_baton != 0                                                                   // ==| || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail CPI-SI & Tryte5 Trunk Projectors | Z=0 PROJECT ]---------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `TabletTypesFlightCard` into Double-Rail CPI-SI string & `Tryte5Trunk` sentinel.           | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps safe-stop quad-state diagnostics uniform across Wing-7C leaves.                               | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` match over `(macro_cpi, micro_si)`.                                                 | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: `project_tablet_types_rail` & `project_tablet_types_trunk` ([STD]) ]------------------------------- | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: Double-Rail String & Tryte5 Trunk Mapping ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects a [`TabletTypesFlightCard`] onto its Double-Rail CPI-SI status string.
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`TabletTypesFlightCard`] to project.
 *
 * # Returns
 * Static posture string (`"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"CLEAR:ROLLBACK"`, or `"HALT:HALT"`).
 *
 * # Panics & Invariants
 * Pure `const fn` with zero allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps `[E-OMNI-0404]` halts strictly onto `"HALT:HALT"`.
 */                                                                                                                  // | || [C.2] DOC_PR    ||
#[must_use]                                                                                                          // | || [C.2] MU_PR     ||
pub const fn project_tablet_types_rail(card: &TabletTypesFlightCard) -> &'static str {                               // | || [C.2] FN_PR     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] PR_M0     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] PR_P1     ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] PR_0      ||
        (1, -1) => "CLEAR:ROLLBACK",                                                                                 // | || [C.2] PR_N1     ||
        _ => "HALT:HALT",                                                                                            // | || [C.2] PR_HL     ||
    }                                                                                                              // ==| || [C.2] PR_END    ||
}                                                                                                                    // | || [C.2] FN_PRE    ||
/**
 * Maps a [`TabletTypesFlightCard`] onto its Tryte5 sentinel trunk (`Proceed/Await/Rollback/Halt`).
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`TabletTypesFlightCard`] to classify.
 *
 * # Returns
 * Corresponding [`crate::error::Tryte5Trunk`] sentinel (`246`, `245`, `244`, or `243`).
 *
 * # Panics & Invariants
 * Pure `const fn` with zero allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * Routes non-proceed states to `Rollback` (`244`) or `Halt` (`243`).
 */                                                                                                                  // | || [C.2] DOC_PT    ||
#[must_use]                                                                                                          // | || [C.2] MU_PT     ||
pub const fn project_tablet_types_trunk(card: &TabletTypesFlightCard) -> crate::error::Tryte5Trunk {                 // | || [C.2] FN_PT     ||
    if card.macro_cpi <= -2 || card.micro_si <= -2 {                                                                 // | || [C.2] PT_C1     ||
        crate::error::Tryte5Trunk::Halt                                                                              // | || [C.2] PT_H      ||
    } else if card.micro_si == -1 {                                                                                  // | || [C.2] PT_C2     ||
        crate::error::Tryte5Trunk::Rollback                                                                          // | || [C.2] PT_R      ||
    } else if card.micro_si == 0 {                                                                                   // | || [C.2] PT_C3     ||
        crate::error::Tryte5Trunk::Await                                                                             // | || [C.2] PT_A      ||
    } else {                                                                                                         // | || [C.2] PT_C4     ||
        crate::error::Tryte5Trunk::Proceed                                                                         // ==| || [C.2] PT_P      ||
    }                                                                                                                // | || [C.2] PT_END    ||
}                                                                                                                    // | || [C.2] FN_PTE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Stack-Only 12-Byte Flight Card Synthesizer | Z=0 RECORD ]-------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Synthesizes 12B `TabletTypesFlightCard` consuming Block 4 A.5 Proof Sheet once (`1x`).              | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Prevents redundant self-audit cascades by binding Block 5 directly to A.5 Proof Sheet truth.        | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reads `ps.validity` and `ps.t4_verdict` into stack-only C-ABI fields.                               | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: `tablet_types_flight_card` Proof-Bound Constructor ([MIN/REQ]) ]----------------------------------- | || [C.3.1] CARD    ||
// || | - - [ Group C.3.1.a: `tablet_types_flight_card` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Synthesizes a 12-byte [`TabletTypesFlightCard`] bound directly to Block 4 A.5 Proof Sheet truth.
 *
 * # Arguments
 * None (consumes [`tablet_types_proof_sheet`] in a single pass).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`TabletTypesFlightCard`] reflecting live leaf readiness.
 *
 * # Panics & Invariants
 * Stack-only zero-heap constructor; never panics.
 *
 * # Diagnostic & DAR Codes
 * Sets `macro_cpi = -2` whenever Proof Sheet validity fails (`E-OMNI-0404`).
 */                                                                                                                  // | || [C.3] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.3] MU_FC     ||
pub fn tablet_types_flight_card() -> TabletTypesFlightCard {                                                         // | || [C.3] FN_FC     ||
    let ps = tablet_types_proof_sheet();                                                                             // | || [C.3] FC_PS     ||
    let macro_cpi: i8 = if ps.validity > 0 { 1 } else { -2 };                                                        // | || [C.3] FC_MC     ||
    let trunk: u8 = if macro_cpi <= -2 || ps.t4_verdict <= -2 {                                                      // | || [C.3] FC_T1     ||
        crate::error::Tryte5Trunk::Halt as u8                                                                        // | || [C.3] FC_TH     ||
    } else if ps.t4_verdict == -1 {                                                                                  // | || [C.3] FC_T2     ||
        crate::error::Tryte5Trunk::Rollback as u8                                                                    // | || [C.3] FC_TR     ||
    } else if ps.t4_verdict == 0 {                                                                                   // | || [C.3] FC_T3     ||
        crate::error::Tryte5Trunk::Await as u8                                                                       // | || [C.3] FC_TA     ||
    } else {                                                                                                         // | || [C.3] FC_T4     ||
        crate::error::Tryte5Trunk::Proceed as u8                                                                     // | || [C.3] FC_TP     ||
    };                                                                                                               // | || [C.3] FC_TE     ||
    TabletTypesFlightCard {                                                                                          // | || [C.3] FC_R0     ||
        baton_bit: TABLET_TYPES_BATON_BIT, interface_rev: TABLET_TYPES_INTERFACE_REV,                                // | || [C.3] FC_R1     ||
        macro_cpi, micro_si: ps.t4_verdict, trunk_code: trunk, reserved: 0,                                          // | || [C.3] FC_R2     ||
    }                                                                                                              // ==| || [C.3] FC_RE     ||
}                                                                                                                    // | || [C.3] FN_FCE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate (`0x01`) | Z=0 COMMIT ]------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Verifies Commit Law via `can_commit_tablet_types` & releases baton `0x01` cleanly.                  | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses forged or degraded Flight Cards fail-closed before `tablet/mod.rs` accepts `0x01`.          | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` guard checking `baton_bit`, `interface_rev`, `trunk_code` & rails.                  | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: `can_commit_tablet_types` & `commit_tablet_types_baton` ([MIN/REQ]) ]------------------------------ | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: Atomic `0x01` Leaf Commit Gate ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
/**
 * Returns `true` iff `card` satisfies Commit Law for Wing-7C `tablet::types` (`0x01`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`TabletTypesFlightCard`].
 *
 * # Returns
 * `true` when `baton_bit == 0x01`, `interface_rev == 5`, `macro_cpi == 1`, `micro_si >= 0`, and
 * `trunk_code >= Await`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Prevents `[E-OMNI-0404]` degraded cards from committing `0x01`.
 */                                                                                                                  // | || [C.4] DOC_CC    ||
#[must_use]                                                                                                          // | || [C.4] MU_CC     ||
pub const fn can_commit_tablet_types(card: &TabletTypesFlightCard) -> bool {                                         // | || [C.4] FN_CC     ||
    card.baton_bit == TABLET_TYPES_BATON_BIT                                                                         // | || [C.4] CC_1      ||
        && card.interface_rev == TABLET_TYPES_INTERFACE_REV                                                          // | || [C.4] CC_2      ||
        && card.macro_cpi == 1                                                                                       // | || [C.4] CC_3      ||
        && card.micro_si >= 0                                                                                        // | || [C.4] CC_4      ||
        && card.trunk_code >= crate::error::Tryte5Trunk::Await as u8                                               // ==| || [C.4] CC_5      ||
}                                                                                                                    // | || [C.4] FN_CCE    ||
/**
 * Atomically verifies [`can_commit_tablet_types`] before releasing leaf baton `0x01`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`TabletTypesFlightCard`] seeking baton commit.
 *
 * # Returns
 * `Ok(TABLET_TYPES_BATON_BIT)` (`0x01`) on clean Commit Law pass.
 *
 * # Errors
 * Returns `Err("E-OMNI-0404")` whenever Commit Law refuses release.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`: Returned on Commit Law refusal.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_tablet_types_baton(card: &TabletTypesFlightCard) -> Result<u32, &'static str> {                  // | || [C.4] FN_CMT    ||
    if can_commit_tablet_types(card) { Ok(TABLET_TYPES_BATON_BIT) } else { Err("E-OMNI-0404") }                    // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes `.tablet` vault constants cleanly so scanners & verifiers stay aligned.         : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `TABLET_TYPES_SEALED`, 12B Flight Card & atomic `0x01` commit gate.    : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Wing-7C leaf port sealing `tablet::types` with 3rd witness.   : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=rust_closing_port | t4_state=+1:PROCEED                  : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4 | double_rail=true | proof_bound=true | commit_mode=pass_on | no_leak=true  : || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ witness_states=4 | audience=tri | schema_tier=standard | third_key=true                    : || [C.5] CONTR_3   ||
// ||   : @closing_contract+ subsections=4 | groups=4                                                                   : || [C.5] CONTR_4   ||
// ||   : - witness_proceed  (+1:PROCEED)  : `tablet::types` verified Sound; committing baton `0x01` cleanly.           : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Stone-vault taxonomy rests calmly awaiting next geometry wave.             : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk `Closing <-- Audit` localizes geometry drift via DAR.         : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : ABI drift or `[E-OMNI-0404]` fault locks `0x01` promotion closed.          : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key 1 Thessalonians 5:22 (open:WEB) [C122.7[---+0]]                                          : || [C.5] 3RD_KEY   ||
// ||   :   "Abstain from every form of evil."                                                                          : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
