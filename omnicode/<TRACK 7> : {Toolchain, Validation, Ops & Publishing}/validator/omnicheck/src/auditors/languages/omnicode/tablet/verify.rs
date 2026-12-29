// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7C .tablet Auditor Verify Leaf     | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/languages/omnicode/tablet/verify.rs                             | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.languages.omnicode.tablet.verify                    | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.omnicode.tablet                                    | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7C (`0x0008`) - Native `.tablet` Collider Verifier, Pair Gate & DAR Emitter (`0x04`)| || [M.2] LAYER     ||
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
// || | @role          Enforce `.tablet` Vault Geometry, Stele Class, Sibling TOML Pairing & Emit `DIAG_OMNI_TABLET_*`  | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7C `.tablet` Verify Leaf)                    | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) whole-file and block-unit `.tablet` audit + `tablet_self_audit()` in-memory gate            | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x04 (verify) | IDEAL=WholeFile + BlockUnit | MAX=Track 0 43-Pair Vaults    | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: tablet/mod.rs | below: tablet/types.rs + tablet/scan.rs + Rungs 1..6 (`0x007F`)          | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Enforces 100-col Vault & 143-col Option A Stele pillars, W^X passivity & sibling TOML pairs.  | || [M.6] INVAR 2   ||
// || |                3. Emits coded `DIAG_OMNI_TABLET_0401..0404` DAR tickets with zero regression on Track 0 vaults. | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Ezra 4:12                                                                                      : || [Z:-1] KJV (0)  ||
// ||   :   "Be it known unto the king, that the Jews which came up from thee to us are come unto Jerusalem, building   : || [Z:-1] KJV_TXT  ||
// ||   :    the rebellious and the bad city, and have set up the walls thereof, and joined the foundations."           : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Lamentations 3:9                                                                               : || [Z:-1] WEB (+1) ||
// ||   :   "He has walled up my ways with hewn stone; he has made my paths crooked."                                   : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C49.215[+0+++]] (Ezra 4:12) | [C83.194[+0-0+]] (Lamentations 3:9) dual-witness coordinates    : || [Z:-1] ANCHOR   ||
// ||   : @principle     Verified `.tablet` walls join cleanly at every stone course with zero crooked column drift     : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:b04bd2b1638b3a0ca4c2cf15:ae90c039981b2cfd37cb356d4ec78188f3f5a42b89c6a3a3      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Verifies engraved `.tablet` data steles so outer walls, central pillars, passive W^X : || [M.8] HUMAN     ||
// ||   :     safety, and paired `.toml` companions stay perfectly square across every Track registry.                  : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `audit_tablet_content_with_rules`, `audit_tablet_file_with_rules`,  : || [M.8] INTERMED  ||
// ||   :     `audit_tablet_block_unit_with_rules`, and `tablet_self_audit()` backed by `DIAG_OMNI_TABLET_0401..0404`.  : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Wing-7C `.tablet` verify leaf (`0x04`) completing the 3-leaf capsule  : || [M.8] ENGINE    ||
// ||   :     DAG (`0x01|0x02|0x04 == 0x07`) strictly downward over Rungs `1..6` (`0x007F`).                            : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, `.tablet` verifier contract, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.: || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Native .tablet Policy Verifier    | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Mod Doc | [O.2] Imports | [O.3] Pins | [O.4] Proof PODs | [O.5..6] Posture    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index (class=rust_opening.lib | O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------------+ || [MIN/REQ] O.0   ||
// || | - [O.1] Module Doc  : Inner `/*! ... */` documentation for Wing-7C `omnicode::tablet::verify`.                  | || [O.0] ITEM_1    ||
// || | - [O.2] Imports     : Downward `tablet::{types,scan}`, Rung-3 `core`, Rung-4 `rules` & Rung-6 `framework`.      | || [O.0] ITEM_2    ||
// || | - [O.3] Pins        : Rev 5, leaf `0x04`, and `TABLET_VERIFY_MODULE_ID`.                                        | || [O.0] ITEM_3    ||
// || | - [O.4] Proof PODs  : Fixed 12-byte `TabletVerifyFlightCard` & 16-byte `TabletVerifyProofSheet` PODs.           | || [O.0] ITEM_4    ||
// || | - [O.5..6] Posture  : Tri-Audience mental model and `@intake_posture` gate into Block 3.                        | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module-Level Rustdoc Header | Z=0 DOCS ]---------------------------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Documents Wing-7C `omnicode::tablet::verify` policy verifier, TOML pairing & DAR emission.          | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Preserves 100% of `audit_tablet_*` APIs while emitting coded `DIAG_OMNI_TABLET_*` (`0401..0404`).   | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Inner `/*! ... */` module rustdoc verified cleanly under `cargo doc -D warnings`.                   | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Inner Module Documentation ([MIN/REQ]) ]----------------------------------------------------------- | || [O.1.1] DOC     ||
// || | - - [ Group O.1.1.a: `omnicode::tablet::verify` Module Rustdoc ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Policy verifier, 5-Block framework bridge, and companion `<stem>.toml` pair auditor for
 * native `.tablet` stone vaults (`auditors::languages::omnicode::tablet::verify`).
 *
 * # Purpose
 * Enforces ASCII/LF purity, exact 100/140/143-col outer walls and central pillars, monotonic
 * `BLOCK 1..5` headers, Inner Room closure, W^X passivity, Rung-6 5-Block framework checks, and
 * sibling `<stem>.toml` reference parity via `audit_tablet_*` and `tablet_self_audit`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0401 | Tryte5 249/0xF9 TrapBounds]`: Roof, floor, width, wall, or pillar fracture.
 * - `[E-OMNI-0402 | Tryte5 251/0xFB TrapParityCrc]`: Unreferenced sibling `<stem>.toml` companion.
 * - `[E-OMNI-0403 | Tryte5 244/0xF4 Rollback]`: Banner order, Inner Room, `#!`, or W^X drift.
 * - `[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`: `.tablet` self-audit or Proof Sheet tripwire.
 */                                                                                                                  // | || [O.1] MOD_DOCE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Approved Downward Crate Imports | Z=0 IMPORTS ]--------------------------------------------------------+ || [O.2] IMPORTS   ||
// || | DOC: WHAT - Imports `tablet::{types,scan}`, Rung-3 `core`, Rung-4 `rules` & Rung-6 `framework` auditors.        | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward DAG (`0x01|0x02 -> 0x04`) over Rungs `1..6` (`0x007F`).                    | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports only (`zero_deps`, zero glob imports).                                       | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Approved Downward Verifier Imports ([MIN/REQ]) ]--------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Downward `tablet`, `framework`, `core` & `rules` Imports ] - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PATH  ||
use super::scan::{TABLET_SCAN_SEALED, extract_tablet_data_identity, scan_tablet_content};                            // | || [O.2] USE_SC    ||
use super::types::{                                                                                                  // | || [O.2] USE_TY0   ||
    DIAG_OMNI_TABLET_PAIR_PARITY, DIAG_OMNI_TABLET_STELE_OR_CLASS, DIAG_OMNI_TABLET_WALL_OR_BLANK,                   // | || [O.2] USE_TY1   ||
    TABLET_MIN_LINES, TABLET_TYPES_SEALED, TabletLeafStatus, build_valid_sample_tablet,                              // | || [O.2] USE_TY2   ||
    expected_vault_roof, expected_vault_roof_cols,                                                                   // | || [O.2] USE_TY3   ||
};                                                                                                                   // | || [O.2] USE_TYE   ||
use crate::auditors::audit::audit_audit_scoped;                                                                      // | || [O.2] USE_FA    ||
use crate::auditors::body::audit_body_scoped;                                                                        // | || [O.2] USE_FB    ||
use crate::auditors::closing::audit_closing_scoped;                                                                  // | || [O.2] USE_FC    ||
use crate::auditors::metadata::{MetadataFileKind, audit_metadata_scoped};                                            // | || [O.2] USE_FM    ||
use crate::auditors::opening::audit_opening_scoped;                                                                  // | || [O.2] USE_FO    ||
use crate::core::{                                                                                                   // | || [O.2] USE_CR0   ||
    AuditScope, CheckReport, ScopeMode, T4Verdict, TABLET_VAULT_COLS, detect_audit_scope,                            // | || [O.2] USE_CR1   ||
    find_carriage_return, find_non_ascii, is_block_banner_line,                                                      // | || [O.2] USE_CR2   ||
};                                                                                                                   // | || [O.2] USE_CRE   ||
use crate::rules::RuleSet;                                                                                           // | || [O.2] USE_RL    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Leaf Baton & Module Identity Pins | Z=0 CONSTANTS ]--------------------------------+ || [O.3] PINS      ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x04`, and `TABLET_VERIFY_MODULE_ID`.                                      | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors downward `types`/`scan` seals and `0x04` baton bit in Block 4 `A.1`.                        | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Static `pub const` pins checked at compile time prior to runtime audits.                            | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Baton & Module Identity Pins ([MIN/REQ]) ]----------------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Immutable `tablet::verify` Constants ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/**
 * Interface revision pin locked by Wing-7C `tablet::verify` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed to `5u32`; verified at compile time in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`: Revision drift halts verifier commit.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const TABLET_VERIFY_INTERFACE_REV: u32 = 5;                                                                    // ==| || [PIN] REV=5     ||
/**
 * Intra-capsule leaf baton bit owned by `tablet::verify` (`0x04`).
 *
 * # Value & Invariants
 * Disjoint bit `0x04` OR-ed with `types` (`0x01`) and `scan` (`0x02`) into `0x07`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`: Unset bit blocks `tablet/mod.rs` rollup.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const TABLET_VERIFY_BATON_BIT: u32 = 0x04;                                                                     // ==| || [PIN] BIT=0x04  ||
/**
 * Canonical dot-separated module identifier for `tablet::verify` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Fixed string `"omnicode.track7.validator.omnicheck.auditors.languages.omnicode.tablet.verify"`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`: Verified non-empty in Block 4 `A.1`.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const TABLET_VERIFY_MODULE_ID: &str =                                                                            // | || [O.3] MID_0     ||
    "omnicode.track7.validator.omnicheck.auditors.languages.omnicode.tablet.verify";                               // ==| || [PIN] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: C-ABI Flight Card & Proof Sheet PODs | Z=0 ONTOLOGY ]--------------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Declares exact 12-byte `TabletVerifyFlightCard` & 16-byte `TabletVerifyProofSheet` PODs.            | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Carries zero-heap O(1) verifier readiness upward to `tablet/mod.rs`.                                | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` zero-padding layouts locked statically in Block 4 `A.1`.                               | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: `TabletVerifyFlightCard` & `TabletVerifyProofSheet` ([STD]) ]-------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: 12B Flight Card & 16B Proof Sheet PODs ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `tablet::verify`.
 *
 * # Fields
 * - `baton_bit`: Disjoint leaf baton (`TABLET_VERIFY_BATON_BIT == 0x04`).
 * - `interface_rev`: Locked Rev-5 ABI pin (`5`).
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `lower_mask` / `reserved`: Lower witness (`0x03` = types|scan) & zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`: Refuses `0x04` commit on ABI or audit drift.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct TabletVerifyFlightCard {                                                                                  // | || [O.4] FC_DEF    ||
    /**
     * Disjoint leaf baton bit (`TABLET_VERIFY_BATON_BIT == 0x04`).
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
     * Downward `types|scan` witness mask (`0x03` when both sealed).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub lower_mask: u8,                                                                                              // | || [POD] LOWER     ||
    /**
     * Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized in `tablet::verify`.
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
pub struct TabletVerifyProofSheet {                                                                                  // | || [O.4] PS_DEF    ||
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
// ||   : For Everyday Builders: Certifies engraved `.tablet` data steles stay flush, passive, and paired with `.toml`. : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Exposes `audit_tablet_*` and `tablet_self_audit()` backed by `0401..0404` codes. : || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Wing-7C leaf (`0x04`) interlocking downward on `0x01|0x02`.   : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | .tablet Policy Verifier & Pair Gate       | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Core Verifier | [B.2] TOML Pair Gate | [B.3] Status Gate | [B.4] Contract     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION ]---------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Core Verifier   : `audit_tablet_content{,_with_rules,_scoped}` + Rung-6 5-Block bridge.      | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> TOML Pair Gate  : `audit_tablet_with_pair{,_with_rules,_scoped}` checking `<stem>.toml`.     | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Status Gate     : `eval_tablet_verify_status` mapping ABI rev & audit onto `TabletLeafStatus`| || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Aud WHY     : Zero-`#[test]` Body boundary + `@body_contract` handoff to Block 4.        | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Core `.tablet` Geometry, Banner, W^X & Framework Verifier | Z=0 VERIFIER ]--------------------+ || [B.1] VERIFIER  ||
// || | DOC: WHAT - Audits `.tablet` buffers with explicit `ScopeMode` and emits coded `DIAG_OMNI_TABLET_*` tickets.    | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Preserves 100% of legacy `.tablet` semantics across 100/140/143 vaults with structured DAR codes.   | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Runs hygiene, `scan_tablet_content`, banner checks, W^X check, Rung-6 hooks & `"tablet"` trace.     | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `audit_tablet_content_scoped`, `_with_rules` & Default Entry ([MIN/REQ]) ]------------------------- | || [B.1.1] AUDIT   ||
// || | - - [ Group B.1.1.a: `audit_tablet_content*` Public Verifier API ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Audits a `.tablet` passive geometric data file with explicit [`ScopeMode`].
 *
 * # Arguments
 * - `path`: Logical or disk path of the `.tablet` file.
 * - `raw`: Raw file bytes to inspect.
 * - `rules`: Active [`RuleSet`] governing vault geometry and 5-Block rules.
 * - `scope_mode`: [`ScopeMode`] selecting auto, whole-file, or block-unit framing.
 * - `report`: Mutable [`CheckReport`] collecting coded DAR issues and trace output.
 *
 * # Returns
 * `()` after recording all coded diagnostics and a single `[TRACE] [tablet]` trace entry.
 *
 * # Panics & Invariants
 * Never panics; always increments `report.items_checked` by `1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0401 | Tryte5 249/0xF9 TrapBounds]`: ASCII/CRLF/UTF-8, roof/floor, wall & pillar.
 * - `[E-OMNI-0403 | Tryte5 244/0xF4 Rollback]`: `#!` shebang, room box, banner order & W^X.
 */                                                                                                                  // | || [B.1] DOC_ATC   ||
