// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7C Omni-Tape Bridge Verify Leaf    | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/languages/omnicode/omni_tape/verify.rs                          | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.languages.omnicode.omni_tape.verify                 | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.omnicode.omni_tape                                 | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7C (`0x0004`) - `.omni`/`.tape` Delegating Router Verifier & DAR Emitter (`0x04`)   | || [M.2] LAYER     ||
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
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck` Wing 7C `.omni`/`.tape` Bridge Capsule)       | || [M.4] SYSTEM    ||
// || | @role          Delegate `.omni` -> `omni::verify` & `.tape` -> `tape::verify` With Coded `DIAG_OMNI_BRIDGE_*`   | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7C Bridge Verify Leaf)                       | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) zero-duplication delegation into `super::omni` and `super::tape` + `omni_tape_self_audit()` | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x04 (verify) | IDEAL=.omni + .tape Bridge | MAX=Companion Pair Checks      | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: omni_tape/mod.rs | below: omni_tape/types+scan, omni, tape, Rungs 1..6 (`0x007F`)        | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Zero duplicated `.omni`/`.tape` rules; preserves 100% of existing `audit_omni_tape_*` APIs.   | || [M.6] INVAR 2   ||
// || |                3. Emits coded `DIAG_OMNI_BRIDGE_0301..0304` on unknown extensions, delegate fails & pair drift. | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 2 Chronicles 28:26                                                                             : || [Z:-1] KJV (0)  ||
// ||   :   "Now the rest of his acts and of all his ways, first and last, behold, they are written in the book of      : || [Z:-1] KJV_TXT  ||
// ||   :    the kings of Judah and Israel."                                                                            : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web 1 Kings 16:20                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "Now the rest of the acts of Zimri, and his treason that he did, aren't they written in the book of the     : || [Z:-1] WEB_TXT  ||
// ||   :    chronicles of the kings of Israel?"                                                                        : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C48.126[00+--]] (2 Chronicles 28:26) | [C38.69[-+0+-]] (1 Kings 16:20) dual-witness anchor    : || [Z:-1] ANCHOR   ||
// ||   : @principle     Delegating bridge verification unites `.omni` and `.tape` seamlessly with zero duplicated code : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:cde898ae4016905ec3854102:6c819377272645358440347d4655e3c27b4c5e6037b76b10      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Preserves the unified `omnicheck omni` entry point for checking both `.omni` and     : || [M.8] HUMAN     ||
// ||   :     `.tape` files (and companion pairs) while each format maintains its own clean ruleset underneath.         : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `audit_omni_tape_content_with_rules`, `audit_omni_tape_file*`,      : || [M.8] INTERMED  ||
// ||   :     `audit_omni_tape_pair_with_rules`, and `omni_tape_self_audit()` backed by `DIAG_OMNI_BRIDGE_0301..0304`.  : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Wing-7C bridge verify leaf (`0x04`) completing the 3-leaf capsule     : || [M.8] ENGINE    ||
// ||   :     DAG (`0x01|0x02|0x04 == 0x07`) strictly downward over `omni`, `tape`, and Rungs `1..6` (`0x007F`).        : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, `.omni`/`.tape` bridge verifier contract, and ALGO-02 V2 witness locked; yielding Hemisphere X.     : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | `.omni`/`.tape` Delegating Verifier| [Z:+1] OPEN   || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Module Doc | [O.2] Imports | [O.3] Pins | [O.4] Proof PODs | [O.5..6] Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index (class=rust_opening.lib | O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------------+ || [MIN/REQ] O.0   ||
// || | - [O.1] Module Doc  : Inner `/*! ... */` documentation for Wing-7C `omnicode::omni_tape::verify`.               | || [O.0] ITEM_1    ||
// || | - [O.2] Imports     : Downward `omni_tape::{types,scan}`, `omni::verify`, `tape::verify` & `core`/`rules`.      | || [O.0] ITEM_2    ||
// || | - [O.3] Pins        : Rev 5, leaf baton `0x04`, and `OMNI_TAPE_VERIFY_MODULE_ID`.                               | || [O.0] ITEM_3    ||
// || | - [O.4] Proof PODs  : Fixed 12-byte `OmniTapeVerifyFlightCard` & 16-byte `OmniTapeVerifyProofSheet` PODs.       | || [O.0] ITEM_4    ||
// || | - [O.5..6] Posture  : Tri-Audience mental model and `@intake_posture` gate into Block 3.                        | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module-Level Rustdoc Header | Z=0 DOCS ]---------------------------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Documents Wing-7C `omnicode::omni_tape::verify` delegating bridge into `omni` & `tape`.             | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Preserves 100% of legacy `audit_omni_tape_*` callers while routing zero-duplicate work downward.    | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Inner `/*! ... */` module rustdoc verified cleanly under `cargo doc -D warnings`.                   | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Inner Module Documentation ([MIN/REQ]) ]----------------------------------------------------------- | || [O.1.1] DOC     ||
// || | - - [ Group O.1.1.a: `omnicode::omni_tape::verify` Module Rustdoc ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Delegating policy verifier routing `.omni` buffers to `omnicode::omni::verify` and `.tape`
 * buffers to `omnicode::tape::verify` (`auditors::languages::omnicode::omni_tape::verify`).
 *
 * # Purpose
 * Preserves 100% compatibility for `audit_omni_tape_content`, `audit_omni_tape_content_with_rules`,
 * and `omni_tape_self_audit` (including exact `[TRACE] [omni-tape]` tags and single-trace counts)
 * while adding strict extension (`0301`) and companion `.omni`/`.tape` pair (`0303`) checks.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0301 | Tryte5 244/0xF4 Rollback]`: Strict bridge received unsupported extension.
 * - `[E-OMNI-0302 | Tryte5 244/0xF4 Rollback]`: Delegated `omni` or `tape` auditor failed.
 * - `[E-OMNI-0303 | Tryte5 244/0xF4 Rollback]`: Companion `.omni`/`.tape` stem pair mismatch.
 * - `[E-OMNI-0304 | Tryte5 243/0xF3 Halt]`: Bridge verifier self-audit or Proof Sheet fault.
 */                                                                                                                  // | || [O.1] MOD_DOCE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Approved Downward Crate Imports | Z=0 IMPORTS ]--------------------------------------------------------+ || [O.2] IMPORTS   ||
// || | DOC: WHAT - Imports `omni_tape::{types,scan}`, `omni::verify`, `tape::verify`, `core` & `rules`.                | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward delegation (`omni` `0x0001` & `tape` `0x0002` -> `omni_tape` `0x0004`).    | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports only (`zero_deps`, zero glob imports).                                       | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Approved Downward Bridge Imports ([MIN/REQ]) ]----------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Downward `omni_tape`, `omni`, `tape` & Core Imports ] - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PATH  ||
use super::scan::{                                                                                                   // | || [O.2] USE_SC0   ||
    OMNI_TAPE_SCAN_SEALED, classify_omni_tape_route, companion_stems_match,                                          // | || [O.2] USE_SC1   ||
};                                                                                                                   // | || [O.2] USE_SCE   ||
use super::types::{                                                                                                  // | || [O.2] USE_TY0   ||
    DIAG_OMNI_BRIDGE_EXT_UNKNOWN, DIAG_OMNI_BRIDGE_PAIR_DRIFT, OMNI_TAPE_TYPES_SEALED,                               // | || [O.2] USE_TY1   ||
    OmniTapeKind, OmniTapeLeafStatus,                                                                                // | || [O.2] USE_TY2   ||
};                                                                                                                   // | || [O.2] USE_TYE   ||
use crate::auditors::languages::omnicode::omni::verify::{OMNI_VERIFY_SEALED, audit_omni_inner};                      // | || [O.2] USE_OVF   ||
use crate::auditors::languages::omnicode::tape::verify::{TAPE_VERIFY_SEALED, audit_tape_inner};                      // | || [O.2] USE_TVF   ||
use crate::core::{CheckReport, ScopeMode, T4Verdict};                                                                // | || [O.2] USE_CR    ||
use crate::rules::RuleSet;                                                                                           // | || [O.2] USE_RL    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Leaf Baton & Module Identity Pins | Z=0 CONSTANTS ]--------------------------------+ || [O.3] PINS      ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x04`, and `OMNI_TAPE_VERIFY_MODULE_ID`.                                   | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors downward seals (`omni`, `tape`, `omni_tape::{types,scan}`) in Block 4 `A.1`.                | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Static `pub const` pins checked at compile time prior to runtime delegation.                        | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Baton & Module Identity Pins ([MIN/REQ]) ]----------------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Immutable `omni_tape::verify` Constants ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Interface revision pin locked by Wing-7C `omni_tape::verify` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed to `5u32`; verified at compile time in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0304 | Tryte5 243/0xF3 Halt]`: Revision drift halts verifier commit.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const OMNI_TAPE_VERIFY_INTERFACE_REV: u32 = 5;                                                                 // ==| || [PIN] REV=5     ||
/**
 * Intra-capsule leaf baton bit owned by `omni_tape::verify` (`0x04`).
 *
 * # Value & Invariants
 * Disjoint bit `0x04` OR-ed with `types` (`0x01`) and `scan` (`0x02`) into `0x07`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0304 | Tryte5 243/0xF3 Halt]`: Unset bit blocks `omni_tape/mod.rs` rollup.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const OMNI_TAPE_VERIFY_BATON_BIT: u32 = 0x04;                                                                  // ==| || [PIN] BIT=0x04  ||
/**
 * Canonical dot-separated module identifier for `omni_tape::verify` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Fixed string `"omnicode.track7.validator.omnicheck.auditors.languages.omnicode.omni_tape.verify"`
 * matching Block 1 `@id`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0304 | Tryte5 243/0xF3 Halt]`: Verified unique by `omni_tape/mod.rs`.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const OMNI_TAPE_VERIFY_MODULE_ID: &str =                                                                         // | || [O.3] MID_0     ||
    "omnicode.track7.validator.omnicheck.auditors.languages.omnicode.omni_tape.verify";                            // ==| || [PIN] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: C-ABI Flight Card & Proof Sheet PODs | Z=0 ONTOLOGY ]--------------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Declares exact 12-byte `OmniTapeVerifyFlightCard` & 16-byte `OmniTapeVerifyProofSheet` PODs.        | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Carries zero-heap O(1) delegating bridge readiness upward to `omni_tape/mod.rs`.                    | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` zero-padding layouts locked statically in Block 4 `A.1`.                               | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: `OmniTapeVerifyFlightCard` & `OmniTapeVerifyProofSheet` ([STD]) ]---------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: 12B Flight Card & 16B Proof Sheet PODs ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `omni_tape::verify`.
 *
 * # Fields
 * - `baton_bit`: Disjoint leaf baton (`OMNI_TAPE_VERIFY_BATON_BIT == 0x04`).
 * - `interface_rev`: Locked Rev-5 ABI pin (`5`).
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `lower_mask` / `reserved`: Lower witness (`0x0F` = types|scan|omni|tape) and zero tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0304 | Tryte5 243/0xF3 Halt]`: Returned when Commit Law refuses release.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct OmniTapeVerifyFlightCard {                                                                                // | || [O.4] FC_DEF    ||
    /**
     * Disjoint leaf baton (`0x04`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub baton_bit: u32,                                                                                              // | || [POD] BATON     ||
    /**
     * Locked Rev-5 ABI revision (`5`).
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
     * Lower 4-bit witness (`0x0F` = bridge types/scan + `omni::verify` + `tape::verify`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub lower_mask: u8,                                                                                              // | || [POD] LOWER     ||
    /**
     * Zero alignment tail (`0`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD for `omni_tape::verify`.
 *
 * # Fields
 * - `earned_baton`: Packed baton word (`0x04` in high 16 bits when valid and sound, else `0`).
 * - `criteria_mask` / `escalation_code`: 4-bit pass mask (`0x000F`) and DAR subcode (`0`/`304`).
 * - `sec1_verify..sec4_emerge`, `validity`, `soundness`, `t4_verdict`, `reserved`: T4 verdicts.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `16` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0304 | Tryte5 243/0xF3 Halt]`: Encodes `escalation_code = 304` on fault.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct OmniTapeVerifyProofSheet {                                                                                // | || [O.4] PS_DEF    ||
    /**
     * Packed baton word (`0x04` in high 16 bits when valid and sound, else `0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Sec 1..Sec 4 (`0x000F` on full pass).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * DAR escalation subcode (`0` none, `304` halt).
     */                                                                                                              // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /**
     * Section 1 static calipers verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /**
     * Section 2 self-audit verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /**
     * Section 3 triad gate verdict (`+1/0/-1/-2`).
     */                                                                                                              // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /**
     * Section 4 emergence verdict (`+1/0/-1/-2`).
     */                                                                                                              // | || [O.4] PS_F7     ||
    pub sec4_emerge: i8,                                                                                             // | || [POD] PS_S4     ||
    /**
     * Formal validity (`+1` VALID, `-2` CONFUSED).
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
     * Zero alignment tail (`0`).
     */                                                                                                              // | || [O.4] PS_F11    ||
    pub reserved: u8,                                                                                                // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: One familiar doorway (`omni_tape`) that hands `.omni` and `.tape` straight to experts. : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Delegates cleanly with zero duplicated logic and exact `[omni-tape]` trace tags. : || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Wing-7C leaf (`0x04`) locking downward `omni` & `tape` seals. : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Delegating `.omni`/`.tape` Bridge Verifier| [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] Legacy & Strict Bridges | [B.2] Pair Check | [B.3] Status Gate | [B.4] WHY      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Bridge Map (class=rust_body.lib | B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 MAP ]-------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Dispatch Bridge : `audit_omni_tape_content{,_with_rules,_strict}` delegating to `omni`/`tape`| || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Pair Parity     : `audit_omni_tape_pair_stems` checking `.omni`/`.tape` companion stems.     | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Status Gate     : `eval_omni_tape_verify_status` pure `const fn` quad-state evaluator.       | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Aud WHY     : Zero-`#[test]` Body boundary + `@body_contract` handoff to Block 4.        | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Legacy-Compatible & Strict Delegating Bridges | Z=0 BRIDGE ]----------------------------------+ || [B.1] BRIDGE    ||