pub fn audit_tablet_content_scoped(                                                                                  // | || [B.1] FN_ATC    ||
    path: &Path, raw: &[u8], rules: &RuleSet, scope_mode: ScopeMode, report: &mut CheckReport,                       // | || [B.1] ATC_ARG   ||
) {                                                                                                                  // | || [B.1] ATC_SIG   ||
    report.items_checked += 1;                                                                                       // | || [B.1] ATC_CNT   ||
    if rules.ascii_only && let Some((line_no, bv)) = find_non_ascii(raw) {                                           // | || [B.1] ATC_AS0   ||
        report.push_coded_error(                                                                                     // | || [B.1] ATC_AS1   ||
            path, Some(line_no), DIAG_OMNI_TABLET_WALL_OR_BLANK,                                                     // | || [B.1] ATC_AS2   ||
            format!("Non-ASCII byte 0x{bv:02X} violates 7-bit plain-ASCII floor"),                                   // | || [B.1] ATC_AS3   ||
        );                                                                                                           // | || [B.1] ATC_AS4   ||
        return;                                                                                                      // | || [B.1] ATC_ASR   ||
    }                                                                                                                // | || [B.1] ATC_ASE   ||
    if let Some(cr_line) = find_carriage_return(raw) {                                                               // | || [B.1] ATC_CR0   ||
        report.push_coded_error(                                                                                     // | || [B.1] ATC_CR1   ||
            path, Some(cr_line), DIAG_OMNI_TABLET_WALL_OR_BLANK,                                                     // | || [B.1] ATC_CR2   ||
            "Carriage return byte 0x0D (CRLF) violates Option A 143+1 LF = 144 B Unix line ending",                  // | || [B.1] ATC_CR3   ||
        );                                                                                                           // | || [B.1] ATC_CR4   ||
        return;                                                                                                      // | || [B.1] ATC_CRR   ||
    }                                                                                                                // | || [B.1] ATC_CRE   ||
    let text = match std::str::from_utf8(raw) {                                                                      // | || [B.1] ATC_U0    ||
        Ok(s) => s,                                                                                                  // | || [B.1] ATC_U1    ||
        Err(e) => {                                                                                                  // | || [B.1] ATC_U2    ||
            report.push_coded_error(                                                                                 // | || [B.1] ATC_U3    ||
                path, None, DIAG_OMNI_TABLET_WALL_OR_BLANK, format!("UTF-8 decode failure: {e}"),                    // | || [B.1] ATC_U4    ||
            );                                                                                                       // | || [B.1] ATC_U5    ||
            return;                                                                                                  // | || [B.1] ATC_UR    ||
        }                                                                                                            // | || [B.1] ATC_UE    ||
    };                                                                                                               // | || [B.1] ATC_UEND  ||
    let scope = detect_audit_scope(path, text, scope_mode);                                                          // | || [B.1] ATC_SCP   ||
    let lines: Vec<&str> = text.lines().collect();                                                                   // | || [B.1] ATC_LNS   ||
    if lines.len() < TABLET_MIN_LINES {                                                                              // | || [B.1] ATC_SH0   ||
        let n = lines.len();                                                                                         // | || [B.1] ATC_SH1   ||
        report.push_coded_error(                                                                                     // | || [B.1] ATC_SH2   ||
            path, Some(1), DIAG_OMNI_TABLET_WALL_OR_BLANK,                                                           // | || [B.1] ATC_SH3   ||
            format!("Tablet vault too short ({n} lines < 5 minimum)"),                                               // | || [B.1] ATC_SH4   ||
        );                                                                                                           // | || [B.1] ATC_SH5   ||
        return;                                                                                                      // | || [B.1] ATC_SHR   ||
    }                                                                                                                // | || [B.1] ATC_SHE   ||
    let out = scan_tablet_content(&lines, rules);                                                                    // | || [B.1] ATC_SC    ||
    if out.has_shebang {                                                                                             // | || [B.1] ATC_SB0   ||
        report.push_coded_error(                                                                                     // | || [B.1] ATC_SB1   ||
            path, Some(1), DIAG_OMNI_TABLET_STELE_OR_CLASS,                                                          // | || [B.1] ATC_SB2   ||
            "Tablet data must remain W^X passive (executable `#!` shebang forbidden)",                               // | || [B.1] ATC_SB3   ||
        );                                                                                                           // | || [B.1] ATC_SB4   ||
    }                                                                                                                // | || [B.1] ATC_SBE   ||
    let vc = out.vault_cols;                                                                                         // | || [B.1] ATC_VC    ||
    let roof = expected_vault_roof_cols(vc);                                                                         // | || [B.1] ATC_RF    ||
    if scope.has_block(1) && lines[0] != roof {                                                                      // | || [B.1] ATC_R10   ||
        report.push_coded_error(                                                                                     // | || [B.1] ATC_R11   ||
            path, Some(1), DIAG_OMNI_TABLET_WALL_OR_BLANK,                                                           // | || [B.1] ATC_R12   ||
            format!("Tablet missing canonical {vc}-col T-Joint top roof (+===...===+)"),                             // | || [B.1] ATC_R13   ||
        );                                                                                                           // | || [B.1] ATC_R14   ||
    }                                                                                                                // | || [B.1] ATC_R1E   ||
    if scope.has_block(5) && lines[lines.len() - 1] != roof {                                                        // | || [B.1] ATC_R50   ||
        report.push_coded_error(                                                                                     // | || [B.1] ATC_R51   ||
            path, Some(lines.len()), DIAG_OMNI_TABLET_WALL_OR_BLANK,                                                 // | || [B.1] ATC_R52   ||
            format!("Tablet missing canonical {vc}-col T-Joint bottom floor (+===...===+)"),                         // | || [B.1] ATC_R53   ||
        );                                                                                                           // | || [B.1] ATC_R54   ||
    }                                                                                                                // | || [B.1] ATC_R5E   ||
    for (ln, msg) in &out.wall_issues {                                                                              // | || [B.1] ATC_WI0   ||
        report.push_coded_error(path, Some(*ln), DIAG_OMNI_TABLET_WALL_OR_BLANK, msg.clone());                       // | || [B.1] ATC_WI1   ||
    }                                                                                                                // | || [B.1] ATC_WIE   ||
    for (ln, msg) in &out.room_issues {                                                                              // | || [B.1] ATC_RI0   ||
        report.push_coded_error(path, Some(*ln), DIAG_OMNI_TABLET_STELE_OR_CLASS, msg.clone());                      // | || [B.1] ATC_RI1   ||
    }                                                                                                                // | || [B.1] ATC_RIE   ||
    match scope {                                                                                                    // | || [B.1] ATC_BM0   ||
        AuditScope::WholeFile => {                                                                                   // | || [B.1] ATC_WF0   ||
            let mut prev_line = 0usize;                                                                              // | || [B.1] ATC_WFP   ||
            for marker in &rules.required_blocks {                                                                   // | || [B.1] ATC_WFL   ||
                let hits: Vec<usize> = lines.iter().enumerate()                                                      // | || [B.1] ATC_WFH0  ||
                    .filter_map(|(i, l)| is_block_banner_line(l, marker).then_some(i + 1))                           // | || [B.1] ATC_WFH1  ||
                    .collect();                                                                                      // | || [B.1] ATC_WFH2  ||
                if hits.is_empty() {                                                                                 // | || [B.1] ATC_WF1   ||
                    report.push_coded_error(                                                                         // | || [B.1] ATC_WF1A  ||
                        path, None, DIAG_OMNI_TABLET_STELE_OR_CLASS,                                                 // | || [B.1] ATC_WF1B  ||
                        format!("Missing mandatory 5-Block banner '{marker}'"),                                      // | || [B.1] ATC_WF1C  ||
                    );                                                                                               // | || [B.1] ATC_WF1D  ||
                } else if hits.len() > 1 {                                                                           // | || [B.1] ATC_WF2   ||
                    let n = hits.len();                                                                              // | || [B.1] ATC_WF2A  ||
                    report.push_coded_error(                                                                         // | || [B.1] ATC_WF2B  ||
                        path, None, DIAG_OMNI_TABLET_STELE_OR_CLASS,                                                 // | || [B.1] ATC_WF2C  ||
                        format!("Duplicate 5-Block banner '{marker}' ({n} occurrences)"),                            // | || [B.1] ATC_WF2D  ||
                    );                                                                                               // | || [B.1] ATC_WF2E  ||
                } else {                                                                                             // | || [B.1] ATC_WF3   ||
                    let ln = hits[0];                                                                                // | || [B.1] ATC_WF3A  ||
                    if ln < prev_line {                                                                              // | || [B.1] ATC_WF3B  ||
                        report.push_coded_error(                                                                     // | || [B.1] ATC_WF3C  ||
                            path, Some(ln), DIAG_OMNI_TABLET_STELE_OR_CLASS,                                         // | || [B.1] ATC_WF3D  ||
                            format!("Out-of-order structural banner '{marker}'"),                                    // | || [B.1] ATC_WF3E  ||
                        );                                                                                           // | || [B.1] ATC_WF3F  ||
                    }                                                                                                // | || [B.1] ATC_WF3G  ||
                    prev_line = ln;                                                                                  // | || [B.1] ATC_WF3H  ||
                }                                                                                                    // | || [B.1] ATC_WF3E2 ||
            }                                                                                                        // | || [B.1] ATC_WFLE  ||
        }                                                                                                            // | || [B.1] ATC_WFE   ||
        AuditScope::BlockUnit { present_mask, .. } => {                                                              // | || [B.1] ATC_BU0   ||
            if present_mask == 0 {                                                                                   // | || [B.1] ATC_BU1   ||
                report.push_coded_error(                                                                             // | || [B.1] ATC_BU1A  ||
                    path, None, DIAG_OMNI_TABLET_STELE_OR_CLASS,                                                     // | || [B.1] ATC_BU1B  ||
                    "Block-unit tablet audit found 0 structural 'BLOCK 1..5:' banners",                              // | || [B.1] ATC_BU1C  ||
                );                                                                                                   // | || [B.1] ATC_BU1D  ||
            } else {                                                                                                 // | || [B.1] ATC_BU2   ||
                let mut prev_line = 0usize;                                                                          // | || [B.1] ATC_BUP   ||
                for (b_idx, marker) in rules.required_blocks.iter().enumerate() {                                    // | || [B.1] ATC_BUL   ||
                    if (present_mask & (1u8 << b_idx)) == 0 { continue; }                                            // | || [B.1] ATC_BUSK  ||
                    let hits: Vec<usize> = lines.iter().enumerate()                                                  // | || [B.1] ATC_BUH0  ||
                        .filter_map(|(i, l)| is_block_banner_line(l, marker).then_some(i + 1))                       // | || [B.1] ATC_BUH1  ||
                        .collect();                                                                                  // | || [B.1] ATC_BUH2  ||
                    if hits.len() > 1 {                                                                              // | || [B.1] ATC_BU2A  ||
                        let n = hits.len();                                                                          // | || [B.1] ATC_BU2B  ||
                        report.push_coded_error(                                                                     // | || [B.1] ATC_BU2C  ||
                            path, None, DIAG_OMNI_TABLET_STELE_OR_CLASS,                                             // | || [B.1] ATC_BU2D  ||
                            format!("Duplicate 5-Block banner '{marker}' ({n} occurrences)"),                        // | || [B.1] ATC_BU2E  ||
                        );                                                                                           // | || [B.1] ATC_BU2F  ||
                    } else if let Some(&ln) = hits.first() {                                                         // | || [B.1] ATC_BU3   ||
                        if ln < prev_line {                                                                          // | || [B.1] ATC_BU3A  ||
                            report.push_coded_error(                                                                 // | || [B.1] ATC_BU3B  ||
                                path, Some(ln), DIAG_OMNI_TABLET_STELE_OR_CLASS,                                     // | || [B.1] ATC_BU3C  ||
                                format!("Out-of-order structural banner '{marker}'"),                                // | || [B.1] ATC_BU3D  ||
                            );                                                                                       // | || [B.1] ATC_BU3E  ||
                        }                                                                                            // | || [B.1] ATC_BU3F  ||
                        prev_line = ln;                                                                              // | || [B.1] ATC_BU3G  ||
                    }                                                                                                // | || [B.1] ATC_BU3H  ||
                }                                                                                                    // | || [B.1] ATC_BULE  ||
            }                                                                                                        // | || [B.1] ATC_BU2E2 ||
        }                                                                                                            // | || [B.1] ATC_BUE   ||
    }                                                                                                                // | || [B.1] ATC_BME   ||
    if !text.contains("ROOM ") && (!scope.is_block_unit() || scope.has_block(3)) {                                   // | || [B.1] ATC_NR0   ||
        report.push_coded_error(                                                                                     // | || [B.1] ATC_NR1   ||
            path, None, DIAG_OMNI_TABLET_STELE_OR_CLASS,                                                             // | || [B.1] ATC_NR2   ||
            "Tablet vault contains no framed Inner Room (`ROOM X.Y`) section",                                       // | || [B.1] ATC_NR3   ||
        );                                                                                                           // | || [B.1] ATC_NR4   ||
    }                                                                                                                // | || [B.1] ATC_NRE   ||
    if scope.has_block(1) {                                                                                          // | || [B.1] ATC_WX0   ||
        let meta_end = text.find("BLOCK 2:").unwrap_or(text.len());                                                  // | || [B.1] ATC_WX1   ||
        let meta_slice = &text[..meta_end];                                                                          // | || [B.1] ATC_WX2   ||
        if !rules.wx_markers.iter().any(|m| meta_slice.contains(m.as_str())) {                                       // | || [B.1] ATC_WX3   ||
            report.push_coded_error(                                                                                 // | || [B.1] ATC_WX4   ||
                path, None, DIAG_OMNI_TABLET_STELE_OR_CLASS,                                                         // | || [B.1] ATC_WX5   ||
                "Block 1 missing W^X passivity marker (`wx_safe` or `pure_data`)",                                   // | || [B.1] ATC_WX6   ||
            );                                                                                                       // | || [B.1] ATC_WX7   ||
        }                                                                                                            // | || [B.1] ATC_WX8   ||
    }                                                                                                                // | || [B.1] ATC_WXE   ||
    if scope.has_block(1) {                                                                                          // | || [B.1] ATC_F1    ||
        audit_metadata_scoped(path, text, MetadataFileKind::Tablet, rules, scope, report);                           // | || [B.1] ATC_F1C   ||
    }                                                                                                                // | || [B.1] ATC_F1E   ||
    if scope.has_block(2) {                                                                                          // | || [B.1] ATC_F2    ||
        audit_opening_scoped(path, text, MetadataFileKind::Tablet, rules, scope, report);                            // | || [B.1] ATC_F2C   ||
    }                                                                                                                // | || [B.1] ATC_F2E   ||
    if scope.has_block(3) {                                                                                          // | || [B.1] ATC_F3    ||
        audit_body_scoped(path, text, MetadataFileKind::Tablet, rules, scope, report);                               // | || [B.1] ATC_F3C   ||
    }                                                                                                                // | || [B.1] ATC_F3E   ||
    if scope.has_block(4) {                                                                                          // | || [B.1] ATC_F4    ||
        audit_audit_scoped(path, text, MetadataFileKind::Tablet, rules, scope, report);                              // | || [B.1] ATC_F4C   ||
    }                                                                                                                // | || [B.1] ATC_F4E   ||
    if scope.has_block(5) {                                                                                          // | || [B.1] ATC_F5    ||
        audit_closing_scoped(path, text, MetadataFileKind::Tablet, rules, scope, report);                            // | || [B.1] ATC_F5C   ||
    }                                                                                                                // | || [B.1] ATC_F5E   ||
    let pcol = out.pillar_col;                                                                                       // | || [B.1] ATC_PC    ||
    report.push_trace(                                                                                               // | || [B.1] ATC_TR0   ||
        "tablet", path,                                                                                              // | || [B.1] ATC_TR1   ||
        format!(                                                                                                     // | || [B.1] ATC_TR2   ||
            "{} lines ({vc} cols, pillar@{pcol}, {} rooms, mask=0x{:02X})",                                          // | || [B.1] ATC_TR3   ||
            lines.len(), out.room_count, scope.present_mask(),                                                       // | || [B.1] ATC_TR4   ||
        ),                                                                                                           // | || [B.1] ATC_TR5   ||
    );                                                                                                               // | || [B.1] ATC_TRE   ||
}                                                                                                                    // | || [B.1] FN_ATCE   ||
/**
 * Audits a `.tablet` passive geometric data file using the given [`RuleSet`].
 *
 * # Arguments
 * - `path`: Logical or disk path of the `.tablet` file.
 * - `raw`: Raw file bytes to inspect.
 * - `rules`: Active [`RuleSet`] governing vault geometry and 5-Block rules.
 * - `report`: Mutable [`CheckReport`] collecting coded issues and trace output.
 *
 * # Returns
 * `()` after delegating cleanly to [`audit_tablet_content_scoped`] with [`ScopeMode::Auto`].
 *
 * # Panics & Invariants
 * Never panics.
 *
 * # Diagnostic & DAR Codes
 * - Propagates all `DIAG_OMNI_TABLET_*` (`0401`, `0403`) diagnostics identically.
 */                                                                                                                  // | || [B.1] DOC_ATR   ||