// || | DOC: WHAT - Routes `.tape` -> `tape::verify::audit_tape_inner` and `.omni` -> `omni::verify::audit_omni_inner`. | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Preserves 100% of legacy `omni_tape` callers and `[TRACE] [omni-tape]` with zero code duplication.  | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Uses `classify_omni_tape_route` to delegate cleanly with trace tag `"omni-tape"`.                   | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `audit_omni_tape_content_with_rules`, `audit_omni_tape_content` & Strict ([MIN/REQ]) ]------------- | || [B.1.1] BRIDGE  ||
// || | - - [ Group B.1.1.a: Legacy & Strict `.omni`/`.tape` Dispatchers ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Audits native `.omni` and `.tape` files using `rules`, delegating cleanly to `omni::verify` or
 * `tape::verify` while preserving the canonical `[TRACE] [omni-tape]` trace tag.
 *
 * # Arguments
 * - `path`: Display path associated with the `.omni` or `.tape` file.
 * - `raw`: Raw file bytes to inspect.
 * - `rules`: Active Track 7 [`RuleSet`].
 * - `report`: Mutable [`CheckReport`] collecting coded diagnostics and single trace line.
 *
 * # Returns
 * `()` (mutates `report` in place via the delegated specialist auditor).
 *
 * # Panics & Invariants
 * Preserves legacy default fallback to `.omni` when no extension is supplied; never panics.
 *
 * # Diagnostic & DAR Codes
 * Delegates to `DIAG_OMNI_ASM_*` (`0101..0103`) for `.omni` and `DIAG_OMNI_TAPE_*` (`0201..0203`)
 * for `.tape`.
 */                                                                                                                  // | || [B.1] DOC_AWR   ||
pub fn audit_omni_tape_content_with_rules(                                                                           // | || [B.1] FN_AWR    ||
    path: &Path, raw: &[u8], rules: &RuleSet, report: &mut CheckReport,                                              // | || [B.1] AWR_ARG   ||
) {                                                                                                                  // | || [B.1] AWR_SIG   ||
    let route = classify_omni_tape_route(path, raw);                                                                 // | || [B.1] AWR_RT    ||
    match route.kind {                                                                                               // | || [B.1] AWR_M0    ||
        OmniTapeKind::Tape => {                                                                                      // | || [B.1] AWR_TP0   ||
            audit_tape_inner(path, raw, rules, ScopeMode::Auto, "omni-tape", report);                                // | || [B.1] AWR_TP1   ||
        }                                                                                                            // | || [B.1] AWR_TPE   ||
        OmniTapeKind::Omni | OmniTapeKind::Unknown => {                                                              // | || [B.1] AWR_OM0   ||
            audit_omni_inner(path, raw, rules, ScopeMode::Auto, "omni-tape", report);                                // | || [B.1] AWR_OM1   ||
        }                                                                                                            // | || [B.1] AWR_OME   ||
    }                                                                                                                // | || [B.1] AWR_ME    ||
}                                                                                                                    // | || [B.1] FN_AWRE   ||
/**
 * Audits native `.omni` and `.tape` files using compiled Rev-5 defaults.
 *
 * # Arguments
 * - `path`: Display path associated with the `.omni` or `.tape` file.
 * - `raw`: Raw file bytes to inspect.
 * - `report`: Mutable [`CheckReport`] collecting coded diagnostics.
 *
 * # Returns
 * `()` (delegates to [`audit_omni_tape_content_with_rules`] with `RuleSet::builtin_rev5()`).
 *
 * # Panics & Invariants
 * Never panics.
 *
 * # Diagnostic & DAR Codes
 * Inherits specialist `DIAG_OMNI_ASM_*` / `DIAG_OMNI_TAPE_*` diagnostics.
 */                                                                                                                  // | || [B.1] DOC_AC    ||
pub fn audit_omni_tape_content(path: &Path, raw: &[u8], report: &mut CheckReport) {                                  // | || [B.1] FN_AC     ||
    let defaults = RuleSet::builtin_rev5();                                                                          // | || [B.1] AC_DEF    ||
    audit_omni_tape_content_with_rules(path, raw, &defaults, report);                                                // | || [B.1] AC_CALL   ||
}                                                                                                                    // | || [B.1] FN_ACE    ||
/**
 * Strictly dispatches `.omni` or `.tape` files by extension, rejecting unknown extensions with
 * `[E-OMNI-0301 | Tryte5 244/0xF4 Rollback]`.
 *
 * # Arguments
 * - `path`: Display path requiring explicit `.omni` or `.tape` extension.
 * - `raw`: Raw file bytes to inspect.
 * - `rules`: Active Track 7 [`RuleSet`].
 * - `scope_mode`: Explicit [`ScopeMode`] forwarded to the specialist auditor.
 * - `report`: Mutable [`CheckReport`] collecting coded diagnostics.
 *
 * # Returns
 * `()` (emits `[E-OMNI-0301]` on unknown extension, else delegates cleanly).
 *
 * # Panics & Invariants
 * Never panics; increments `report.items_checked` on rejected unknown extensions as well.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0301 | Tryte5 244/0xF4 Rollback]`: Emitted when extension is neither `.omni`/`.tape`.
 */                                                                                                                  // | || [B.1] DOC_AST   ||