pub fn audit_tablet_content_with_rules(                                                                              // | || [B.1] FN_ATR    ||
    path: &Path, raw: &[u8], rules: &RuleSet, report: &mut CheckReport,                                              // | || [B.1] ATR_ARG   ||
) {                                                                                                                  // | || [B.1] ATR_SIG   ||
    audit_tablet_content_scoped(path, raw, rules, ScopeMode::Auto, report);                                          // | || [B.1] ATR_CALL  ||
}                                                                                                                    // | || [B.1] FN_ATRE   ||
/**
 * Audits a `.tablet` file using compiled Rev 5 default rules.
 *
 * # Arguments
 * - `path`: Logical or disk path of the `.tablet` file.
 * - `raw`: Raw file bytes to inspect.
 * - `report`: Mutable [`CheckReport`] collecting coded issues and trace output.
 *
 * # Returns
 * `()` after auditing against [`RuleSet::builtin_rev5`].
 *
 * # Panics & Invariants
 * Never panics.
 *
 * # Diagnostic & DAR Codes
 * - Propagates all `DIAG_OMNI_TABLET_*` (`0401`, `0403`) diagnostics identically.
 */                                                                                                                  // | || [B.1] DOC_AT    ||
pub fn audit_tablet_content(path: &Path, raw: &[u8], report: &mut CheckReport) {                                     // | || [B.1] FN_AT     ||
    let defaults = RuleSet::builtin_rev5();                                                                          // | || [B.1] AT_DEF    ||
    audit_tablet_content_with_rules(path, raw, &defaults, report);                                                   // | || [B.1] AT_CALL   ||
}                                                                                                                    // | || [B.1] FN_ATE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Companion `.toml` 1:1 Pairing Verifier | Z=0 PAIR_CHECK ]-----------------------------------+ || [B.2] PAIR      ||
// || | DOC: WHAT - Runs `audit_tablet_content_scoped` and verifies sibling `<stem>.toml` references on disk.           | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures whole `.tablet` data steles stay paired 1:1 with sibling `.toml` schemas (`0402`).          | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Skips single-block units and emits `DIAG_OMNI_TABLET_PAIR_PARITY` when sibling `.toml` is omitted.  | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `audit_tablet_with_pair_scoped`, `_with_rules` & Default Entry ([MIN/REQ]) ]----------------------- | || [B.2.1] PAIR    ||
// || | - - [ Group B.2.1.a: `audit_tablet_with_pair*` Public Pair API ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Runs [`audit_tablet_content_scoped`] and verifies companion `<stem>.toml` pairing on disk.
 *
 * # Arguments
 * - `path`: Disk path to the `.tablet` file.
 * - `raw`: Raw file bytes to inspect.
 * - `rules`: Active [`RuleSet`].
 * - `scope_mode`: Explicit [`ScopeMode`].
 * - `report`: Mutable [`CheckReport`] receiving any coded pairing errors.
 *
 * # Returns
 * `()` after running content and optional sibling `.toml` reference verification.
 *
 * # Panics & Invariants
 * Never panics; skips pairing check for block-unit fragments.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0402 | Tryte5 251/0xFB TrapParityCrc]`: Sibling `<stem>.toml` unreferenced.
 */                                                                                                                  // | || [B.2] DOC_APS   ||
pub fn audit_tablet_with_pair_scoped(                                                                                // | || [B.2] FN_APS    ||
    path: &Path, raw: &[u8], rules: &RuleSet, scope_mode: ScopeMode, report: &mut CheckReport,                       // | || [B.2] APS_ARG   ||
) {                                                                                                                  // | || [B.2] APS_SIG   ||
    audit_tablet_content_scoped(path, raw, rules, scope_mode, report);                                               // | || [B.2] APS_CALL  ||
    let raw_str = std::str::from_utf8(raw).unwrap_or("");                                                            // | || [B.2] APS_RS    ||
    if detect_audit_scope(path, raw_str, scope_mode).is_block_unit() { return; }                                     // | || [B.2] APS_BU    ||
    let sibling_toml = path.with_extension("toml");                                                                  // | || [B.2] APS_SIB   ||
    if sibling_toml.exists()                                                                                         // | || [B.2] APS_C0    ||
        && let Some(stem) = path.file_stem().and_then(|s| s.to_str())                                                // | || [B.2] APS_C1    ||
        && let Ok(text) = std::str::from_utf8(raw)                                                                   // | || [B.2] APS_C2    ||
    {                                                                                                                // | || [B.2] APS_C3    ||
        let expected_pair = format!("{stem}.toml");                                                                  // | || [B.2] APS_EXP   ||
        if !text.contains(&expected_pair) {                                                                          // | || [B.2] APS_MISS  ||
            report.push_coded_error(                                                                                 // | || [B.2] APS_E1    ||
                path, None, DIAG_OMNI_TABLET_PAIR_PARITY,                                                            // | || [B.2] APS_E2    ||
                format!("Sibling '{expected_pair}' exists but is unreferenced inside .tablet"),                      // | || [B.2] APS_E3    ||
            );                                                                                                       // | || [B.2] APS_E4    ||
        }                                                                                                            // | || [B.2] APS_ME    ||
    }                                                                                                                // | || [B.2] APS_CE    ||
}                                                                                                                    // | || [B.2] FN_APSE   ||
/**
 * Runs [`audit_tablet_with_pair_scoped`] under [`ScopeMode::Auto`] with custom rules.
 *
 * # Arguments
 * - `path`: Disk path to the `.tablet` file.
 * - `raw`: Raw file bytes to inspect.
 * - `rules`: Active [`RuleSet`].
 * - `report`: Mutable [`CheckReport`].
 *
 * # Returns
 * `()` after content and sibling `.toml` pairing audit.
 *
 * # Panics & Invariants
 * Never panics.
 *
 * # Diagnostic & DAR Codes
 * - Propagates `DIAG_OMNI_TABLET_0401..0403`.
 */                                                                                                                  // | || [B.2] DOC_APR   ||
pub fn audit_tablet_with_pair_with_rules(                                                                            // | || [B.2] FN_APR    ||
    path: &Path, raw: &[u8], rules: &RuleSet, report: &mut CheckReport,                                              // | || [B.2] APR_ARG   ||
) {                                                                                                                  // | || [B.2] APR_SIG   ||
    audit_tablet_with_pair_scoped(path, raw, rules, ScopeMode::Auto, report);                                        // | || [B.2] APR_CALL  ||
}                                                                                                                    // | || [B.2] FN_APRE   ||
/**
 * Runs companion `.toml` pair verification using compiled Rev 5 default rules.
 *
 * # Arguments
 * - `path`: Disk path to the `.tablet` file.
 * - `raw`: Raw file bytes to inspect.
 * - `report`: Mutable [`CheckReport`].
 *
 * # Returns
 * `()` after auditing against [`RuleSet::builtin_rev5`].
 *
 * # Panics & Invariants
 * Never panics.
 *
 * # Diagnostic & DAR Codes
 * - Propagates `DIAG_OMNI_TABLET_0401..0403`.
 */                                                                                                                  // | || [B.2] DOC_AP    ||
pub fn audit_tablet_with_pair(path: &Path, raw: &[u8], report: &mut CheckReport) {                                   // | || [B.2] FN_AP     ||
    let defaults = RuleSet::builtin_rev5();                                                                          // | || [B.2] AP_DEF    ||
    audit_tablet_with_pair_with_rules(path, raw, &defaults, report);                                                 // | || [B.2] AP_CALL   ||
}                                                                                                                    // | || [B.2] FN_APE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Verifier Status Evaluator | Z=0 GATE ]----------------------------------------+ || [B.3] GATE      ||
// || | DOC: WHAT - Evaluates Rev 5 and readiness into `TabletLeafStatus` (`Proceed/Rollback/Halt`).                    | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 triad gate and 16B Proof Sheet synthesis on one pure `const fn`.                    | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Checks `TABLET_TYPES_SEALED`, `TABLET_SCAN_SEALED`, `rev == 5` & `ready`.                           | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `eval_tablet_verify_status` Pure Evaluator ([MIN/REQ]) ]------------------------------------------- | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_tablet_verify_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Evaluates [`TabletLeafStatus`] for `tablet::verify` from ABI revision and readiness flag.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 * - `ready`: `true` when `tablet_self_audit()` passed all positive and negative probes.
 *
 * # Returns
 * - [`TabletLeafStatus::Halt`] (`-2`) if lower leaves are unsealed or `rev != 5`.
 * - [`TabletLeafStatus::Rollback`] (`-1`) if `ready` is `false`.
 * - [`TabletLeafStatus::Proceed`] (`+1`) otherwise.
 *
 * # Panics & Invariants
 * Pure `const fn` with zero allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`: Returned on ABI revision or lower-leaf drift.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_tablet_verify_status(rev: u32, ready: bool) -> TabletLeafStatus {                                  // | || [B.3] FN_EV     ||
    if TABLET_TYPES_SEALED != 1 || TABLET_SCAN_SEALED != 1                                                           // | || [B.3] EV_C1A    ||
        || rev != TABLET_VERIFY_INTERFACE_REV                                                                        // | || [B.3] EV_C1B    ||
    {                                                                                                                // | || [B.3] EV_C1C    ||
        TabletLeafStatus::Halt                                                                                       // | || [B.3] EV_H      ||
    } else if !ready {                                                                                               // | || [B.3] EV_C2     ||
        TabletLeafStatus::Rollback                                                                                   // | || [B.3] EV_R      ||
    } else {                                                                                                         // | || [B.3] EV_C3     ||
        TabletLeafStatus::Proceed                                                                                  // ==| || [B.3] EV_P      ||
    }                                                                                                                // | || [B.3] EV_END    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - + || [B.4] CONTRACT  ||
// ||   : For Everyday Builders: Reports broken `.tablet` walls, missing rooms, and missing `.toml` pairs cleanly.      : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Preserves `audit_tablet_*` with coded `DIAG_OMNI_TABLET_0401..0403` tickets.     : || [B.4] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Pure `rust_body.lib` Wing-7C leaf (`subsystems=3`, zero tests).         : || [B.4] ENGINE    ||
// ||   : @body_contract class=rust_body.lib | subsystems=3 | zero_deps=true | zero_unsafe=true | no_leak=true          : || [B.4] CONTR_1   ||
// ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=3 | groups=3                                : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | `tablet::verify` QA     | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Calipers | [A.2] Self-Audit | [A.3] Triad | [A.4] Tests | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX (class=rust_audit.lib | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ATRIUM ]-------------------+ || [MIN/REQ] A.0   ||
// || | - [A.1] [VERIFY]   Calipers    : Compile-time pins for `types`/`scan` seals, Rev 5, `0x04` & POD ABI sizes.     | || [A.0] STEP_1    ||
// || | - [A.2] [VALIDATE] Self-Audit  : `build_valid_140_sample_tablet` & `tablet_self_audit` (100/143/Mode A & B).    | || [A.0] STEP_2    ||
// || | - [A.3] [TRIAD]    Triad Gate  : `tablet_verify_triad_gate` & O(1) `DAR_MAP` for `tablet::verify`.              | || [A.0] STEP_3    ||
// || | - [A.4] [UNIT]     Unit Suite  : Four-Section tests including live `templates/tablet/` 5/5 `+1:STANDARD` check. | || [A.0] STEP_4    ||
// || | - [A.5] [PROOF]    Proof Sheet : 1x executable `tablet_verify_proof_sheet` synthesizing 16B Proof Sheet (`0x04`)| || [A.0] STEP_5    ||
// || | - [A.6] [WHY]      Contract    : Tri-Audience WHY + `@audit_contract` sealing Block 4.                          | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 VERIFY ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks `TABLET_TYPES_SEALED`, `TABLET_SCAN_SEALED`, Rev 5, `0x04` & 1B/12B/16B POD sizes.            | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops compilation immediately if lower leaves or POD ABI layout drift.                              | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Six zero-cost `const _: () = assert!(...)` assertions verified before runtime.                      | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Pins & C-ABI Layout Assertions ([MIN/REQ]) ]------------------------------------------------ | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Compile-Time `tablet::verify` Calipers ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(TABLET_TYPES_SEALED == 1 && TABLET_SCAN_SEALED == 1);                                        // ==| || [A.1] LWR_PIN   ||
const _: () = assert!(TABLET_VERIFY_INTERFACE_REV == 5 && TABLET_VERIFY_BATON_BIT == 0x04);                        // ==| || [A.1] REV_PIN   ||
const _: () = assert!(!TABLET_VERIFY_MODULE_ID.is_empty());                                                        // ==| || [A.1] ID_PIN    ||
const _: () = assert!(core::mem::size_of::<TabletLeafStatus>() == 1);                                              // ==| || [A.1] ENM_PIN   ||
const _: () = assert!(core::mem::size_of::<TabletVerifyFlightCard>() == 12);                                       // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<TabletVerifyProofSheet>() == 16);                                       // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (143-Col Fixture & Self-Audit) | Z=0 VALIDATE ]----------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Synthesizes Mode-A/B-safe 143-col sample vault & runs `tablet_self_audit()`.                        | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Verifies 100-col & 143-col golden vaults, identity extraction & fault inversion cleanly.            | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Uses Track 3 witnesses when available and degrades gracefully in Mode B without `cipher.rs`.        | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: `build_valid_140_sample_tablet` & `tablet_self_audit` ([MIN/REQ]) ]-------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: 143-Col Sample Vault & `tablet_self_audit` ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Synthesizes a valid Option A 143-col 5-Block `.tablet` vault in memory (Mode A & Mode B safe).
 *
 * # Arguments
 * None (loads public-domain Proverbs witnesses from Track 3 when present, else static fallback).
 *
 * # Returns
 * Valid 143-col `.tablet` vault string sealed with ALGO-02 V2 when local Mode A cipher exists.
 *
 * # Panics & Invariants
 * Uses static fallback witnesses when Track 3 store is absent; safe under both Mode A and Mode B.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`: Exercised directly by [`tablet_self_audit`].
 */                                                                                                                  // | || [A.2] DOC_B14   ||
fn build_valid_140_sample_tablet() -> String {                                                                       // | || [A.2] FN_B14    ||
    let cap = format!("+{}+", "=".repeat(141));                                                                      // | || [A.2] B14_CP    ||
    let tjoint = format!("+{}+{}+", "=".repeat(121), "=".repeat(19));                                                // | || [A.2] B14_TJ    ||
    let row = |court: &str, gut: &str| format!("|| {:<118} || {:<15} ||\n", court, gut);                             // | || [A.2] B14_RW    ||
    let box_open = |title: &str| {                                                                                   // | || [A.2] B14_BO0   ||
        let p = format!("+---[ {title} ]");                                                                          // | || [A.2] B14_BO1   ||
        format!("{p}{}+", "-".repeat(117usize.saturating_sub(p.len())))                                              // | || [A.2] B14_BO2   ||
    };                                                                                                               // | || [A.2] B14_BOE   ||
    let box_row = |txt: &str| format!("| {:<114} |", txt);                                                           // | || [A.2] B14_BR    ||
    let box_close = format!("+{}+", "-".repeat(116));                                                                // | || [A.2] B14_BC    ||
    let sanc_open = |title: &str| {                                                                                  // | || [A.2] B14_SO0   ||
        let mut s = format!("  + - [ {title} ]");                                                                    // | || [A.2] B14_SO1   ||
        while s.len() + 2 <= 117 { s.push_str(" -"); }                                                               // | || [A.2] B14_SO2   ||
        while s.len() < 117 { s.push(' '); }                                                                         // | || [A.2] B14_SO3   ||
        s.push('+');                                                                                                 // | || [A.2] B14_SO4   ||
        s                                                                                                            // | || [A.2] B14_SO5   ||
    };                                                                                                               // | || [A.2] B14_SOE   ||
    let sanc_row = |txt: &str| format!("  : {:<112} :", txt);                                                        // | || [A.2] B14_SR    ||
    let sanc_close = format!("  + - -{} -+", " -".repeat(54));                                                       // | || [A.2] B14_SC    ||
    let tbl_sep = format!(                                                                                           // | || [A.2] B14_TS0   ||
        "+{}+{}+{}+{}+{}+{}+",                                                                                       // | || [A.2] B14_TS1   ||
        "-".repeat(10), "-".repeat(10), "-".repeat(10),                                                              // | || [A.2] B14_TS2A  ||
        "-".repeat(10), "-".repeat(10), "-".repeat(61),                                                              // | || [A.2] B14_TS2B  ||
    );                                                                                                               // | || [A.2] B14_TSE   ||
    let mut out = String::new();                                                                                     // | || [A.2] B14_OUT   ||
    let tag_line = |k: &str, v: &str| row(&box_row(&format!("{k:<16}{v}")), "[META]");                               // | || [A.2] B14_TL    ||
    out.push_str(&cap);                                                                                              // | || [A.2] B14_01    ||
    out.push('\n');                                                                                                  // | || [A.2] B14_02    ||
    out.push_str(&row(                                                                                               // | || [A.2] B14_03A   ||
        "BLOCK 1: METADATA BLOCK ( Z=+1 Outer Court | Sample 143-Col )", "[STAGE 1]",                                // | || [A.2] B14_03B   ||
    ));                                                                                                              // | || [A.2] B14_03    ||
    out.push_str(&row(&box_open("ROOM 1.1: M.1: SOVEREIGN METADATA (Z=0 / wx_safe)"), "[M.1]"));                     // | || [A.2] B14_04    ||
    for (k, v) in [                                                                                                  // | || [A.2] B14_TG0   ||
        ("@project", "OmniCode"), ("@file", "data/abi/demo.tablet"),                                                 // | || [A.2] B14_TG1   ||
        ("@id", "omnicode.track0.data.abi.demo.tablet"), ("@layer", "Track 0"),                                      // | || [A.2] B14_TG2   ||
        ("@archetype", "data_contract"), ("@version", "0.1.3-dev"), ("@coordinate", "13%"),                          // | || [A.2] B14_TG3   ||
        ("@interface_rev", "Rev 5"), ("@created", "2026-11-22"), ("@updated", "2026-11-24"),                         // | || [A.2] B14_TG4   ||
        ("@author", "CreativeWorkzStudio LLC"),                                                                      // | || [A.2] B14_TG5A  ||
        ("@repository", "https://github.com/Novaking34/OmniCode"),                                                   // | || [A.2] B14_TG5B  ||
        ("@system", "OmniCode Hardware Schema"), ("@role", "Demo 143-col Option A contract vault"),                  // | || [A.2] B14_TG6   ||
        ("@maturity", "Rev 5 Standardized"), ("@chassis", "pure_data_wx_safe"),                                      // | || [A.2] B14_TG7   ||
        ("@scale", "O(1) table lookup"), ("@seams", "in:demo.toml | out:Track 0 readers"),                           // | || [A.2] B14_TG8   ||
        ("@invariants", "M.2: File  M.3: State  M.4: Craft"), ("@wx_safe", "true"),                                  // | || [A.2] B14_TG9   ||
    ] { out.push_str(&tag_line(k, v)); }                                                                             // | || [A.2] B14_TGE   ||
    out.push_str(&row(                                                                                               // | || [A.2] B14_M50   ||
        &box_row("M.5: Physics  M.6: Purpose  M.7: Everyday Builders & Systems Architects"),                         // | || [A.2] B14_M51A  ||
        "[M.5..M.7]",                                                                                                // | || [A.2] B14_M51B  ||
    ));                                                                                                              // | || [A.2] B14_M5E   ||
    out.push_str(&row(                                                                                               // | || [A.2] B14_W0    ||
        &box_row("For Everyday Builders: static lookup sheet. For Systems: W^X vault."), "[WHY]",                    // | || [A.2] B14_W1    ||
    ));                                                                                                              // | || [A.2] B14_WE    ||
    out.push_str(&row(&box_close, "[CLOSE 1.1]"));                                                                   // | || [A.2] B14_C11   ||
    let fb_kjv = || crate::scripture::LoadedWitness {                                                                // | || [A.2] B14_FK0   ||
        reference: "Proverbs 22:28".into(),                                                                          // | || [A.2] B14_FK1   ||
        text: "Remove not the ancient landmark, which thy fathers have set.".into(),                                 // | || [A.2] B14_FK2   ||
        coord: crate::scripture::coord_from_ordinal(17034),                                                          // | || [A.2] B14_FK3   ||
    };                                                                                                               // | || [A.2] B14_FKE   ||
    let fb_web = || crate::scripture::LoadedWitness {                                                                // | || [A.2] B14_FW0   ||
        reference: "Proverbs 24:3".into(),                                                                           // | || [A.2] B14_FW1   ||
        text: concat!(                                                                                               // | || [A.2] B14_FW2   ||
            "Through wisdom a house is built; ", "by understanding it is established;",                              // | || [A.2] B14_FW3   ||
        ).into(),                                                                                                    // | || [A.2] B14_FW4   ||
        coord: crate::scripture::coord_from_ordinal(17080),                                                          // | || [A.2] B14_FW5   ||
    };                                                                                                               // | || [A.2] B14_FWE   ||
    let (kjv_w, web_w) = if let Some(root) = crate::scripture::discover_scripture_root() {                           // | || [A.2] B14_WT0   ||
        (                                                                                                            // | || [A.2] B14_WT1   ||
            crate::scripture::load_witness_from_store(&root, "KJV", "Proverbs 22:28")                                // | || [A.2] B14_WT2A  ||
                .unwrap_or_else(|_| fb_kjv()),                                                                       // | || [A.2] B14_WT2B  ||
            crate::scripture::load_witness_from_store(&root, "WEB", "Proverbs 24:3")                                 // | || [A.2] B14_WT3A  ||
                .unwrap_or_else(|_| fb_web()),                                                                       // | || [A.2] B14_WT3B  ||
        )                                                                                                            // | || [A.2] B14_WT4   ||
    } else { (fb_kjv(), fb_web()) };                                                                                 // | || [A.2] B14_WTE   ||
    let principle = "Balanced weights anchor hardware tables cleanly.";                                              // | || [A.2] B14_PR    ||
    let file_id = "omnicode.track0.data.abi.demo.tablet";                                                            // | || [A.2] B14_FID   ||
    let group_tag = "track0.data.abi";                                                                               // | || [A.2] B14_GRP   ||
    let (third_w, third_text) = if !crate::scripture::is_local_cipher_available() {                                  // | || [A.2] B14_3K0   ||
        (                                                                                                            // | || [A.2] B14_3K1   ||
            crate::scripture::ThirdKeyWitness {                                                                      // | || [A.2] B14_3K2   ||
                mode: crate::scripture::SealMode::Open, plane: "WEB".into(), ordinal: 15994,                         // | || [A.2] B14_3K3   ||
                reference: "Psalm 119:105".into(),                                                                   // | || [A.2] B14_3K4A  ||
                coord: crate::scripture::coord_from_ordinal(15994),                                                  // | || [A.2] B14_3K4B  ||
                variant_sentinel: None, prelock_signal: None, txt_path: None,                                        // | || [A.2] B14_3K5   ||
            },                                                                                                       // | || [A.2] B14_3K6   ||
            "Your word is a lamp to my feet, and a light for my path.".into(),                                       // | || [A.2] B14_3K7   ||
        )                                                                                                            // | || [A.2] B14_3K8   ||
    } else if let Some(root) = crate::scripture::discover_scripture_root() {                                         // | || [A.2] B14_3KA   ||
        let tw = crate::scripture::derive_third_key_witness(                                                         // | || [A.2] B14_3KB   ||
            &root, &kjv_w, &web_w, file_id, group_tag, principle, crate::scripture::SealMode::Open,                  // | || [A.2] B14_3KC   ||
        ).unwrap();                                                                                                  // | || [A.2] B14_3KD   ||
        let tt = crate::scripture::load_third_key_text(&root, &tw).unwrap();                                         // | || [A.2] B14_3KE   ||
        (tw, tt)                                                                                                     // | || [A.2] B14_3KF   ||
    } else {                                                                                                         // | || [A.2] B14_3KG   ||
        crate::scripture::derive_third_key_offline(                                                                  // | || [A.2] B14_3KH   ||
            &kjv_w, &web_w, file_id, group_tag, principle, crate::scripture::SealMode::Open,                         // | || [A.2] B14_3KI   ||
        ).unwrap()                                                                                                   // | || [A.2] B14_3KJ   ||
    };                                                                                                               // | || [A.2] B14_3KEND ||
    let placeholder_seal = concat!(                                                                                  // | || [A.2] B14_PS0   ||
        "OMNI-SEAL-V2:O:000000000000000000000000:",                                                                  // | || [A.2] B14_PS1   ||
        "000000000000000000000000000000000000000000000000",                                                          // | || [A.2] B14_PS2   ||
    );                                                                                                               // | || [A.2] B14_PSE   ||
    out.push_str(&row(&sanc_open("ROOM 1.2: M.8: SEAL SANCTUARY (Z=-1)"), "[M.8]"));                                 // | || [A.2] B14_S01   ||
    out.push_str(&row(&sanc_row("PURPOSE & ARCHITECTURAL ROLE:"), "[PURPOSE]"));                                     // | || [A.2] B14_S02   ||
    out.push_str(&row(                                                                                               // | || [A.2] B14_S03   ||
        &sanc_row("For Everyday Builders: static lookup sheet. For Systems Architects: W^X."),                       // | || [A.2] B14_S04A  ||
        "[WHY]",                                                                                                     // | || [A.2] B14_S04B  ||
    ));                                                                                                              // | || [A.2] B14_S05   ||
    out.push_str(&row(&sanc_row("@scripture_kjv Proverbs 22:28"), "[KJV]"));                                         // | || [A.2] B14_S06   ||
    out.push_str(&row(&sanc_row(&format!("KJV: \"{}\"", kjv_w.text)), "[KJV]"));                                     // | || [A.2] B14_S07   ||
    out.push_str(&row(&sanc_row("@scripture_web Proverbs 24:3"), "[WEB]"));                                          // | || [A.2] B14_S08   ||
    out.push_str(&row(&sanc_row(&format!("WEB: \"{}\"", web_w.text)), "[WEB]"));                                     // | || [A.2] B14_S09   ||
    out.push_str(&row(&sanc_row(&format!("@principle \"{principle}\"")), "[PRINC]"));                                // | || [A.2] B14_S10   ||
    out.push_str(&row(&sanc_row(&format!("@scripture_seal {placeholder_seal}")), "[SEAL]"));                         // | || [A.2] B14_S11   ||
    out.push_str(&row(&sanc_row("@group track0.data.abi"), "[GROUP]"));                                              // | || [A.2] B14_S12   ||
    out.push_str(&row(&sanc_close, "[CLOSE 1.2]"));                                                                  // | || [A.2] B14_S13   ||
    out.push_str(&tjoint);                                                                                           // | || [A.2] B14_S14   ||
    out.push('\n');                                                                                                  // | || [A.2] B14_S15   ||
    out.push_str(&row(                                                                                               // | || [A.2] B14_B20   ||
        "BLOCK 2: OPENING BLOCK ( Z=+1 Outer Court | V-SPACE | OPENING --> BODY )", "[STAGE 2]",                     // | || [A.2] B14_B21   ||
    ));                                                                                                              // | || [A.2] B14_B22   ||
    out.push_str(&row(&box_open("ROOM 2.1: O.1: SCHEMA IDENTITY [schema] (Z=0)"), "[O.1]"));                         // | || [A.2] B14_B23   ||
    out.push_str(&row(                                                                                               // | || [A.2] B14_B24   ||
        &box_row("id : omnicode.track0.data.abi.demo | name : demo | toml_pair : demo.toml"),                        // | || [A.2] B14_B25A  ||
        "[SCHEMA]",                                                                                                  // | || [A.2] B14_B25B  ||
    ));                                                                                                              // | || [A.2] B14_B26   ||
    out.push_str(&row(                                                                                               // | || [A.2] B14_B27   ||
        &box_row("O.2: Policy | python_allowed : false | allow_global_egress : false"), "[O.2]",                     // | || [A.2] B14_B28   ||
    ));                                                                                                              // | || [A.2] B14_B29   ||
    out.push_str(&row(                                                                                               // | || [A.2] B14_B2A   ||
        &box_row("@intake_posture phase=t0_standing | mode=passive | python_allowed=false"),                         // | || [A.2] B14_B2BA  ||
        "[POSTURE]",                                                                                                 // | || [A.2] B14_B2BB  ||
    ));                                                                                                              // | || [A.2] B14_B2C   ||
    out.push_str(&row(                                                                                               // | || [A.2] B14_B2D   ||
        &box_row("O.3: Boundaries | zero_brick_probes : false | Outputs: static slices"), "[O.3]",                   // | || [A.2] B14_B2E   ||
    ));                                                                                                              // | || [A.2] B14_B2F   ||
    out.push_str(&row(                                                                                               // | || [A.2] B14_B2G   ||
        &box_row("O.4: Inputs 140-col lines | O.5: For Everyday: vestibule. For Systems: W^X"),                      // | || [A.2] B14_B2HA  ||
        "[O.4/O.5]",                                                                                                 // | || [A.2] B14_B2HB  ||
    ));                                                                                                              // | || [A.2] B14_B2I   ||
    out.push_str(&row(&box_close, "[CLOSE 2.1]"));                                                                   // | || [A.2] B14_B2J   ||
    out.push_str(&row(&sanc_open("ROOM 2.2: O.6: STOP GATE (Z=-1)"), "[O.6]"));                                      // | || [A.2] B14_B2K   ||
    out.push_str(&row(&sanc_row("Stops on exec shebang or unsealed data."), "[Z=-1]"));                              // | || [A.2] B14_B2L   ||
    out.push_str(&row(&sanc_close, "[CLOSE 2.2]"));                                                                  // | || [A.2] B14_B2M   ||
    out.push_str(&tjoint);                                                                                           // | || [A.2] B14_B2N   ||
    out.push('\n');                                                                                                  // | || [A.2] B14_B2O   ||
    out.push_str(&row("BLOCK 3: BODY BLOCK ( Z=+1 | EXEC | BODY --> AUDIT )", "[STAGE 3]"));                         // | || [A.2] B14_B30   ||
    out.push_str(&row(&box_open("ROOM 3.0: B.0: SUMMARY & CONTRACT (Z=0)"), "[B.0]"));                               // | || [A.2] B14_B31   ||
    out.push_str(&row(                                                                                               // | || [A.2] B14_B32   ||
        &box_row("@body_contract archetype=data_contract|records=1|no_leak=true"), "[CONTRACT]",                     // | || [A.2] B14_B33   ||
    ));                                                                                                              // | || [A.2] B14_B34   ||
    out.push_str(&row(                                                                                               // | || [A.2] B14_B35   ||
        &box_row("For Everyday Builders: static table. For Systems Architects: fixed lanes."),                       // | || [A.2] B14_B36A  ||
        "[WHY]",                                                                                                     // | || [A.2] B14_B36B  ||
    ));                                                                                                              // | || [A.2] B14_B37   ||
    out.push_str(&row(&box_close, "[CLOSE 3.0]"));                                                                   // | || [A.2] B14_B38   ||
    out.push_str(&row(&box_open("ROOM 3.1: B.1: REGISTERS (Z=0)"), "[B.1]"));                                        // | || [A.2] B14_B39   ||
    out.push_str(&row(&box_row("IDX | TRIB | CODE | NAME | PLANE | GROUP"), "[HDR]"));                               // | || [A.2] B14_B3A   ||
    out.push_str(&row(&tbl_sep, "[DIV]"));                                                                           // | || [A.2] B14_B3B   ||
    out.push_str(&row(&box_row("+14 | +--  | P+14 | tmp5 | pos   | tmp"), "[REC]"));                                 // | || [A.2] B14_B3C   ||
    out.push_str(&row(&box_close, "[CLOSE 3.1]"));                                                                   // | || [A.2] B14_B3D   ||
    out.push_str(&row(&sanc_open("ROOM 3.2: SANCTUARY INVARIANT (Z=-1)"), "[Z=-1]"));                                // | || [A.2] B14_B3E   ||
    out.push_str(&row(&sanc_row("No heap allocation or active dispatch."), "[INV]"));                                // | || [A.2] B14_B3F   ||
    out.push_str(&row(&sanc_close, "[CLOSE 3.2]"));                                                                  // | || [A.2] B14_B3G   ||
    out.push_str(&tjoint);                                                                                           // | || [A.2] B14_B3H   ||
    out.push('\n');                                                                                                  // | || [A.2] B14_B3I   ||
    out.push_str(&row("BLOCK 4: AUDIT BLOCK ( Z=+1 | T4 Gate | AUDIT --> CLOSING )", "[STAGE 4]"));                  // | || [A.2] B14_B40   ||
    out.push_str(&row(&box_open("ROOM 4.1: S.1..S.4 DATA INVARIANTS (Z=0)"), "[S.1..S.4]"));                         // | || [A.2] B14_B41   ||
    out.push_str(&row(                                                                                               // | || [A.2] B14_B42   ||
        &box_row("@audit_contract tiers=1,2,3,4|max_errors=0|no_leak=true"), "[CONTRACT]",                           // | || [A.2] B14_B43   ||
    ));                                                                                                              // | || [A.2] B14_B44   ||
    out.push_str(&row(                                                                                               // | || [A.2] B14_B45   ||
        &box_row("For Everyday Builders: 4 inspection gates. For Systems QA: T1..T4 checks."),                       // | || [A.2] B14_B46A  ||
        "[WHY]",                                                                                                     // | || [A.2] B14_B46B  ||
    ));                                                                                                              // | || [A.2] B14_B47   ||
    out.push_str(&row(                                                                                               // | || [A.2] B14_B48   ||
        &box_row("(S.1) always_pass: true | (S.2) never_fail: true | (S.3) ascii_only : true"),                      // | || [A.2] B14_B49A  ||
        "[T4]",                                                                                                      // | || [A.2] B14_B49B  ||
    ));                                                                                                              // | || [A.2] B14_B4A   ||
    out.push_str(&row(&box_row("(S.4) exec_lines : 0 | zero_heap : true"), "[S.4]"));                                // | || [A.2] B14_B4B   ||
    out.push_str(&row(&box_close, "[CLOSE 4.1]"));                                                                   // | || [A.2] B14_B4C   ||
    out.push_str(&row(&sanc_open("ROOM 4.2: ROLLBACK SANCTUARY (Z=-1)"), "[Z=-1]"));                                 // | || [A.2] B14_B4D   ||
    out.push_str(&row(&sanc_row("T1..T4 verify exact width and zero exec opcodes."), "[Z=-1]"));                     // | || [A.2] B14_B4E   ||
    out.push_str(&row(&sanc_close, "[CLOSE 4.2]"));                                                                  // | || [A.2] B14_B4F   ||
    out.push_str(&tjoint);                                                                                           // | || [A.2] B14_B4G   ||
    out.push('\n');                                                                                                  // | || [A.2] B14_B4H   ||
    out.push_str(&row(                                                                                               // | || [A.2] B14_B50   ||
        "BLOCK 5: CLOSING BLOCK ( Z=+1 | 4-Position Relay | CLOSING --> CONSUMERS )", "[STAGE 5]",                   // | || [A.2] B14_B51   ||
    ));                                                                                                              // | || [A.2] B14_B52   ||
    out.push_str(&row(&box_open("ROOM 5.1: C.1: HANDSHAKE & SEAL (Z=0)"), "[C.1]"));                                 // | || [A.2] B14_B53   ||
    out.push_str(&row(                                                                                               // | || [A.2] B14_B54   ||
        &box_row("@closing_contract positions=halt,await,proceed,rollback|third_key=true"),                          // | || [A.2] B14_B55A  ||
        "[CONTRACT]",                                                                                                // | || [A.2] B14_B55B  ||
    ));                                                                                                              // | || [A.2] B14_B56   ||
    out.push_str(&row(                                                                                               // | || [A.2] B14_B57   ||
        &box_row("C.2: For Everyday Builders: sign-off. C.3: For Systems Engineers: exit."),                         // | || [A.2] B14_B58A  ||
        "[WHY]",                                                                                                     // | || [A.2] B14_B58B  ||
    ));                                                                                                              // | || [A.2] B14_B59   ||
    out.push_str(&row(                                                                                               // | || [A.2] B14_B5A   ||
        &box_row("halt : fracture | await : pending | proceed : clean | rollback : bad_row"),                        // | || [A.2] B14_B5BA  ||
        "[POSITIONS]",                                                                                               // | || [A.2] B14_B5BB  ||
    ));                                                                                                              // | || [A.2] B14_B5C   ||
    out.push_str(&row(&box_row("C.4: Verdict Handshake & Baton Delivery"), "[C.4]"));                                // | || [A.2] B14_B5D   ||
    out.push_str(&row(                                                                                               // | || [A.2] B14_B5E   ||
        &box_row("t4_state : +1:STANDARD | downstream_consumers : [Track 0]"), "[READY]",                            // | || [A.2] B14_B5F   ||
    ));                                                                                                              // | || [A.2] B14_B5G   ||
    out.push_str(&row(&box_close, "[CLOSE 5.1]"));                                                                   // | || [A.2] B14_B5H   ||
    out.push_str(&row(&sanc_open("ROOM 5.2: 3RD KEY SANCTUARY (Z=-1)"), "[Z=-1]"));                                  // | || [A.2] B14_B5I   ||
    let third_hdr = format!(                                                                                         // | || [A.2] B14_B5J0  ||
        "@scripture_third_key {} (open:WEB) [{}]", third_w.reference, third_w.coord.label,                           // | || [A.2] B14_B5J1  ||
    );                                                                                                               // | || [A.2] B14_B5J   ||
    out.push_str(&row(&sanc_row(&third_hdr), "[3RD KEY]"));                                                          // | || [A.2] B14_B5K   ||
    let quote_line = format!("\"{third_text}\"");                                                                    // | || [A.2] B14_B5L   ||
    let quote_short = if quote_line.len() > 110 {                                                                    // | || [A.2] B14_B5M   ||
        format!("{}...\"", &quote_line[..106])                                                                       // | || [A.2] B14_B5N   ||
    } else { quote_line };                                                                                           // | || [A.2] B14_B5O   ||
    out.push_str(&row(&sanc_row(&quote_short), "[VERSE]"));                                                          // | || [A.2] B14_B5P   ||
    out.push_str(&row(&sanc_close, "[CLOSE 5.2]"));                                                                  // | || [A.2] B14_B5Q   ||
    out.push_str(&cap);                                                                                              // | || [A.2] B14_B5R   ||
    out.push('\n');                                                                                                  // | || [A.2] B14_B5S   ||
    if !crate::scripture::is_local_cipher_available() { return out; }                                                // | || [A.2] B14_MB    ||
    let shape = crate::scripture::compute_file_shape_digest("tablet", Some(&out));                                   // | || [A.2] B14_SH    ||
    let tok = crate::scripture::seal_metadata_payload_v2(                                                            // | || [A.2] B14_TK0   ||
        &kjv_w, &web_w, &third_w, &third_text, file_id, group_tag, principle, &shape,                                // | || [A.2] B14_TK1   ||
    ).unwrap();                                                                                                      // | || [A.2] B14_TK2   ||
    out.replacen(placeholder_seal, &tok.token, 1)                                                                  // ==| || [A.2] B14_RET   ||
}                                                                                                                    // | || [A.2] FN_B14E   ||
/**
 * Executes O(1) pure in-memory verification of `.tablet` collider and W^X gates.
 *
 * # Arguments
 * None (evaluates synthetic 100-col and 143-col probes in memory with zero disk writes).
 *
 * # Returns
 * `Ok(())` when roof width, 100-col & 143-col probes, identity extraction & fault inversion hold.
 *
 * # Errors
 * Returns a static `[E-OMNI-0404]` diagnostic string if any positive or negative probe fails.
 *
 * # Panics & Invariants
 * Pure in-memory audit; never panics or writes to disk.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`: Returned if any self-audit probe fails.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn tablet_self_audit() -> Result<(), &'static str> {                                                             // | || [A.2] FN_SA     ||
    if expected_vault_roof().len() != TABLET_VAULT_COLS {                                                            // | || [A.2] SA_C0     ||
        return Err("[E-OMNI-0404] tablet self-audit failed: roof length != TABLET_VAULT_COLS");                      // | || [A.2] SA_E0     ||
    }                                                                                                                // | || [A.2] SA_C0E    ||
    let valid = build_valid_sample_tablet();                                                                         // | || [A.2] SA_V1     ||
    let mut ok_report = CheckReport::default();                                                                      // | || [A.2] SA_R1     ||
    audit_tablet_content(Path::new("probe.ok.tablet"), valid.as_bytes(), &mut ok_report);                            // | || [A.2] SA_A1     ||
    if ok_report.verdict() != T4Verdict::Proceed {                                                                   // | || [A.2] SA_C1     ||
        return Err("[E-OMNI-0404] tablet self-audit failed: valid 100-col probe rejected");                          // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_C1E    ||
    let valid_140 = build_valid_140_sample_tablet();                                                                 // | || [A.2] SA_V2     ||
    let mut ok_140 = CheckReport::default();                                                                         // | || [A.2] SA_R2     ||
    audit_tablet_content(Path::new("probe140.ok.tablet"), valid_140.as_bytes(), &mut ok_140);                        // | || [A.2] SA_A2     ||
    if ok_140.verdict() != T4Verdict::Proceed {                                                                      // | || [A.2] SA_C2     ||
        return Err("[E-OMNI-0404] tablet self-audit failed: valid 143-col probe rejected");                          // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_C2E    ||
    let id_got = extract_tablet_data_identity(valid_140.as_bytes()).map(|i| i.id);                                   // | || [A.2] SA_ID     ||
    if id_got != Some("omnicode.track0.data.abi.demo".to_string()) {                                                 // | || [A.2] SA_C3     ||
        return Err("[E-OMNI-0404] tablet self-audit failed: 143-col Block 2 schema id drifted");                     // | || [A.2] SA_E3     ||
    }                                                                                                                // | || [A.2] SA_C3E    ||
    let width_broken = valid.replacen("BOUNDS", "BND", 1);                                                           // | || [A.2] SA_WB     ||
    let mut wr = CheckReport::default();                                                                             // | || [A.2] SA_R3     ||
    audit_tablet_content(Path::new("probe.width.tablet"), width_broken.as_bytes(), &mut wr);                         // | || [A.2] SA_A3     ||
    if wr.verdict() != T4Verdict::Rollback {                                                                         // | || [A.2] SA_C4     ||
        return Err("[E-OMNI-0404] tablet self-audit failed: 97-col collider fracture escaped");                      // | || [A.2] SA_E4     ||
    }                                                                                                                // | || [A.2] SA_C4E    ||
    let missing_wx = valid.replacen("wx_safe", "unknown", 1);                                                        // | || [A.2] SA_WX     ||
    let mut wxr = CheckReport::default();                                                                            // | || [A.2] SA_R4     ||
    audit_tablet_content(Path::new("probe.nowx.tablet"), missing_wx.as_bytes(), &mut wxr);                           // | || [A.2] SA_A4     ||
    if wxr.verdict() != T4Verdict::Rollback {                                                                        // | || [A.2] SA_C5     ||
        return Err("[E-OMNI-0404] tablet self-audit failed: missing Block 1 W^X escaped");                           // | || [A.2] SA_E5     ||
    }                                                                                                                // | || [A.2] SA_C5E    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate & Tryte5 DAR Ledger | Z=0 TRIAD ]----------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `tablet_verify_triad_gate(rev)` and pins `DAR_MAP` for `tablet::verify`.                       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) on revision drift or self-audit fault before releasing `0x04`.                | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `tablet_self_audit()` then `eval_tablet_verify_status(rev, true)`.                            | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `tablet_verify_triad_gate` & O(1) DAR Fault Map ([STD]) ]------------------------------------------ | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `tablet_verify_triad_gate` & O(1) `DAR_MAP` ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// || | DAR_MAP  : A.1=O.3_pins_12B@R20 | A.2=tablet_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5            | || [A.3] DAR_MAP   ||
/**
 * Runs the Wing-7C `tablet::verify` Signal Triad gate for revision `rev`.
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
pub fn tablet_verify_triad_gate(rev: u32) -> TabletLeafStatus {                                                      // | || [A.3] FN_TG     ||
    if tablet_self_audit().is_err() { return TabletLeafStatus::Halt; }                                               // | || [A.3] TG_SA     ||
    eval_tablet_verify_status(rev, true)                                                                           // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [UNIT] Section 4 - Four-Section Inline Unit Tests | Z=0 UNIT_TESTS ]-----------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Verifies 100/143 vaults, live 5/5 `templates/tablet/`, coded DAR tickets & `0x04` commit.           | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Preserves 100% of original `.tablet` tests while verifying coded `0401..0404` emissions.            | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]` with zero test leakage outside Block 4.                      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section `tablet::verify` Unit Suite ([STD]) ]------------------------------------------------- | || [A.4.1] SUITE   ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    /**
     * Section 1 (`Always Pass`) inline test verifying 100-col & 143-col vaults and identity.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when both 100-col and 143-col vaults pass and Block 2 identity extracts cleanly.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` on any audit or identity regression.
     *
     * # Diagnostic & DAR Codes
     * Confirms clean `+1:PROCEED` `.tablet` verification baseline.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_tablet_sec1_always_pass_100_and_143_vaults() {                                                           // | || [A.4] T1_FN     ||
        let d100 = build_valid_sample_tablet();                                                                      // | || [A.4] T1_D1     ||
        let mut r1 = CheckReport::default();                                                                         // | || [A.4] T1_R1     ||
        audit_tablet_content(Path::new("sample.tablet"), d100.as_bytes(), &mut r1);                                  // | || [A.4] T1_C1     ||
        assert_eq!(r1.verdict(), T4Verdict::Proceed, "issues: {:?}", r1.issues);                                     // | || [A.4] T1_A1     ||
        let d143 = build_valid_140_sample_tablet();                                                                  // | || [A.4] T1_D2     ||
        let mut r2 = CheckReport::default();                                                                         // | || [A.4] T1_R2     ||
        audit_tablet_content(Path::new("sample_140.tablet"), d143.as_bytes(), &mut r2);                              // | || [A.4] T1_C2     ||
        assert_eq!(r2.verdict(), T4Verdict::Proceed, "issues: {:?}", r2.issues);                                     // | || [A.4] T1_A2     ||
        let ident = extract_tablet_data_identity(d143.as_bytes()).expect("143-col identity");                        // | || [A.4] T1_ID     ||
        assert_eq!(ident.id, "omnicode.track0.data.abi.demo");                                                       // | || [A.4] T1_A3     ||
        assert_eq!(ident.pair_ref, "demo.toml");                                                                     // | || [A.4] T1_A4     ||
        assert_eq!(ident.t4_state, "+1:STANDARD");                                                                   // | || [A.4] T1_A5     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 1b (`Template Parity`) test assembling all 5 `templates/tablet/` blocks at 5/5 STD.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when the assembled 5-block disk template achieves 5/5 `+1:STANDARD` (Mode A).
     *
     * # Panics & Invariants
     * Skips cleanly in Mode B or without Track 3 store; panics on any Mode A template drift.
     *
     * # Diagnostic & DAR Codes
     * Confirms `0` errors across all 5 `validator/templates/tablet/` living schemas.
     */                                                                                                              // | || [A.4] DOC_T1B   ||
    #[test]                                                                                                          // | || [A.4] T1B_AT    ||
    fn test_tablet_sec1_always_pass_v020_template_5of5_standard() {                                                  // | || [A.4] T1B_FN    ||
        let blocks = [                                                                                               // | || [A.4] T1B_B0    ||
            include_str!("../../../../../../templates/tablet/metadata_block.tablet"),                                // | || [A.4] T1B_B1    ||
            include_str!("../../../../../../templates/tablet/opening_block.tablet"),                                 // | || [A.4] T1B_B2    ||
            include_str!("../../../../../../templates/tablet/body_block.tablet"),                                    // | || [A.4] T1B_B3    ||
            include_str!("../../../../../../templates/tablet/audit_block.tablet"),                                   // | || [A.4] T1B_B4    ||
            include_str!("../../../../../../templates/tablet/closing_block.tablet"),                                 // | || [A.4] T1B_B5    ||
        ];                                                                                                           // | || [A.4] T1B_BE    ||
        let mut raw_doc = String::new();                                                                             // | || [A.4] T1B_RD    ||
        let mut prev_last: Option<&str> = None;                                                                      // | || [A.4] T1B_PL    ||
        for b in blocks {                                                                                            // | || [A.4] T1B_LP    ||
            let mut lns = b.trim_end_matches('\n').lines();                                                          // | || [A.4] T1B_L0    ||
            if let Some(first) = lns.next() {                                                                        // | || [A.4] T1B_L1    ||
                if prev_last != Some(first) { raw_doc.push_str(first); raw_doc.push('\n'); }                         // | || [A.4] T1B_L2    ||
                let mut last = first;                                                                                // | || [A.4] T1B_L3    ||
                for ln in lns { raw_doc.push_str(ln); raw_doc.push('\n'); last = ln; }                               // | || [A.4] T1B_L4    ||
                prev_last = Some(last);                                                                              // | || [A.4] T1B_L5    ||
            }                                                                                                        // | || [A.4] T1B_LE    ||
        }                                                                                                            // | || [A.4] T1B_ELP   ||
        let (kjv_w, web_w) = if crate::scripture::is_local_cipher_available()                                        // | || [A.4] T1B_W0    ||
            && let Some(root) = crate::scripture::discover_scripture_root()                                          // | || [A.4] T1B_W1    ||
        {                                                                                                            // | || [A.4] T1B_W2    ||
            (                                                                                                        // | || [A.4] T1B_W3    ||
                crate::scripture::load_witness_from_store(&root, "KJV", "Proverbs 22:28").unwrap(),                  // | || [A.4] T1B_W4    ||
                crate::scripture::load_witness_from_store(&root, "WEB", "Proverbs 24:3").unwrap(),                   // | || [A.4] T1B_W5    ||
            )                                                                                                        // | || [A.4] T1B_W6    ||
        } else { return };                                                                                           // | || [A.4] T1B_WE    ||
        let file_id = "omnicode.track0.data.abi.template.tablet";                                                    // | || [A.4] T1B_FID   ||
        let group_tag = "track0.data.abi";                                                                           // | || [A.4] T1B_GRP   ||
        let principle = "Stone vaults keep hardware truth immovable and passive.";                                   // | || [A.4] T1B_PR    ||
        let root = crate::scripture::discover_scripture_root().unwrap();                                             // | || [A.4] T1B_RT    ||
        let third_w = crate::scripture::derive_third_key_witness(                                                    // | || [A.4] T1B_3K0   ||
            &root, &kjv_w, &web_w, file_id, group_tag, principle, crate::scripture::SealMode::Open,                  // | || [A.4] T1B_3K1   ||
        ).unwrap();                                                                                                  // | || [A.4] T1B_3K2   ||
        let third_text = crate::scripture::load_third_key_text(&root, &third_w).unwrap();                            // | || [A.4] T1B_3KT   ||
        let pad_sanc = |body: &str, gut: &str| format!("||   : {:<112} : || {:<15} ||", body, gut);                  // | || [A.4] T1B_PS    ||
        let pad_box = |body: &str, gut: &str| format!("|| | {:<114} | || {:<15} ||", body, gut);                     // | || [A.4] T1B_PB    ||
        let placeholder = concat!(                                                                                   // | || [A.4] T1B_PH0   ||
            "OMNI-SEAL-V2:O:000000000000000000000000:",                                                              // | || [A.4] T1B_PH1   ||
            "000000000000000000000000000000000000000000000000",                                                      // | || [A.4] T1B_PH2   ||
        );                                                                                                           // | || [A.4] T1B_PHE   ||
        let mut doc = String::new();                                                                                 // | || [A.4] T1B_DC    ||
        for ln in raw_doc.lines() {                                                                                  // | || [A.4] T1B_RP0   ||
            let rep = if ln.contains("@id ") && ln.contains("omnicode.track<N>") {                                   // | || [A.4] T1B_RP1   ||
                pad_box(&format!("@id             {file_id}"), "[M.2] ID")                                           // | || [A.4] T1B_RP2   ||
            } else if ln.contains("@group ") && ln.contains("track<N>.") {                                           // | || [A.4] T1B_RP3   ||
                pad_box(&format!("@group          {group_tag}"), "[M.2] GROUP")                                      // | || [A.4] T1B_RP4   ||
            } else if ln.contains("@created ") && ln.contains("<YYYY-MM-DD>") {                                      // | || [A.4] T1B_RP5   ||
                pad_box("@created        2026-12-23", "[M.3] CREATED")                                               // | || [A.4] T1B_RP6   ||
            } else if ln.contains("@scripture_kjv ") {                                                               // | || [A.4] T1B_RP7   ||
                pad_sanc("@scripture_kjv Proverbs 22:28", "[Z:-1] KJV (0)")                                          // | || [A.4] T1B_RP8   ||
            } else if ln.contains("\"<Exact Track 3 KJV") {                                                          // | || [A.4] T1B_RP9   ||
                pad_sanc(&format!("  \"{}\" [{}]", kjv_w.text, kjv_w.coord.label), "[Z:-1] ANCHOR")                  // | || [A.4] T1B_RPA   ||
            } else if ln.contains("@scripture_web ") {                                                               // | || [A.4] T1B_RPB   ||
                pad_sanc("@scripture_web Proverbs 24:3", "[Z:-1] WEB (+1)")                                          // | || [A.4] T1B_RPC   ||
            } else if ln.contains("\"<Exact Track 3 WEB") {                                                          // | || [A.4] T1B_RPD   ||
                pad_sanc(&format!("  \"{}\" [{}]", web_w.text, web_w.coord.label), "[Z:-1] LIGHT")                   // | || [A.4] T1B_RPE   ||
            } else if ln.contains("@principle ") {                                                                   // | || [A.4] T1B_RPF   ||
                pad_sanc(&format!("@principle     \"{principle}\""), "[M.7] BRIDGE")                                 // | || [A.4] T1B_RPG   ||
            } else if ln.contains("@scripture_seal ") {                                                              // | || [A.4] T1B_RPH   ||
                pad_sanc(&format!("@scripture_seal {placeholder}"), "[Z:-1] CIPHER")                                 // | || [A.4] T1B_RPI   ||
            } else if ln.contains("@scripture_third_key ") {                                                         // | || [A.4] T1B_RPJ   ||
                let k3 = format!(                                                                                    // | || [A.4] T1B_RPK   ||
                    "@scripture_third_key {} (open:WEB) [{}]",                                                       // | || [A.4] T1B_RPL1  ||
                    third_w.reference, third_w.coord.label,                                                          // | || [A.4] T1B_RPL2  ||
                );                                                                                                   // | || [A.4] T1B_RPM   ||
                pad_sanc(&k3, "[C.5] 3RD_KEY")                                                                       // | || [A.4] T1B_RPN   ||
            } else if ln.contains("\"<Exact Track 3 .txt") {                                                         // | || [A.4] T1B_RPO   ||
                let q = format!("  \"{third_text}\"");                                                               // | || [A.4] T1B_RPP   ||
                let fit = if q.len() > 110 { format!("{}...\"", &q[..106]) } else { q };                             // | || [A.4] T1B_RPQ   ||
                pad_sanc(&fit, "[C.5] 3RD_TXT")                                                                      // | || [A.4] T1B_RPR   ||
            } else { ln.to_string() };                                                                               // | || [A.4] T1B_RPS   ||
            doc.push_str(&rep);                                                                                      // | || [A.4] T1B_RPT   ||
            doc.push('\n');                                                                                          // | || [A.4] T1B_RPU   ||
        }                                                                                                            // | || [A.4] T1B_RPE2  ||
        let shape = crate::scripture::compute_file_shape_digest("tablet", Some(&doc));                               // | || [A.4] T1B_SH    ||
        let tok = crate::scripture::seal_metadata_payload_v2(                                                        // | || [A.4] T1B_TK0   ||
            &kjv_w, &web_w, &third_w, &third_text, file_id, group_tag, principle, &shape,                            // | || [A.4] T1B_TK1   ||
        ).unwrap();                                                                                                  // | || [A.4] T1B_TK2   ||
        let sealed = doc.replacen(placeholder, &tok.token, 1);                                                       // | || [A.4] T1B_SL    ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T1B_RL    ||
        let mut r = CheckReport::default();                                                                          // | || [A.4] T1B_R     ||
        audit_tablet_content_with_rules(                                                                             // | || [A.4] T1B_AU0   ||
            Path::new("template.tablet"), sealed.as_bytes(), &rules, &mut r,                                         // | || [A.4] T1B_AU1   ||
        );                                                                                                           // | || [A.4] T1B_AU    ||
        assert_eq!(r.verdict(), T4Verdict::Proceed, "issues: {:?}", r.issues);                                       // | || [A.4] T1B_A0    ||
        assert_eq!(r.metadata_standard, 1);                                                                          // | || [A.4] T1B_A1    ||
        assert_eq!(r.opening_standard, 1);                                                                           // | || [A.4] T1B_A2    ||
        assert_eq!(r.body_standard, 1);                                                                              // | || [A.4] T1B_A3    ||
        assert_eq!(r.audit_standard, 1);                                                                             // | || [A.4] T1B_A4    ||
        assert_eq!(r.closing_standard, 1);                                                                           // | || [A.4] T1B_A5    ||
    }                                                                                                                // | || [A.4] T1B_END   ||
    /**
     * Section 2 (`Never Fail`) inline test verifying coded `0401` wall & `0403` shebang/dup faults.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when width/pillar fractures emit `0401` and `#!`/W^X/duplicate block emit `0403`.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` if coded diagnostics drift.
     *
     * # Diagnostic & DAR Codes
     * Asserts `E-OMNI-0401` (`WALL_OR_BLANK`) and `E-OMNI-0403` (`STELE_OR_CLASS`).
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_tablet_sec2_never_fail_walls_wx_shebang_and_dup() {                                                      // | || [A.4] T2_FN     ||
        let doc = build_valid_sample_tablet();                                                                       // | || [A.4] T2_DC     ||
        let mut r1 = CheckReport::default();                                                                         // | || [A.4] T2_R1     ||
        let frac = doc.replacen("BOUNDS", "BND", 1);                                                                 // | || [A.4] T2_F1     ||
        audit_tablet_content(Path::new("short.tablet"), frac.as_bytes(), &mut r1);                                   // | || [A.4] T2_C1     ||
        assert!(r1.issues.iter().any(|i| i.diag_code == Some(DIAG_OMNI_TABLET_WALL_OR_BLANK)));                      // | || [A.4] T2_A1     ||
        let mut r2 = CheckReport::default();                                                                         // | || [A.4] T2_R2     ||
        let sh = format!("#!/bin/sh\n{doc}");                                                                        // | || [A.4] T2_SH     ||
        audit_tablet_content(Path::new("exec.tablet"), sh.as_bytes(), &mut r2);                                      // | || [A.4] T2_C2     ||
        assert!(r2.issues.iter().any(|i| i.diag_code == Some(DIAG_OMNI_TABLET_STELE_OR_CLASS)));                     // | || [A.4] T2_A2     ||
        let mut r3 = CheckReport::default();                                                                         // | || [A.4] T2_R3     ||
        let dup = doc.replacen("row 0 = ok", "BLOCK 3:  ", 1);                                                       // | || [A.4] T2_DP     ||
        audit_tablet_content(Path::new("dup.tablet"), dup.as_bytes(), &mut r3);                                      // | || [A.4] T2_C3     ||
        assert_eq!(r3.verdict(), T4Verdict::Rollback);                                                               // | || [A.4] T2_A3     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test verifying `tablet_self_audit` & triad gate.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `tablet_self_audit()` returns `Ok(())` and triad returns `Proceed`.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` on self-audit regression.
     *
     * # Diagnostic & DAR Codes
     * Confirms clean `+1:PROCEED` verifier baseline.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_tablet_sec3_invariants_self_audit_and_triad() {                                                          // | || [A.4] T3_FN     ||
        assert!(tablet_self_audit().is_ok());                                                                        // | || [A.4] T3_A1     ||
        assert_eq!(tablet_verify_triad_gate(5), TabletLeafStatus::Proceed);                                          // | || [A.4] T3_A2     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying 16B Proof Sheet, Flight Card & `0x04` commit.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `tablet_verify_proof_sheet` packs `0x04` and commit succeeds.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on proof or commit law regression.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x04` release without `[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_tablet_sec4_emergence_proof_sheet_and_commit() {                                                         // | || [A.4] T4_FN     ||
        let ps = tablet_verify_proof_sheet();                                                                        // | || [A.4] T4_PS     ||
        let card = tablet_verify_flight_card();                                                                      // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_tablet_verify_ready());                                                                           // | || [A.4] T4_RD     ||
        assert_eq!(commit_tablet_verify_baton(&card), Ok(TABLET_VERIFY_BATON_BIT));                                  // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `TabletVerifyProofSheet` evaluating Sec 1..Sec 4 once (`1x`) -> `0x04`.             | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `tablet/mod.rs` verify `tablet::verify` in O(1) cleanly.                                       | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `tablet_verify_flight_card` and `is_tablet_verify_ready`.                    | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `tablet_verify_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `tablet::verify` criteria once (`1x`) and synthesizes a 16-byte
 * [`TabletVerifyProofSheet`].
 *
 * # Arguments
 * None (evaluates compiled static pins and [`tablet_self_audit`] in a single pass).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`TabletVerifyProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x04` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 404` (`[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`) on failure.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn tablet_verify_proof_sheet() -> TabletVerifyProofSheet {                                                       // | || [A.5] FN_PS     ||
    let s1: i8 = if TABLET_TYPES_SEALED == 1 && TABLET_SCAN_SEALED == 1                                              // | || [A.5] PS_S10    ||
        && TABLET_VERIFY_INTERFACE_REV == 5                                                                          // | || [A.5] PS_S11    ||
    { 1 } else { -2 };                                                                                               // | || [A.5] PS_S1     ||
    let s2: i8 = if tablet_self_audit().is_ok() { 1 } else { -2 };                                                   // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 {                                                                                        // | || [A.5] PS_S3A    ||
        eval_tablet_verify_status(TABLET_VERIFY_INTERFACE_REV, true) as i8                                           // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3E    ||
    let s4: i8 = if s1 == 1 && s2 == 1 && TABLET_VERIFY_SEALED == 1 { s3 } else { -2 };                              // | || [A.5] PS_S4     ||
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
        (TABLET_VERIFY_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                          // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    TabletVerifyProofSheet {                                                                                         // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RET    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Proves classic 100-col vaults and Option A 143-col templates pass with zero errors.    : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks `tablet_self_audit`, disk 5/5 template test & `0x04` Proof Sheet cleanly.  : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Pure 1x Proof Sheet interlock releasing `0x04` strictly when Sound.     : || [A.6] ENGINE    ||
// ||   : @audit_contract class=rust_audit.lib | sections=4 | proof_sheet=16B | baton=0x04 | no_leak=true               : || [A.6] CONTR_1   ||
// ||   : @audit_contract+ audience=tri | schema_tier=standard | subsections=5 | groups=5                               : || [A.6] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] Play | [C.2] Project | [C.3] Record | [C.4] Commit | [C.5] Witness & 3rd Key     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | AUDIT --> CLOSING) | Z=0 T4 OUTPUT PORT ]----------------------+ || [MIN/REQ] C.0   ||
// || | - [C.1] [PLAY]    : `TABLET_VERIFY_SEALED = 1` & 1x `is_tablet_verify_ready()` readiness probe.                 | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] : Double-Rail CPI-SI projector (`project_tablet_verify_rail`) & Tryte5 trunk mapper.          | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  : 1x `tablet_verify_flight_card()` packing Block 4 A.5 Proof Sheet into 12B stack POD.        | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  : Pure `const fn` `can_commit_tablet_verify` & `commit_tablet_verify_baton` (`0x04`).         | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] : Tri-Audience WHY, 4 witness states, `@closing_contract` & `@scripture_third_key`.           | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] Leaf Readiness Seal & Health Handshake | Z=0 PLAY ]---------------------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Publishes `TABLET_VERIFY_SEALED = 1` and 1x Proof-bound `is_tablet_verify_ready()`.                 | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Lets `tablet/mod.rs` confirm leaf `0x04` readiness in O(1) before emitting `0x0008`.                | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `tablet_verify_proof_sheet().earned_baton != 0`.                                          | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `TABLET_VERIFY_SEALED` & `is_tablet_verify_ready` ([MIN/REQ]) ]------------------------------------ | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: Leaf `0x04` Seal & Readiness Probe ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Compile-time seal pin attesting Wing-7C `tablet::verify` Option A `5/5 +1:STANDARD` alignment.
 *
 * # Value & Invariants
 * Fixed to `1u8`; checked statically by `tablet/mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0404 | Tryte5 243/0xF3 Halt]`: Unset seal halts downstream compilation.
 */                                                                                                                  // | || [C.1] DOC_SL    ||
pub const TABLET_VERIFY_SEALED: u8 = 1;                                                                            // ==| || [SEAL] VERIFY=1 ||
/**
 * Returns `true` when `tablet::verify` synthesizes a non-zero earned baton in its 16B Proof Sheet.
 *
 * # Arguments
 * None (evaluates [`tablet_verify_proof_sheet`] once).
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
pub fn is_tablet_verify_ready() -> bool {                                                                            // | || [C.1] FN_RDY    ||
    tablet_verify_proof_sheet().earned_baton != 0                                                                  // ==| || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail CPI-SI & Tryte5 Trunk Projectors | Z=0 PROJECT ]---------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `TabletVerifyFlightCard` into Double-Rail CPI-SI string & `Tryte5Trunk` sentinel.          | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps safe-stop quad-state diagnostics uniform across Wing-7C leaves.                               | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` match over `(macro_cpi, micro_si)`.                                                 | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: `project_tablet_verify_rail` & `project_tablet_verify_trunk` ([STD]) ]----------------------------- | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: Double-Rail String & Tryte5 Trunk Mapping ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects a [`TabletVerifyFlightCard`] onto its Double-Rail CPI-SI status string.
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`TabletVerifyFlightCard`] to project.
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
pub const fn project_tablet_verify_rail(card: &TabletVerifyFlightCard) -> &'static str {                             // | || [C.2] FN_PR     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] PR_M0     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] PR_P1     ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] PR_0      ||
        (1, -1) => "CLEAR:ROLLBACK",                                                                                 // | || [C.2] PR_N1     ||
        _ => "HALT:HALT",                                                                                            // | || [C.2] PR_HL     ||
    }                                                                                                              // ==| || [C.2] PR_END    ||
}                                                                                                                    // | || [C.2] FN_PRE    ||
/**
 * Maps a [`TabletVerifyFlightCard`] onto its Tryte5 sentinel trunk (`Proceed/Await/Rollback/Halt`).
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`TabletVerifyFlightCard`] to classify.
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
pub const fn project_tablet_verify_trunk(                                                                            // | || [C.2] FN_PT0    ||
    card: &TabletVerifyFlightCard,                                                                                   // | || [C.2] FN_PT1    ||
) -> crate::error::Tryte5Trunk {                                                                                     // | || [C.2] FN_PT     ||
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
// || | DOC: WHAT - Synthesizes 12B `TabletVerifyFlightCard` consuming Block 4 A.5 Proof Sheet once (`1x`).             | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Prevents redundant self-audit cascades by binding Block 5 directly to A.5 Proof Sheet truth.        | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reads `ps.validity` and `ps.t4_verdict` into stack-only C-ABI fields.                               | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: `tablet_verify_flight_card` Proof-Bound Constructor ([MIN/REQ]) ]---------------------------------- | || [C.3.1] CARD    ||
// || | - - [ Group C.3.1.a: `tablet_verify_flight_card` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/**
 * Synthesizes a 12-byte [`TabletVerifyFlightCard`] bound directly to Block 4 A.5 Proof Sheet truth.
 *
 * # Arguments
 * None (consumes [`tablet_verify_proof_sheet`] in a single pass).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`TabletVerifyFlightCard`] reflecting live leaf readiness.
 *
 * # Panics & Invariants
 * Stack-only zero-heap constructor; never panics.
 *
 * # Diagnostic & DAR Codes
 * Sets `macro_cpi = -2` whenever Proof Sheet validity fails (`E-OMNI-0404`).
 */                                                                                                                  // | || [C.3] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.3] MU_FC     ||
pub fn tablet_verify_flight_card() -> TabletVerifyFlightCard {                                                       // | || [C.3] FN_FC     ||
    let ps = tablet_verify_proof_sheet();                                                                            // | || [C.3] FC_PS     ||
    let macro_cpi: i8 = if ps.validity > 0 { 1 } else { -2 };                                                        // | || [C.3] FC_MC     ||
    let lower: u8 = (TABLET_TYPES_SEALED & 1) | ((TABLET_SCAN_SEALED & 1) << 1);                                     // | || [C.3] FC_LW     ||
    TabletVerifyFlightCard {                                                                                         // | || [C.3] FC_R0     ||
        baton_bit: TABLET_VERIFY_BATON_BIT, interface_rev: TABLET_VERIFY_INTERFACE_REV,                              // | || [C.3] FC_R1     ||
        macro_cpi, micro_si: ps.t4_verdict, lower_mask: lower, reserved: 0,                                          // | || [C.3] FC_R2     ||
    }                                                                                                              // ==| || [C.3] FC_RE     ||
}                                                                                                                    // | || [C.3] FN_FCE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate (`0x04`) | Z=0 COMMIT ]------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Verifies Commit Law via `can_commit_tablet_verify` & releases baton `0x04` cleanly.                 | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses forged or degraded Flight Cards fail-closed before `tablet/mod.rs` accepts `0x04`.          | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` guard checking `baton_bit`, `interface_rev`, `lower_mask == 0x03` & rails.          | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: `can_commit_tablet_verify` & `commit_tablet_verify_baton` ([MIN/REQ]) ]---------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: Atomic `0x04` Leaf Commit Gate ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
/**
 * Returns `true` iff `card` satisfies Commit Law for Wing-7C `tablet::verify` (`0x04`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`TabletVerifyFlightCard`].
 *
 * # Returns
 * `true` when `baton_bit == 0x04`, `interface_rev == 5`, `lower_mask == 0x03`, `macro_cpi == 1`,
 * and `micro_si >= 0`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Prevents `[E-OMNI-0404]` degraded cards from committing `0x04`.
 */                                                                                                                  // | || [C.4] DOC_CC    ||
#[must_use]                                                                                                          // | || [C.4] MU_CC     ||
pub const fn can_commit_tablet_verify(card: &TabletVerifyFlightCard) -> bool {                                       // | || [C.4] FN_CC     ||
    card.baton_bit == TABLET_VERIFY_BATON_BIT                                                                        // | || [C.4] CC_1      ||
        && card.interface_rev == TABLET_VERIFY_INTERFACE_REV                                                         // | || [C.4] CC_2      ||
        && card.lower_mask == 0x03                                                                                   // | || [C.4] CC_3      ||
        && card.macro_cpi == 1                                                                                       // | || [C.4] CC_4      ||
        && card.micro_si >= 0                                                                                      // ==| || [C.4] CC_5      ||
}                                                                                                                    // | || [C.4] FN_CCE    ||
/**
 * Atomically verifies [`can_commit_tablet_verify`] before releasing leaf baton `0x04`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`TabletVerifyFlightCard`] seeking baton commit.
 *
 * # Returns
 * `Ok(TABLET_VERIFY_BATON_BIT)` (`0x04`) on clean Commit Law pass.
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
pub const fn commit_tablet_verify_baton(                                                                             // | || [C.4] FN_CMT0   ||
    card: &TabletVerifyFlightCard,                                                                                   // | || [C.4] FN_CMT1   ||
) -> Result<u32, &'static str> {                                                                                     // | || [C.4] FN_CMT    ||
    if can_commit_tablet_verify(card) { Ok(TABLET_VERIFY_BATON_BIT) } else { Err("E-OMNI-0404") }                  // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes the `.tablet` verifier cleanly so every stone data vault stays square.          : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `TABLET_VERIFY_SEALED`, 12B Flight Card & atomic `0x04` commit gate.   : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Wing-7C leaf port sealing `tablet::verify` with 3rd witness.  : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=rust_closing_port | t4_state=+1:PROCEED                  : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4 | double_rail=true | proof_bound=true | commit_mode=pass_on | no_leak=true  : || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ witness_states=4 | audience=tri | schema_tier=standard | third_key=true                    : || [C.5] CONTR_3   ||
// ||   : @closing_contract+ subsections=4 | groups=4                                                                   : || [C.5] CONTR_4   ||
// ||   : - witness_proceed  (+1:PROCEED)  : `tablet::verify` verified Sound; committing baton `0x04` cleanly.          : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Verifier rests calmly at equilibrium awaiting next stone-vault wave.       : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk `Closing <-- Audit` localizes verifier drift via DAR.         : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : ABI drift or `[E-OMNI-0404]` fault locks `0x04` promotion closed.          : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key 1 Samuel 25:43 (open:WEB) [C32.129[00+0-]]                                               : || [C.5] 3RD_KEY   ||
// ||   :   "David also took Ahinoam of Jezreel; and they became both of them his wives."                               : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