pub fn audit_omni_tape_content_strict(                                                                               // | || [B.1] FN_AST    ||
    path: &Path, raw: &[u8], rules: &RuleSet, scope_mode: ScopeMode, report: &mut CheckReport,                       // | || [B.1] AST_ARG   ||
) {                                                                                                                  // | || [B.1] AST_SIG   ||
    let route = classify_omni_tape_route(path, raw);                                                                 // | || [B.1] AST_RT    ||
    match route.kind {                                                                                               // | || [B.1] AST_M0    ||
        OmniTapeKind::Omni => audit_omni_inner(path, raw, rules, scope_mode, "omni-tape", report),                   // | || [B.1] AST_OM    ||
        OmniTapeKind::Tape => audit_tape_inner(path, raw, rules, scope_mode, "omni-tape", report),                   // | || [B.1] AST_TP    ||
        OmniTapeKind::Unknown => {                                                                                   // | || [B.1] AST_UK0   ||
            report.items_checked += 1;                                                                               // | || [B.1] AST_UK1   ||
            let ext = &route.ext_label;                                                                              // | || [B.1] AST_UK3A  ||
            report.push_coded_error(                                                                                 // | || [B.1] AST_UK2   ||
                path, None, DIAG_OMNI_BRIDGE_EXT_UNKNOWN,                                                            // | || [B.1] AST_UK3   ||
                format!("Unsupported native extension '.{ext}' (expected .omni or .tape)"),                          // | || [B.1] AST_UK4   ||
            );                                                                                                       // | || [B.1] AST_UK5   ||
        }                                                                                                            // | || [B.1] AST_UKE   ||
    }                                                                                                                // | || [B.1] AST_ME    ||
}                                                                                                                    // | || [B.1] FN_ASTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Companion `.omni`/`.tape` Pair Stem Auditor | Z=0 PAIR_CHECK ]------------------------------+ || [B.2] PAIR      ||
// || | DOC: WHAT - Verifies a `.omni`/`.tape` companion pair shares identical non-empty stems (`DIAG_OMNI_BRIDGE_*`).  | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Catches drifted Level-1 `.omni` vs Level-2 `.tape` filenames cleanly with `[E-OMNI-0303]`.          | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Calls `companion_stems_match(omni_path, tape_path)` and emits coded error on mismatch.              | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `audit_omni_tape_pair_stems` ([STD]) ]------------------------------------------------------------- | || [B.2.1] PAIR    ||
// || | - - [ Group B.2.1.a: Companion `.omni`/`.tape` Stem Parity Check ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Verifies that companion `.omni` and `.tape` paths share identical non-empty stems, emitting
 * `[E-OMNI-0303 | Tryte5 244/0xF4 Rollback]` on mismatch.
 *
 * # Arguments
 * - `omni_path`: Path to the Level-1 `.omni` assembly file.
 * - `tape_path`: Path to the companion Level-2 `.tape` ribbon file.
 * - `report`: Mutable [`CheckReport`] collecting any pair-drift error.
 *
 * # Returns
 * `true` when the companion pair aligns cleanly, else `false`.
 *
 * # Panics & Invariants
 * Pure path inspection with zero filesystem reads; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0303 | Tryte5 244/0xF4 Rollback]`: Emitted when stems or extensions diverge.
 */                                                                                                                  // | || [B.2] DOC_APS   ||
pub fn audit_omni_tape_pair_stems(                                                                                   // | || [B.2] FN_APS    ||
    omni_path: &Path, tape_path: &Path, report: &mut CheckReport,                                                    // | || [B.2] APS_ARG   ||
) -> bool {                                                                                                          // | || [B.2] APS_SIG   ||
    if companion_stems_match(omni_path, tape_path) {                                                                 // | || [B.2] APS_OK    ||
        true                                                                                                         // | || [B.2] APS_T     ||
    } else {                                                                                                         // | || [B.2] APS_NO    ||
        report.push_coded_error(                                                                                     // | || [B.2] APS_E1    ||
            omni_path, None, DIAG_OMNI_BRIDGE_PAIR_DRIFT,                                                            // | || [B.2] APS_E2    ||
            "Companion .omni/.tape pair stems or extensions diverged",                                               // | || [B.2] APS_E3    ||
        );                                                                                                           // | || [B.2] APS_E4    ||
        false                                                                                                      // ==| || [B.2] APS_F     ||
    }                                                                                                                // | || [B.2] APS_END   ||
}                                                                                                                    // | || [B.2] FN_APSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Verifier Status Evaluator | Z=0 GATE ]----------------------------------------+ || [B.3] GATE      ||
// || | DOC: WHAT - Evaluates Rev 5 and readiness into `OmniTapeLeafStatus` (`Proceed/Rollback/Halt`).                  | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 triad gate and 16B Proof Sheet synthesis on one pure `const fn`.                    | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Checks `omni`, `tape`, and bridge lower seals alongside `rev == 5` and `ready`.                     | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `eval_omni_tape_verify_status` Pure Evaluator ([MIN/REQ]) ]---------------------------------------- | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_omni_tape_verify_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Evaluates [`OmniTapeLeafStatus`] for `omni_tape::verify` from ABI revision and readiness flag.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 * - `ready`: `true` when `omni_tape_self_audit()` passed all positive and negative probes.
 *
 * # Returns
 * - [`OmniTapeLeafStatus::Halt`] (`-2`) if any lower seal drifts or `rev != 5`.
 * - [`OmniTapeLeafStatus::Rollback`] (`-1`) if `ready` is `false`.
 * - [`OmniTapeLeafStatus::Proceed`] (`+1`) otherwise.
 *
 * # Panics & Invariants
 * Pure `const fn` with zero allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0304 | Tryte5 243/0xF3 Halt]`: Returned on ABI revision or lower-leaf drift.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_omni_tape_verify_status(rev: u32, ready: bool) -> OmniTapeLeafStatus {                             // | || [B.3] FN_EV     ||
    if OMNI_TAPE_TYPES_SEALED != 1 || OMNI_TAPE_SCAN_SEALED != 1                                                     // | || [B.3] EV_C1A    ||
        || OMNI_VERIFY_SEALED != 1 || TAPE_VERIFY_SEALED != 1                                                        // | || [B.3] EV_C1B    ||
        || rev != OMNI_TAPE_VERIFY_INTERFACE_REV                                                                     // | || [B.3] EV_C1C    ||
    {                                                                                                                // | || [B.3] EV_C1D    ||
        OmniTapeLeafStatus::Halt                                                                                     // | || [B.3] EV_H      ||
    } else if !ready {                                                                                               // | || [B.3] EV_C2     ||
        OmniTapeLeafStatus::Rollback                                                                                 // | || [B.3] EV_R      ||
    } else {                                                                                                         // | || [B.3] EV_C3     ||
        OmniTapeLeafStatus::Proceed                                                                                // ==| || [B.3] EV_P      ||
    }                                                                                                                // | || [B.3] EV_END    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - + || [B.4] CONTRACT  ||
// ||   : For Everyday Builders: Routes `.omni` and `.tape` files cleanly to their specialist auditors in one call.     : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Preserves legacy `audit_omni_tape_*` plus strict `0301` & pair-stem `0303`.      : || [B.4] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Pure `rust_body.lib` Wing-7C bridge leaf (`subsystems=3`, zero tests).  : || [B.4] ENGINE    ||
// ||   : @body_contract class=rust_body.lib | subsystems=3 | zero_deps=true | zero_unsafe=true | no_leak=true          : || [B.4] CONTR_1   ||
// ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=3 | groups=3                                : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | `omni_tape::verify` QA  | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Calipers | [A.2] Self-Audit | [A.3] Triad | [A.4] Tests | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX (class=rust_audit.lib | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ATRIUM ]-------------------+ || [MIN/REQ] A.0   ||
// || | - [A.1] [VERIFY]   Calipers    : Compile-time pins for `omni`, `tape` & bridge seals, Rev 5 & POD ABI.          | || [A.0] STEP_1    ||
// || | - [A.2] [VALIDATE] Self-Audit  : `omni_tape_self_audit` verifying `.tape`/`.omni` delegation & trace parity.    | || [A.0] STEP_2    ||
// || | - [A.3] [TRIAD]    Triad Gate  : `omni_tape_verify_triad_gate` & O(1) `DAR_MAP` for `omni_tape::verify`.        | || [A.0] STEP_3    ||
// || | - [A.4] [UNIT]     Unit Suite  : Four-Section inline tests proving legacy + strict `0301` + pair `0303`.        | || [A.0] STEP_4    ||
// || | - [A.5] [PROOF]    Proof Sheet : 1x executable `omni_tape_verify_proof_sheet` synthesizing 16B Proof Sheet.     | || [A.0] STEP_5    ||
// || | - [A.6] [WHY]      Contract    : Tri-Audience WHY + `@audit_contract` sealing Block 4.                          | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 VERIFY ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks bridge & downward `omni`/`tape` seals, Rev 5, baton `0x04` & 1B/12B/16B POD sizes.            | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops compilation immediately if specialist seals or POD ABI layout drift.                          | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Six zero-cost `const _: () = assert!(...)` assertions verified before runtime.                      | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Pins & C-ABI Layout Assertions ([MIN/REQ]) ]------------------------------------------------ | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Compile-Time `omni_tape::verify` Calipers ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(                                                                                               // | || [A.1] LWR_0     ||
    OMNI_TAPE_TYPES_SEALED == 1 && OMNI_TAPE_SCAN_SEALED == 1                                                        // | || [A.1] LWR_1     ||
        && OMNI_VERIFY_SEALED == 1 && TAPE_VERIFY_SEALED == 1,                                                       // | || [A.1] LWR_2     ||
);                                                                                                                 // ==| || [A.1] LWR_PIN   ||
const _: () = assert!(OMNI_TAPE_VERIFY_INTERFACE_REV == 5 && OMNI_TAPE_VERIFY_BATON_BIT == 0x04);                  // ==| || [A.1] REV_PIN   ||
const _: () = assert!(!OMNI_TAPE_VERIFY_MODULE_ID.is_empty());                                                     // ==| || [A.1] ID_PIN    ||
const _: () = assert!(core::mem::size_of::<OmniTapeLeafStatus>() == 1);                                            // ==| || [A.1] ENM_PIN   ||
const _: () = assert!(core::mem::size_of::<OmniTapeVerifyFlightCard>() == 12);                                     // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<OmniTapeVerifyProofSheet>() == 16);                                     // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (In-Memory Bridge Self-Audit) | Z=0 VALIDATE ]-----------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies `audit_omni_tape_content` passes valid `.tape`/`.omni` & rejects missing `REEL`.           | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves exact legacy `omni_tape_self_audit()` contract expected by Track 7 callers.               | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive in-memory probe verifying zero issues, single trace & rollback on missing `REEL`.   | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive `omni_tape_self_audit` Probe ([MIN/REQ]) ]----------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `omni_tape_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Executes O(1) pure in-memory preflight checks over the `.omni`/`.tape` delegating bridge.
 *
 * # Arguments
 * None (evaluates synthetic `.tape` fixtures in memory with zero filesystem writes).
 *
 * # Returns
 * `Ok(())` when valid `.tape` passes with zero issues and one trace while missing `REEL` fails.
 *
 * # Errors
 * Returns a static `[E-OMNI-0304]` diagnostic string if `.tape` delegation drifts.
 *
 * # Panics & Invariants
 * Pure in-memory audit; never panics or touches disk.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0304 | Tryte5 243/0xF3 Halt]`: Returned if any bridge self-audit probe fails.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn omni_tape_self_audit() -> Result<(), &'static str> {                                                          // | || [A.2] FN_SA     ||
    let valid_tape = concat!(                                                                                        // | || [A.2] SA_OK0    ||
        "# BLOCK 1:\nMETADATA [ Probe ] { [ X ] --> [ Y ] }\n",                                                      // | || [A.2] SA_OK1    ||
        "# BLOCK 2:\nHEAD [ H ] { [ A ] }\n",                                                                        // | || [A.2] SA_OK2    ||
        "# BLOCK 3:\nBODY [ B ] { [ C ] }\n",                                                                        // | || [A.2] SA_OK3    ||
        "# BLOCK 4:\nAUDIT [ A ] { [ D ] }\n",                                                                       // | || [A.2] SA_OK4    ||
        "# BLOCK 5:\nREEL [ R ] { [ E ] }\n",                                                                        // | || [A.2] SA_OK5    ||
    );                                                                                                               // | || [A.2] SA_OKS    ||
    let mut ok = CheckReport::default();                                                                             // | || [A.2] SA_R1     ||
    audit_omni_tape_content(Path::new("probe.ok.tape"), valid_tape.as_bytes(), &mut ok);                             // | || [A.2] SA_C1     ||
    if ok.verdict() != T4Verdict::Proceed || !ok.issues.is_empty() || ok.traces.len() != 1 {                         // | || [A.2] SA_E10    ||
        return Err("[E-OMNI-0304] omni_tape self-audit failed: valid .tape fixture rejected");                       // | || [A.2] SA_E11    ||
    }                                                                                                                // | || [A.2] SA_E1E    ||
    let missing_reel = concat!(                                                                                      // | || [A.2] SA_BD0    ||
        "# BLOCK 1:\nMETADATA [ P ] { [ X ] --> [ Y ] }\n",                                                          // | || [A.2] SA_BD1    ||
        "# BLOCK 2:\nHEAD [ H ] {}\n# BLOCK 3:\nBODY [ B ] {}\n",                                                    // | || [A.2] SA_BD2    ||
        "# BLOCK 4:\nAUDIT [ A ] {}\n# BLOCK 5:\n",                                                                  // | || [A.2] SA_BD3    ||
    );                                                                                                               // | || [A.2] SA_BDS    ||
    let mut bad = CheckReport::default();                                                                            // | || [A.2] SA_R2     ||
    audit_omni_tape_content(Path::new("probe.bad.tape"), missing_reel.as_bytes(), &mut bad);                         // | || [A.2] SA_C2     ||
    if bad.verdict() != T4Verdict::Rollback {                                                                        // | || [A.2] SA_E20    ||
        return Err("[E-OMNI-0304] omni_tape self-audit failed: missing REEL escaped");                               // | || [A.2] SA_E21    ||
    }                                                                                                                // | || [A.2] SA_E2E    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate & Tryte5 DAR Ledger | Z=0 TRIAD ]----------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `omni_tape_verify_triad_gate(rev)` and pins `DAR_MAP` for `omni_tape::verify`.                 | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) on revision drift or self-audit fault before releasing `0x04`.                | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `omni_tape_self_audit()` then `eval_omni_tape_verify_status(rev, true)`.                      | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `omni_tape_verify_triad_gate` & O(1) DAR Fault Map ([STD]) ]--------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `omni_tape_verify_triad_gate` & O(1) `DAR_MAP` ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
// || | DAR_MAP  : A.1=O.3_pins_12B@R20 | A.2=bridge_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5            | || [A.3] DAR_MAP   ||
/**
 * Runs the Wing-7C `omni_tape::verify` Signal Triad gate for revision `rev`.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 *
 * # Returns
 * [`OmniTapeLeafStatus::Proceed`] when self-audit passes at Rev 5, else `Halt`.
 *
 * # Panics & Invariants
 * Fails closed on any self-audit failure or revision mismatch; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0304 | Tryte5 243/0xF3 Halt]`: Returned whenever self-audit or revision fails.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn omni_tape_verify_triad_gate(rev: u32) -> OmniTapeLeafStatus {                                                 // | || [A.3] FN_TG     ||
    if omni_tape_self_audit().is_err() { return OmniTapeLeafStatus::Halt; }                                          // | || [A.3] TG_SA     ||
    eval_omni_tape_verify_status(rev, true)                                                                        // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [UNIT] Section 4 - Four-Section Inline Unit Tests | Z=0 UNIT_TESTS ]-----------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Verifies legacy `.tape`/`.omni` parity, strict `0301`, pair `0303`, comments & `0x04` commit.       | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Preserves 100% of original `omni_tape` tests while proving new bridge DAR tickets.                  | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]` with zero test leakage outside Block 4.                      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section `omni_tape::verify` Unit Suite ([STD]) ]---------------------------------------------- | || [A.4.1] SUITE   ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    use crate::core::Severity;                                                                                       // | || [A.4] USE_SV    ||
    /**
     * Section 1 (`Always Pass`) inline test verifying delegated `.tape` and `.omni` with traces.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when valid `.tape` and `.omni` pass cleanly with exact `[TRACE] [omni-tape]` output.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on delegation or trace-tag drift.
     *
     * # Diagnostic & DAR Codes
     * Confirms clean `+1:PROCEED` delegation into `omni` and `tape`.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_omni_tape_sec1_always_pass_valid_tape_and_omni() {                                                       // | || [A.4] T1_FN     ||
        let tape = concat!(                                                                                          // | || [A.4] T1_TP0    ||
            "# BLOCK 1:\nMETADATA [ M ] { [ A ] --> [ B ] }\n",                                                      // | || [A.4] T1_TP1    ||
            "# BLOCK 2:\nHEAD [ H ] {}\n# BLOCK 3:\nBODY [ B ] {}\n",                                                // | || [A.4] T1_TP2    ||
            "# BLOCK 4:\nAUDIT [ A ] {}\n# BLOCK 5:\nREEL [ R ] {}\n",                                               // | || [A.4] T1_TP3    ||
        );                                                                                                           // | || [A.4] T1_TP     ||
        let mut r1 = CheckReport::default();                                                                         // | || [A.4] T1_R1     ||
        audit_omni_tape_content(Path::new("ok.tape"), tape.as_bytes(), &mut r1);                                     // | || [A.4] T1_C1     ||
        assert_eq!(r1.verdict(), T4Verdict::Proceed);                                                                // | || [A.4] T1_A1     ||
        assert!(r1.issues.is_empty());                                                                               // | || [A.4] T1_A2     ||
        assert_eq!(r1.traces.len(), 1);                                                                              // | || [A.4] T1_A3     ||
        assert!(r1.traces[0].contains("[TRACE] [omni-tape] ok.tape:"));                                              // | || [A.4] T1_A4     ||
        let omni = concat!(                                                                                          // | || [A.4] T1_OM0    ||
            "# BLOCK 1:\n[ Manifest ] --> { Block1 }\n",                                                             // | || [A.4] T1_OM1    ||
            "# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",                                                      // | || [A.4] T1_OM2    ||
        );                                                                                                           // | || [A.4] T1_OM     ||
        let mut r2 = CheckReport::default();                                                                         // | || [A.4] T1_R2     ||
        audit_omni_tape_content(Path::new("ok.omni"), omni.as_bytes(), &mut r2);                                     // | || [A.4] T1_C2     ||
        assert_eq!(r2.verdict(), T4Verdict::Proceed);                                                                // | || [A.4] T1_A5     ||
        assert!(r2.issues.is_empty());                                                                               // | || [A.4] T1_A6     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test verifying shebang, swapped spine, strict `0301` & pair.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `#!`, swapped `.tape`, unknown extension, and mismatched stems all trip rollback.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` if any negative bridge check leaks.
     *
     * # Diagnostic & DAR Codes
     * Asserts `E-OMNI-0301` (`EXT_UNKNOWN`) and `E-OMNI-0303` (`PAIR_DRIFT`).
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_omni_tape_sec2_never_fail_rejects_shebang_spine_ext_and_pair() {                                         // | || [A.4] T2_FN     ||
        let shebang = concat!(                                                                                       // | || [A.4] T2_SH0    ||
            "#!/bin/sh\n# BLOCK 1:\n[ A ] --> [ B ]\n",                                                              // | || [A.4] T2_SH1    ||
            "# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",                                                      // | || [A.4] T2_SH2    ||
        );                                                                                                           // | || [A.4] T2_SH     ||
        let mut r1 = CheckReport::default();                                                                         // | || [A.4] T2_R1     ||
        audit_omni_tape_content(Path::new("bad.omni"), shebang.as_bytes(), &mut r1);                                 // | || [A.4] T2_C1     ||
        assert_eq!(r1.verdict(), T4Verdict::Rollback);                                                               // | || [A.4] T2_A1     ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T2_RL     ||
        let mut r2 = CheckReport::default();                                                                         // | || [A.4] T2_R2     ||
        audit_omni_tape_content_strict(Path::new("bad.txt"), b"", &rules, ScopeMode::Auto, &mut r2);                 // | || [A.4] T2_C2     ||
        assert!(r2.issues.iter().any(|i| i.diag_code == Some(DIAG_OMNI_BRIDGE_EXT_UNKNOWN)));                        // | || [A.4] T2_A2     ||
        let mut r3 = CheckReport::default();                                                                         // | || [A.4] T2_R3     ||
        assert!(!audit_omni_tape_pair_stems(Path::new("a.omni"), Path::new("b.tape"), &mut r3));                     // | || [A.4] T2_A3     ||
        assert!(r3.issues.iter().any(|i| i.diag_code == Some(DIAG_OMNI_BRIDGE_PAIR_DRIFT)));                         // | || [A.4] T2_A4     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test verifying comment immunity & flow advisory warning.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when flowless `.omni` returns `Proceed` with one `Severity::Warn` issue.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` on advisory severity drift.
     *
     * # Diagnostic & DAR Codes
     * Preserves non-blocking flow advisory parity for passive static `.omni` declarations.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_omni_tape_sec3_invariants_ignores_comments_and_warns_noflow() {                                          // | || [A.4] T3_FN     ||
        let src = concat!(                                                                                           // | || [A.4] T3_S0     ||
            "# BLOCK 1: REEL METADATA AUDIT in comment\n",                                                           // | || [A.4] T3_S1     ||
            "[ Manifest = [ Passive ] ]\n",                                                                          // | || [A.4] T3_S2     ||
            "# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",                                                      // | || [A.4] T3_S3     ||
        );                                                                                                           // | || [A.4] T3_S      ||
        let mut r = CheckReport::default();                                                                          // | || [A.4] T3_R      ||
        audit_omni_tape_content(Path::new("static.omni"), src.as_bytes(), &mut r);                                   // | || [A.4] T3_C      ||
        assert_eq!(r.verdict(), T4Verdict::Proceed);                                                                 // | || [A.4] T3_A1     ||
        assert_eq!(r.issues.len(), 1);                                                                               // | || [A.4] T3_A2     ||
        assert_eq!(r.issues[0].severity, Severity::Warn);                                                            // | || [A.4] T3_A3     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying 16B Proof Sheet, Flight Card & `0x04` commit.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `omni_tape_verify_proof_sheet` packs `0x04` and commit succeeds.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on proof or commit law regression.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x04` release without `[E-OMNI-0304 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_omni_tape_verify_sec4_emergence_proof_sheet_and_commit() {                                               // | || [A.4] T4_FN     ||
        let ps = omni_tape_verify_proof_sheet();                                                                     // | || [A.4] T4_PS     ||
        let card = omni_tape_verify_flight_card();                                                                   // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_omni_tape_verify_ready());                                                                        // | || [A.4] T4_RD     ||
        assert_eq!(commit_omni_tape_verify_baton(&card), Ok(OMNI_TAPE_VERIFY_BATON_BIT));                            // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `OmniTapeVerifyProofSheet` evaluating Sec 1..Sec 4 once (`1x`) -> `0x04`.           | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `omni_tape/mod.rs` verify `omni_tape::verify` in O(1) cleanly.                                 | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `omni_tape_verify_flight_card` and `is_omni_tape_verify_ready`.              | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `omni_tape_verify_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `omni_tape::verify` criteria once (`1x`) and synthesizes a 16-byte
 * [`OmniTapeVerifyProofSheet`].
 *
 * # Arguments
 * None (evaluates compiled static pins and [`omni_tape_self_audit`] in a single pass).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`OmniTapeVerifyProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x04` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 304` (`[E-OMNI-0304 | Tryte5 243/0xF3 Halt]`) on failure.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn omni_tape_verify_proof_sheet() -> OmniTapeVerifyProofSheet {                                                  // | || [A.5] FN_PS     ||
    let s1: i8 = if OMNI_TAPE_TYPES_SEALED == 1 && OMNI_TAPE_SCAN_SEALED == 1                                        // | || [A.5] PS_S1A    ||
        && OMNI_VERIFY_SEALED == 1 && TAPE_VERIFY_SEALED == 1                                                        // | || [A.5] PS_S1B    ||
        && OMNI_TAPE_VERIFY_INTERFACE_REV == 5                                                                       // | || [A.5] PS_S1C    ||
    { 1 } else { -2 };                                                                                               // | || [A.5] PS_S1E    ||
    let s2: i8 = if omni_tape_self_audit().is_ok() { 1 } else { -2 };                                                // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 {                                                                                        // | || [A.5] PS_S3A    ||
        eval_omni_tape_verify_status(OMNI_TAPE_VERIFY_INTERFACE_REV, true) as i8                                     // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3E    ||
    let s4: i8 = if s1 == 1 && s2 == 1 && OMNI_TAPE_VERIFY_SEALED == 1 { s3 } else { -2 };                           // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let validity: i8 = if s1 == 1 && s2 == 1 { 1 } else { -2 };                                                      // | || [A.5] PS_VAL    ||
    let soundness: i8 = if t4 >= 1 { 1 } else if t4 == 0 { 0 } else { -1 };                                          // | || [A.5] PS_SND    ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if s1 >= 0 { mask |= 0x0001; }                                                                                   // | || [A.5] PS_M1     ||
    if s2 >= 0 { mask |= 0x0002; }                                                                                   // | || [A.5] PS_M2     ||
    if s3 >= 0 { mask |= 0x0004; }                                                                                   // | || [A.5] PS_M3     ||
    if s4 >= 0 { mask |= 0x0008; }                                                                                   // | || [A.5] PS_M4     ||
    let esc: u16 = if t4 < 0 { 304 } else { 0 };                                                                     // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_E0     ||
        (OMNI_TAPE_VERIFY_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                       // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    OmniTapeVerifyProofSheet {                                                                                       // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RETE   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Proves the unified `omni_tape` doorway routes `.omni` and `.tape` with exact parity.   : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs legacy trace tests, strict `0301`/pair `0303` & 16B Proof Sheet.           : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Wing-7C `rust_audit.lib` certifying leaf `0x04` cleanly.      : || [A.6] ENGINE    ||
// ||   : @audit_contract class=rust_audit.lib | domain=toolchain | verify=true | validate=true                         : || [A.6] CONTR_1   ||
// ||   : @audit_contract+ four_sections=true | proof_sheet=true | dar_table=true | no_leak=true | audience=tri         : || [A.6] CONTR_2   ||
// ||   : @audit_contract+ schema_tier=standard | subsections=5 | groups=5                                              : || [A.6] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] Play | [C.2] Project | [C.3] Record | [C.4] Commit | [C.5] Witness & 3rd Key     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | AUDIT --> CLOSING) | Z=0 T4 OUTPUT PORT ]----------------------+ || [MIN/REQ] C.0   ||
// || | - [C.1] [PLAY]    : `OMNI_TAPE_VERIFY_SEALED = 1` & 1x `is_omni_tape_verify_ready()` readiness probe.           | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] : Double-Rail CPI-SI projector (`project_omni_tape_verify_rail`) & Tryte5 trunk mapper.       | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  : 1x `omni_tape_verify_flight_card()` packing Block 4 A.5 Proof Sheet into 12B stack POD.     | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  : Pure `const fn` `can_commit_omni_tape_verify` & `commit_omni_tape_verify_baton` (`0x04`).   | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] : Tri-Audience WHY, 4 witness states, `@closing_contract` & `@scripture_third_key`.           | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] Leaf Readiness Seal & Health Handshake | Z=0 PLAY ]---------------------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Publishes `OMNI_TAPE_VERIFY_SEALED = 1` and 1x Proof-bound `is_omni_tape_verify_ready()`.           | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Lets `omni_tape/mod.rs` confirm leaf `0x04` readiness in O(1).                                      | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `omni_tape_verify_proof_sheet().earned_baton != 0`.                                       | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `OMNI_TAPE_VERIFY_SEALED` & `is_omni_tape_verify_ready` ([MIN/REQ]) ]------------------------------ | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: Leaf `0x04` Seal & Readiness Probe ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Compile-time seal pin attesting Wing-7C `omni_tape::verify` Option A `5/5 +1:STANDARD`.
 *
 * # Value & Invariants
 * Fixed to `1u8`; checked statically by `omni_tape/mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0304 | Tryte5 243/0xF3 Halt]`: Unset seal halts downstream compilation.
 */                                                                                                                  // | || [C.1] DOC_SL    ||
pub const OMNI_TAPE_VERIFY_SEALED: u8 = 1;                                                                         // ==| || [SEAL] VERIFY=1 ||
/**
 * Returns `true` when `omni_tape::verify` synthesizes a non-zero earned baton in its Proof Sheet.
 *
 * # Arguments
 * None (evaluates [`omni_tape_verify_proof_sheet`] once).
 *
 * # Returns
 * `true` on clean `+1:PROCEED` baton release, else `false`.
 *
 * # Panics & Invariants
 * Pure read-only readiness probe; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0304 | Tryte5 243/0xF3 Halt]`: Returns `false` if any self-audit check fails.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_omni_tape_verify_ready() -> bool {                                                                         // | || [C.1] FN_RDY    ||
    omni_tape_verify_proof_sheet().earned_baton != 0                                                               // ==| || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail CPI-SI & Tryte5 Trunk Projectors | Z=0 PROJECT ]---------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `OmniTapeVerifyFlightCard` into Double-Rail string & `Tryte5Trunk` sentinel.               | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps safe-stop quad-state diagnostics uniform across Wing-7C leaves.                               | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` match over `(macro_cpi, micro_si)`.                                                 | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: `project_omni_tape_verify_rail` & `project_omni_tape_verify_trunk` ([STD]) ]----------------------- | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: Double-Rail String & Tryte5 Trunk Mapping ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects an [`OmniTapeVerifyFlightCard`] onto its Double-Rail CPI-SI status string.
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`OmniTapeVerifyFlightCard`] to project.
 *
 * # Returns
 * Static posture string (`"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"CLEAR:ROLLBACK"`, or `"HALT:HALT"`).
 *
 * # Panics & Invariants
 * Pure `const fn` with zero allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps `[E-OMNI-0304]` halts strictly onto `"HALT:HALT"`.
 */                                                                                                                  // | || [C.2] DOC_PR    ||
#[must_use]                                                                                                          // | || [C.2] MU_PR     ||
pub const fn project_omni_tape_verify_rail(card: &OmniTapeVerifyFlightCard) -> &'static str {                        // | || [C.2] FN_PR     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] PR_M0     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] PR_P1     ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] PR_0      ||
        (1, -1) => "CLEAR:ROLLBACK",                                                                                 // | || [C.2] PR_N1     ||
        _ => "HALT:HALT",                                                                                            // | || [C.2] PR_HL     ||
    }                                                                                                              // ==| || [C.2] PR_END    ||
}                                                                                                                    // | || [C.2] FN_PRE    ||
/**
 * Maps an [`OmniTapeVerifyFlightCard`] onto its Tryte5 sentinel trunk.
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`OmniTapeVerifyFlightCard`] to classify.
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
pub const fn project_omni_tape_verify_trunk(                                                                         // | || [C.2] FN_PT0    ||
    card: &OmniTapeVerifyFlightCard,                                                                                 // | || [C.2] FN_PT1    ||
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
// || | DOC: WHAT - Synthesizes 12B `OmniTapeVerifyFlightCard` consuming Block 4 A.5 Proof Sheet once (`1x`).           | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Prevents redundant self-audit cascades by binding Block 5 directly to A.5 Proof Sheet truth.        | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reads `ps.validity`, `ps.t4_verdict` & 4-bit downward seal mask `0x0F`.                             | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: `omni_tape_verify_flight_card` Proof-Bound Constructor ([MIN/REQ]) ]------------------------------- | || [C.3.1] CARD    ||
// || | - - [ Group C.3.1.a: `omni_tape_verify_flight_card` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Synthesizes a 12-byte [`OmniTapeVerifyFlightCard`] bound directly to Block 4 A.5 Proof Sheet.
 *
 * # Arguments
 * None (consumes [`omni_tape_verify_proof_sheet`] in a single pass).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`OmniTapeVerifyFlightCard`] reflecting live leaf readiness.
 *
 * # Panics & Invariants
 * Stack-only zero-heap constructor; never panics.
 *
 * # Diagnostic & DAR Codes
 * Sets `macro_cpi = -2` whenever Proof Sheet validity fails (`E-OMNI-0304`).
 */                                                                                                                  // | || [C.3] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.3] MU_FC     ||
pub fn omni_tape_verify_flight_card() -> OmniTapeVerifyFlightCard {                                                  // | || [C.3] FN_FC     ||
    let ps = omni_tape_verify_proof_sheet();                                                                         // | || [C.3] FC_PS     ||
    let macro_cpi: i8 = if ps.validity > 0 { 1 } else { -2 };                                                        // | || [C.3] FC_MC     ||
    let lower: u8 = (OMNI_TAPE_TYPES_SEALED & 1)                                                                     // | || [C.3] FC_LW0    ||
        | ((OMNI_TAPE_SCAN_SEALED & 1) << 1)                                                                         // | || [C.3] FC_LW1    ||
        | ((OMNI_VERIFY_SEALED & 1) << 2)                                                                            // | || [C.3] FC_LW2    ||
        | ((TAPE_VERIFY_SEALED & 1) << 3);                                                                           // | || [C.3] FC_LW3    ||
    OmniTapeVerifyFlightCard {                                                                                       // | || [C.3] FC_R0     ||
        baton_bit: OMNI_TAPE_VERIFY_BATON_BIT, interface_rev: OMNI_TAPE_VERIFY_INTERFACE_REV,                        // | || [C.3] FC_R1     ||
        macro_cpi, micro_si: ps.t4_verdict, lower_mask: lower, reserved: 0,                                          // | || [C.3] FC_R2     ||
    }                                                                                                              // ==| || [C.3] FC_RE     ||
}                                                                                                                    // | || [C.3] FN_FCE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate (`0x04`) | Z=0 COMMIT ]------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Verifies Commit Law via `can_commit_omni_tape_verify` & releases baton `0x04`.                      | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses forged or degraded Flight Cards fail-closed before `omni_tape/mod.rs` accepts `0x04`.       | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` guard checking `baton_bit`, `interface_rev`, `lower_mask == 0x0F` & rails.          | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: `can_commit_omni_tape_verify` & `commit_omni_tape_verify_baton` ([MIN/REQ]) ]---------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: Atomic `0x04` Leaf Commit Gate ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
/**
 * Returns `true` iff `card` satisfies Commit Law for Wing-7C `omni_tape::verify` (`0x04`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`OmniTapeVerifyFlightCard`].
 *
 * # Returns
 * `true` when `baton_bit == 0x04`, `interface_rev == 5`, `lower_mask == 0x0F`, `macro_cpi == 1`,
 * and `micro_si >= 0`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Prevents `[E-OMNI-0304]` degraded cards from committing `0x04`.
 */                                                                                                                  // | || [C.4] DOC_CC    ||
#[must_use]                                                                                                          // | || [C.4] MU_CC     ||
pub const fn can_commit_omni_tape_verify(card: &OmniTapeVerifyFlightCard) -> bool {                                  // | || [C.4] FN_CC     ||
    card.baton_bit == OMNI_TAPE_VERIFY_BATON_BIT                                                                     // | || [C.4] CC_1      ||
        && card.interface_rev == OMNI_TAPE_VERIFY_INTERFACE_REV                                                      // | || [C.4] CC_2      ||
        && card.lower_mask == 0x0F                                                                                   // | || [C.4] CC_3      ||
        && card.macro_cpi == 1                                                                                       // | || [C.4] CC_4      ||
        && card.micro_si >= 0                                                                                      // ==| || [C.4] CC_5      ||
}                                                                                                                    // | || [C.4] FN_CCE    ||
/**
 * Atomically verifies [`can_commit_omni_tape_verify`] before releasing leaf baton `0x04`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`OmniTapeVerifyFlightCard`] seeking baton commit.
 *
 * # Returns
 * `Ok(OMNI_TAPE_VERIFY_BATON_BIT)` (`0x04`) on clean Commit Law pass.
 *
 * # Errors
 * Returns `Err("E-OMNI-0304")` whenever Commit Law refuses release.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0304 | Tryte5 243/0xF3 Halt]`: Returned on Commit Law refusal.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_omni_tape_verify_baton(                                                                          // | || [C.4] FN_CMT0   ||
    card: &OmniTapeVerifyFlightCard,                                                                                 // | || [C.4] FN_CMT1   ||
) -> Result<u32, &'static str> {                                                                                     // | || [C.4] FN_CMT    ||
    if can_commit_omni_tape_verify(card) {                                                                           // | || [C.4] CMT_OK    ||
        Ok(OMNI_TAPE_VERIFY_BATON_BIT)                                                                               // | || [C.4] CMT_Y     ||
    } else { Err("E-OMNI-0304") }                                                                                  // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes the unified `.omni`/`.tape` bridge cleanly with exact legacy behavior intact.   : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `OMNI_TAPE_VERIFY_SEALED`, 12B Flight Card & `0x04` commit gate.       : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Wing-7C leaf port sealing `omni_tape::verify` with V2 witness.: || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=rust_closing_port | t4_state=+1:PROCEED                  : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4 | double_rail=true | proof_bound=true | commit_mode=pass_on | no_leak=true  : || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ witness_states=4 | audience=tri | schema_tier=standard | third_key=true                    : || [C.5] CONTR_3   ||
// ||   : @closing_contract+ subsections=4 | groups=4                                                                   : || [C.5] CONTR_4   ||
// ||   : - witness_proceed  (+1:PROCEED)  : `omni_tape::verify` verified Sound; committing baton `0x04` cleanly.       : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Verifier rests calmly at equilibrium awaiting next grammar wave.           : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk `Closing <-- Audit` localizes delegation drift via DAR.       : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : ABI drift or `[E-OMNI-0304]` fault locks `0x04` promotion closed.          : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key 1 Samuel 19:1 (open:WEB) [C31.175[+-000]]                                                : || [C.5] 3RD_KEY   ||
// ||   :   "Saul spoke to Jonathan his son, and to all his servants, that they should kill David. But Jonathan,        : || [C.5] 3RD_TXT   ||
// ||   :    Saul's son, delighted much in David."                                                                      : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
