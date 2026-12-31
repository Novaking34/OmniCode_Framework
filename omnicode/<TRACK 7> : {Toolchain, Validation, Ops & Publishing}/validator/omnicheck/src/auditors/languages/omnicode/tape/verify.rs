// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7C .tape Auditor Verify Leaf       | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/languages/omnicode/tape/verify.rs                               | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.languages.omnicode.tape.verify                      | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.omnicode.tape                                      | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7C (`0x0002`) - Native `.tape` Spine Verifier, W^X Gate & DAR Emitter (`0x04`)      | || [M.2] LAYER     ||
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
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck` Wing 7C Native `.tape` Capsule)               | || [M.4] SYSTEM    ||
// || | @role          Verify `.tape` 5-Section Monotonic Spine, Six-Clause Posture, W^X & Emit `DIAG_OMNI_TAPE_*`      | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7C `.tape` Verify Leaf)                      | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) whole-file and block-unit `.tape` audit + `tape_self_audit()` in-memory fixture gate        | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x04 (verify) | IDEAL=WholeFile + BlockUnit | MAX=Rung-2 .tape Ribbons      | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: tape/mod.rs | below: tape/types.rs + tape/scan.rs + Rungs 1..6 (`0x007F`)                | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Enforces monotonic `METADATA..HEAD..BODY..AUDIT..REEL` spine and W^X (`#!` banned) cleanly.   | || [M.6] INVAR 2   ||
// || |                3. Emits coded `DIAG_OMNI_TAPE_0201..0204` tickets while keeping `tier_1_working` grammar free.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 1 Kings 15:31                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "Now the rest of the acts of Nadab, and all that he did, are they not written in the book of the            : || [Z:-1] KJV_TXT  ||
// ||   :    chronicles of the kings of Israel?"                                                                        : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web 1 Kings 16:14                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "Now the rest of the acts of Elah, and all that he did, aren't they written in the book of the chronicles   : || [Z:-1] WEB_TXT  ||
// ||   :    of the kings of Israel?"                                                                                   : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C38.46[-0+-0]] (1 Kings 15:31) | [C38.63[-+0--]] (1 Kings 16:14) dual-witness coordinates     : || [Z:-1] ANCHOR   ||
// ||   : @principle     Verified `.tape` ribbons preserve strict 5-section order while welcoming living prose syntax   : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:88ed78fda7be8c7c3fee999e:5a32bb3cecacdd145a86a6386d89d5718fdc1be8fe01391d      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Verifies native `.tape` files so all five ribbon sections appear in strict order     : || [M.8] HUMAN     ||
// ||   :     and files stay safe and non-executable (`W^X`) without prematurely locking evolving syntax.               : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `audit_tape_content_with_rules`, `audit_tape_file_with_rules`,      : || [M.8] INTERMED  ||
// ||   :     `audit_tape_block_unit_with_rules`, and `tape_self_audit()` backed by `DIAG_OMNI_TAPE_0201..0204`.        : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Wing-7C `.tape` verify leaf (`0x04`) completing the 3-leaf capsule    : || [M.8] ENGINE    ||
// ||   :     DAG (`0x01|0x02|0x04 == 0x07`) strictly downward over Rungs `1..6` (`0x007F`).                            : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, native `.tape` verifier contract, and ALGO-02 V2 witness locked; yielding Static Hemisphere X.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Native `.tape` Policy Verifier     | [Z:+1] OPEN   || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Module Doc | [O.2] Imports | [O.3] Pins | [O.4] Proof PODs | [O.5..6] Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index (class=rust_opening.lib | O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------------+ || [MIN/REQ] O.0   ||
// || | - [O.1] Module Doc  : Inner `/*! ... */` documentation for Wing-7C `omnicode::tape::verify`.                    | || [O.0] ITEM_1    ||
// || | - [O.2] Imports     : Downward `tape::{types,scan}`, Rung-6 5-Block auditors & `core` hygiene/scope helpers.    | || [O.0] ITEM_2    ||
// || | - [O.3] Pins        : Rev 5, leaf baton `0x04`, and `TAPE_VERIFY_MODULE_ID`.                                    | || [O.0] ITEM_3    ||
// || | - [O.4] Proof PODs  : Fixed 12-byte `TapeVerifyFlightCard` and 16-byte `TapeVerifyProofSheet` C-ABI PODs.       | || [O.0] ITEM_4    ||
// || | - [O.5..6] Posture  : Tri-Audience mental model and `@intake_posture` gate into Block 3.                        | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module-Level Rustdoc Header | Z=0 DOCS ]---------------------------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Documents Wing-7C `omnicode::tape::verify` 5-stage spine verifier and Rung-6 dispatch.              | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Enforces monotonic `METADATA -> HEAD -> BODY -> AUDIT -> REEL`, W^X & 5-Block contracts.            | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Inner `/*! ... */` module rustdoc verified cleanly under `cargo doc -D warnings`.                   | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Inner Module Documentation ([MIN/REQ]) ]----------------------------------------------------------- | || [O.1.1] DOC     ||
// || | - - [ Group O.1.1.a: `omnicode::tape::verify` Module Rustdoc ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Policy verifier and Rung-6 5-Block dispatcher for native `.tape` keyword ribbons inside Wing 7C
 * (`auditors::languages::omnicode::tape::verify`).
 *
 * # Purpose
 * Enforces `W^X` passivity (zero `#!` shebang), 7-bit ASCII / LF / column hygiene, monotonic
 * `rules.tape_spine` (`METADATA -> HEAD -> BODY -> AUDIT -> REEL`) ordering, spatial border and
 * flow advisories, and full Rung-6 `framework::{metadata..closing}` checks under `OmniTape`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0201 | Tryte5 244/0xF4 Rollback]`: Missing or out-of-order `.tape` spine section.
 * - `[E-OMNI-0202 | Tryte5 244/0xF4 Rollback]`: Missing spatial borders or directional flow ops.
 * - `[E-OMNI-0203 | Tryte5 243/0xF3 Halt]`: `W^X` `#!` shebang violation on Line 1.
 * - `[E-OMNI-0204 | Tryte5 243/0xF3 Halt]`: Verifier self-audit or Proof Sheet fault.
 */                                                                                                                  // | || [O.1] MOD_DOCE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Approved Downward Crate Imports | Z=0 IMPORTS ]--------------------------------------------------------+ || [O.2] IMPORTS   ||
// || | DOC: WHAT - Imports `tape::{types,scan}`, Rung-6 5-Block auditors & `core` hygiene/scope helpers.               | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict intra-capsule downward flow (`types -> scan -> verify`) with zero upward coupling.  | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports only (`zero_deps`, zero glob imports).                                       | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Approved Downward Crate Imports ([MIN/REQ]) ]------------------------------------------------------ | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Downward `tape::{types,scan}` & Rung 6 Framework Imports ] - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PATH  ||
use super::scan::{TAPE_SCAN_SEALED, scan_tape_source};                                                               // | || [O.2] USE_SC    ||
use super::types::{                                                                                                  // | || [O.2] USE_TY0   ||
    DIAG_OMNI_TAPE_CLAUSE_OR_LOWER, DIAG_OMNI_TAPE_SPINE_ORDER, DIAG_OMNI_TAPE_WX_OR_CLASS,                          // | || [O.2] USE_TY1   ||
    TAPE_TYPES_SEALED, TapeLeafStatus,                                                                               // | || [O.2] USE_TY2   ||
};                                                                                                                   // | || [O.2] USE_TYE   ||
use crate::auditors::framework::audit::audit_audit_scoped;                                                           // | || [O.2] USE_AU    ||
use crate::auditors::framework::body::audit_body_scoped;                                                             // | || [O.2] USE_BD    ||
use crate::auditors::framework::closing::audit_closing_scoped;                                                       // | || [O.2] USE_CL    ||
use crate::auditors::framework::metadata::{MetadataFileKind, audit_metadata_scoped};                                 // | || [O.2] USE_MT    ||
use crate::auditors::framework::opening::audit_opening_scoped;                                                       // | || [O.2] USE_OP    ||
use crate::core::{                                                                                                   // | || [O.2] USE_CR0   ||
    CheckReport, ScopeMode, T4Verdict, audit_common_hygiene_scoped, detect_audit_scope,                              // | || [O.2] USE_CR1   ||
};                                                                                                                   // | || [O.2] USE_CRE   ||
use crate::rules::RuleSet;                                                                                           // | || [O.2] USE_RL    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Leaf Baton & Module Identity Pins | Z=0 CONSTANTS ]--------------------------------+ || [O.3] PINS      ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x04`, and `TAPE_VERIFY_MODULE_ID`.                                        | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors downward interlocks (`types` + `scan`) and static ABI calipers in Block 4 `A.1`.            | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Static `pub const` pins verified at compile time prior to runtime auditing.                         | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Baton & Module Identity Pins ([MIN/REQ]) ]----------------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Immutable `tape::verify` Constants ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/**
 * Interface revision pin locked by Wing-7C `tape::verify` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed to `5u32`; verified at compile time in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0204 | Tryte5 243/0xF3 Halt]`: Revision drift halts verifier commit.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const TAPE_VERIFY_INTERFACE_REV: u32 = 5;                                                                      // ==| || [PIN] REV=5     ||
/**
 * Intra-capsule leaf baton bit owned by `tape::verify` (`0x04`).
 *
 * # Value & Invariants
 * Disjoint bit `0x04` OR-ed with `types` (`0x01`) and `scan` (`0x02`) into `0x07`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0204 | Tryte5 243/0xF3 Halt]`: Unset bit blocks `tape/mod.rs` rollup.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const TAPE_VERIFY_BATON_BIT: u32 = 0x04;                                                                       // ==| || [PIN] BIT=0x04  ||
/**
 * Canonical dot-separated module identifier for `tape::verify` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Fixed string `"omnicode.track7.validator.omnicheck.auditors.languages.omnicode.tape.verify"`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0204 | Tryte5 243/0xF3 Halt]`: Verified unique by `tape/mod.rs`.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const TAPE_VERIFY_MODULE_ID: &str =                                                                              // | || [O.3] MID_0     ||
    "omnicode.track7.validator.omnicheck.auditors.languages.omnicode.tape.verify";                                 // ==| || [PIN] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: C-ABI Flight Card & Proof Sheet PODs | Z=0 ONTOLOGY ]--------------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Declares exact 12-byte `TapeVerifyFlightCard` and 16-byte `TapeVerifyProofSheet` PODs.              | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Carries zero-heap O(1) verifier readiness and self-audit proofs upward to `tape/mod.rs`.            | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` zero-padding layouts locked statically in Block 4 `A.1`.                               | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: `TapeVerifyFlightCard` & `TapeVerifyProofSheet` ([STD]) ]------------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: 12B Flight Card & 16B Proof Sheet PODs ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `tape::verify`.
 *
 * # Fields
 * - `baton_bit`: Disjoint leaf baton (`TAPE_VERIFY_BATON_BIT == 0x04`).
 * - `interface_rev`: Locked Rev-5 ABI pin (`5`).
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `lower_mask` / `reserved`: Lower leaf witness (`0x03` = types|scan) and zero tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0204 | Tryte5 243/0xF3 Halt]`: Returned when Commit Law refuses release.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct TapeVerifyFlightCard {                                                                                    // | || [O.4] FC_DEF    ||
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
     * Lower leaf seal witness mask (`0x03` = `types` | `scan`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub lower_mask: u8,                                                                                              // | || [POD] LOWER     ||
    /**
     * Zero alignment tail (`0`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD for `tape::verify`.
 *
 * # Fields
 * - `earned_baton`: Packed baton word (`0x04` in high 16 bits when valid and sound, else `0`).
 * - `criteria_mask` / `escalation_code`: 4-bit pass mask (`0x000F`) and DAR subcode (`0`/`204`).
 * - `sec1_verify..sec4_emerge`, `validity`, `soundness`, `t4_verdict`, `reserved`: T4 verdicts.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `16` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0204 | Tryte5 243/0xF3 Halt]`: Encodes `escalation_code = 204` on fault.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct TapeVerifyProofSheet {                                                                                    // | || [O.4] PS_DEF    ||
    /**
     * Packed baton word (`0x04` in high 16 bits when valid and sound, else `0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Sec 1..Sec 4 (`0x000F` on full pass).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * DAR escalation subcode (`0` none, `204` halt).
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
// ||   : For Everyday Builders: Confirms `.tape` ribbons keep all 5 stages in exact order without executable headers.  : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Pairs `tape::scan` spine order checks with W^X locks and Rung-6 5-Block grading. : || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Wing-7C leaf (`0x04`) powering `tape` and `omni_tape` bridge. : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Native `.tape` Verifier & Rung-6 Dispatch | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] Core Verifier | [B.2] Entrypoints | [B.3] Status Gate | [B.4] Tri-Aud WHY       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Verifier Map (class=rust_body.lib | B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 MAP ]-----+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Core Verifier   : `audit_tape_inner` & `audit_tape_content_scoped` (spine, W^X & Rung-6).    | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Entrypoints     : `audit_tape_content_with_rules` & `audit_tape_content` wrappers.           | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Status Gate     : `eval_tape_verify_status` pure `const fn` quad-state evaluator.            | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Aud WHY     : Zero-`#[test]` Body boundary + `@body_contract` handoff to Block 4.        | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Core `.tape` Policy Verifier & Rung-6 5-Block Dispatch | Z=0 VERIFIER ]-----------------------+ || [B.1] VERIFIER  ||
// || | DOC: WHAT - Enforces W^X `#!` ban, monotonic `METADATA..REEL` spine, border/flow advisories & Rung-6 checks.    | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Shared by direct `tape` callers and `omni_tape` bridge with single-trace attribution parity.        | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Calls `audit_common_hygiene_scoped`, `scan_tape_source`, Rung-6 auditors & `push_trace`.            | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `audit_tape_inner` & `audit_tape_content_scoped` ([MIN/REQ]) ]------------------------------------- | || [B.1.1] VERIFY  ||
// || | - - [ Group B.1.1.a: Core `.tape` Verification Engine ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Shared internal `.tape` verifier parameterized by `trace_tag` so direct `tape` callers emit
 * `[TRACE] [tape]` while `omni_tape` delegation preserves exact `[TRACE] [omni-tape]` parity.
 *
 * # Arguments
 * - `path`: Display path associated with the `.tape` keyword ribbon file.
 * - `raw`: Raw file bytes inspected for W^X passivity, ASCII/LF hygiene, and 5-stage spine order.
 * - `rules`: Active Track 7 [`RuleSet`].
 * - `scope_mode`: Requested [`ScopeMode`] (`Auto`, `Whole`, or `Block`).
 * - `trace_tag`: Trace tag prefix (`"tape"` or `"omni-tape"`).
 * - `report`: Mutable [`CheckReport`] collecting coded diagnostics and single trace line.
 *
 * # Returns
 * `()` (all findings and telemetry are appended to `report`).
 *
 * # Panics & Invariants
 * Never panics on malformed UTF-8 or empty buffers; emits at most one trace per inspected file.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0201 | Tryte5 244/0xF4 Rollback]`: Missing or out-of-order `.tape` spine section.
 * - `[E-OMNI-0202 | Tryte5 244/0xF4 Rollback]`: Advisory when borders or flow ops are absent.
 * - `[E-OMNI-0203 | Tryte5 243/0xF3 Halt]`: Hard error when Line 1 starts with `#!` shebang.
 */                                                                                                                  // | || [B.1] DOC_AIN   ||
pub(crate) fn audit_tape_inner(                                                                                      // | || [B.1] FN_AIN    ||
    path: &Path, raw: &[u8], rules: &RuleSet, scope_mode: ScopeMode,                                                 // | || [B.1] AIN_A1    ||
    trace_tag: &str, report: &mut CheckReport,                                                                       // | || [B.1] AIN_A2    ||
) {                                                                                                                  // | || [B.1] AIN_SIG   ||
    report.items_checked += 1;                                                                                       // | || [B.1] AIN_CNT   ||
    if rules.forbid_shebang && raw.starts_with(b"#!") {                                                              // | || [B.1] AIN_SH0   ||
        report.push_coded_error(                                                                                     // | || [B.1] AIN_SH1   ||
            path, Some(1), DIAG_OMNI_TAPE_WX_OR_CLASS,                                                               // | || [B.1] AIN_SH2   ||
            "W^X violation: OmniCode .omni/.tape must not begin with '#!' shebang",                                  // | || [B.1] AIN_SH3   ||
        );                                                                                                           // | || [B.1] AIN_SH4   ||
    }                                                                                                                // | || [B.1] AIN_SHE   ||
    let preview = std::str::from_utf8(raw).unwrap_or("");                                                            // | || [B.1] AIN_PRV   ||
    let scope = detect_audit_scope(path, preview, scope_mode);                                                       // | || [B.1] AIN_SC0   ||
    let Some(text) = audit_common_hygiene_scoped(path, raw, true, rules, scope, report) else {                       // | || [B.1] AIN_HY0   ||
        return;                                                                                                      // | || [B.1] AIN_HY1   ||
    };                                                                                                               // | || [B.1] AIN_HYE   ||
    let scope = detect_audit_scope(path, &text, scope_mode);                                                         // | || [B.1] AIN_SC1   ||
    let scan = scan_tape_source(&text, &rules.tape_spine, &rules.flow_operators);                                    // | || [B.1] AIN_SCN   ||
    for (ln, kw) in &scan.out_of_order_spine {                                                                       // | || [B.1] AIN_OO0   ||
        report.push_coded_error(                                                                                     // | || [B.1] AIN_OO1   ||
            path, Some(*ln), DIAG_OMNI_TAPE_SPINE_ORDER,                                                             // | || [B.1] AIN_OO2   ||
            format!("Out-of-order .tape spine section '{kw}'"),                                                      // | || [B.1] AIN_OO3   ||
        );                                                                                                           // | || [B.1] AIN_OO4   ||
    }                                                                                                                // | || [B.1] AIN_OOE   ||
    for kw in &scan.missing_spine {                                                                                  // | || [B.1] AIN_MS0   ||
        let req = rules.tape_spine.iter().position(|s| s == kw)                                                      // | || [B.1] AIN_MR0   ||
            .is_none_or(|i| i >= 5 || scope.has_block(i + 1));                                                       // | || [B.1] AIN_MR1   ||
        if !req {                                                                                                    // | || [B.1] AIN_MR2   ||
            continue;                                                                                                // | || [B.1] AIN_MR3   ||
        }                                                                                                            // | || [B.1] AIN_MR4   ||
        report.push_coded_error(                                                                                     // | || [B.1] AIN_MS1   ||
            path, None, DIAG_OMNI_TAPE_SPINE_ORDER,                                                                  // | || [B.1] AIN_MS2   ||
            format!("Tape missing mandatory top-level '{kw}' envelope section"),                                     // | || [B.1] AIN_MS3   ||
        );                                                                                                           // | || [B.1] AIN_MS4   ||
    }                                                                                                                // | || [B.1] AIN_MSE   ||
    if scan.border_count == 0 {                                                                                      // | || [B.1] AIN_BR0   ||
        report.push_coded_warn(                                                                                      // | || [B.1] AIN_BR1   ||
            path, None, DIAG_OMNI_TAPE_CLAUSE_OR_LOWER,                                                              // | || [B.1] AIN_BR2   ||
            "OmniCode source contains no spatial border groups (`[ ]`, `{ }`, `< >`)",                               // | || [B.1] AIN_BR3   ||
        );                                                                                                           // | || [B.1] AIN_BR4   ||
    } else if !scan.has_flow_op {                                                                                    // | || [B.1] AIN_FL0   ||
        report.push_coded_warn(                                                                                      // | || [B.1] AIN_FL1   ||
            path, None, DIAG_OMNI_TAPE_CLAUSE_OR_LOWER,                                                              // | || [B.1] AIN_FL2   ||
            "OmniCode source contains no directional flow operators (`-->`, `:=`, `<=>`)",                           // | || [B.1] AIN_FL3   ||
        );                                                                                                           // | || [B.1] AIN_FL4   ||
    }                                                                                                                // | || [B.1] AIN_BRE   ||
    let kind = MetadataFileKind::OmniTape;                                                                           // | || [B.1] AIN_KND   ||
    if scope.has_block(1) { audit_metadata_scoped(path, &text, kind, rules, scope, report); }                        // | || [B.1] AIN_FW1   ||
    if scope.has_block(2) { audit_opening_scoped(path, &text, kind, rules, scope, report); }                         // | || [B.1] AIN_FW2   ||
    if scope.has_block(3) { audit_body_scoped(path, &text, kind, rules, scope, report); }                            // | || [B.1] AIN_FW3   ||
    if scope.has_block(4) { audit_audit_scoped(path, &text, kind, rules, scope, report); }                           // | || [B.1] AIN_FW4   ||
    if scope.has_block(5) { audit_closing_scoped(path, &text, kind, rules, scope, report); }                         // | || [B.1] AIN_FW5   ||
    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("tape");                                           // | || [B.1] AIN_EXT   ||
    report.push_trace(                                                                                               // | || [B.1] AIN_TR0   ||
        trace_tag, path,                                                                                             // | || [B.1] AIN_TR1   ||
        format!(                                                                                                     // | || [B.1] AIN_TR2   ||
            "{} lines; 5-Block, <={} cols, kind=.{ext}, borders={}",                                                 // | || [B.1] AIN_TR3   ||
            text.lines().count(), rules.max_line_cols, scan.border_count,                                            // | || [B.1] AIN_TR4   ||
        ),                                                                                                           // | || [B.1] AIN_TR5   ||
    );                                                                                                               // | || [B.1] AIN_TRE   ||
}                                                                                                                    // | || [B.1] FN_AINE   ||
/**
 * Audits native `.tape` keyword ribbon content using `rules` and explicit [`ScopeMode`].
 *
 * # Arguments
 * - `path`: Display path associated with the `.tape` file.
 * - `raw`: Raw file bytes to inspect.
 * - `rules`: Active Track 7 [`RuleSet`].
 * - `scope_mode`: Whole-file, block-unit, or auto scope resolution mode.
 * - `report`: Mutable [`CheckReport`] collecting coded diagnostics and `[TRACE] [tape]`.
 *
 * # Returns
 * `()` (mutates `report` in place).
 *
 * # Panics & Invariants
 * Delegates directly to `audit_tape_inner` with trace tag `"tape"`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0201]`: Missing or out-of-order `.tape` spine section.
 * - `[E-OMNI-0202]`: Border/flow advisory.
 * - `[E-OMNI-0203]`: W^X `#!` shebang error.
 */                                                                                                                  // | || [B.1] DOC_ACS   ||
pub fn audit_tape_content_scoped(                                                                                    // | || [B.1] FN_ACS    ||
    path: &Path, raw: &[u8], rules: &RuleSet, scope_mode: ScopeMode, report: &mut CheckReport,                       // | || [B.1] ACS_ARG   ||
) {                                                                                                                  // | || [B.1] ACS_SIG   ||
    audit_tape_inner(path, raw, rules, scope_mode, "tape", report);                                                  // | || [B.1] ACS_CALL  ||
}                                                                                                                    // | || [B.1] FN_ACSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Convenience `.tape` Audit Entrypoints | Z=0 WRAPPERS ]--------------------------------------+ || [B.2] WRAPPERS  ||
// || | DOC: WHAT - Exposes `audit_tape_content_with_rules` & `audit_tape_content` delegating to scoped verifier.       | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps CLI and unit-test call sites ergonomic without duplicating policy dispatch.                   | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Thin wrappers forwarding `ScopeMode::Auto` and `RuleSet::builtin_rev5()`.                           | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `audit_tape_content_with_rules` & `audit_tape_content` ([STD]) ]----------------------------------- | || [B.2.1] WRAP    ||
// || | - - [ Group B.2.1.a: RuleSet & Default Builtin Rev 5 Entrypoints ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Audits native `.tape` keyword ribbon content using `rules` under `ScopeMode::Auto`.
 *
 * # Arguments
 * - `path`: Display path associated with the `.tape` file.
 * - `raw`: Raw file bytes to inspect.
 * - `rules`: Active Track 7 [`RuleSet`].
 * - `report`: Mutable [`CheckReport`] collecting coded findings.
 *
 * # Returns
 * `()` (delegates directly to [`audit_tape_content_scoped`]).
 *
 * # Panics & Invariants
 * Never panics.
 *
 * # Diagnostic & DAR Codes
 * Inherits `DIAG_OMNI_TAPE_*` (`0201..0203`) and Rung-6 `DIAG_META..CLOS` tickets.
 */                                                                                                                  // | || [B.2] DOC_AWR   ||
pub fn audit_tape_content_with_rules(                                                                                // | || [B.2] FN_AWR    ||
    path: &Path, raw: &[u8], rules: &RuleSet, report: &mut CheckReport,                                              // | || [B.2] AWR_ARG   ||
) {                                                                                                                  // | || [B.2] AWR_SIG   ||
    audit_tape_content_scoped(path, raw, rules, ScopeMode::Auto, report);                                            // | || [B.2] AWR_CALL  ||
}                                                                                                                    // | || [B.2] FN_AWRE   ||
/**
 * Audits native `.tape` keyword ribbon content using compiled Rev-5 defaults.
 *
 * # Arguments
 * - `path`: Display path associated with the `.tape` file.
 * - `raw`: Raw file bytes to inspect.
 * - `report`: Mutable [`CheckReport`] collecting coded findings.
 *
 * # Returns
 * `()` (delegates to [`audit_tape_content_with_rules`] with `RuleSet::builtin_rev5()`).
 *
 * # Panics & Invariants
 * Never panics.
 *
 * # Diagnostic & DAR Codes
 * Inherits `DIAG_OMNI_TAPE_*` (`0201..0203`) and Rung-6 `DIAG_META..CLOS` tickets.
 */                                                                                                                  // | || [B.2] DOC_AC    ||
pub fn audit_tape_content(path: &Path, raw: &[u8], report: &mut CheckReport) {                                       // | || [B.2] FN_AC     ||
    let defaults = RuleSet::builtin_rev5();                                                                          // | || [B.2] AC_DEF    ||
    audit_tape_content_with_rules(path, raw, &defaults, report);                                                     // | || [B.2] AC_CALL   ||
}                                                                                                                    // | || [B.2] FN_ACE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Verifier Status Evaluator | Z=0 GATE ]----------------------------------------+ || [B.3] GATE      ||
// || | DOC: WHAT - Evaluates Rev 5 and readiness into `TapeLeafStatus` (`Proceed/Rollback/Halt`).                      | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 triad gate and 16B Proof Sheet synthesis on one pure `const fn`.                    | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Checks `TAPE_TYPES_SEALED == 1`, `TAPE_SCAN_SEALED == 1`, `rev == 5`, and `ready`.                  | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `eval_tape_verify_status` Pure Evaluator ([MIN/REQ]) ]--------------------------------------------- | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_tape_verify_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Evaluates [`TapeLeafStatus`] for `tape::verify` from ABI revision and readiness flag.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 * - `ready`: `true` when `tape_self_audit()` passed all positive and negative probes.
 *
 * # Returns
 * - [`TapeLeafStatus::Halt`] (`-2`) if lower seals drift or `rev != 5`.
 * - [`TapeLeafStatus::Rollback`] (`-1`) if `ready` is `false`.
 * - [`TapeLeafStatus::Proceed`] (`+1`) otherwise.
 *
 * # Panics & Invariants
 * Pure `const fn` with zero allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0204 | Tryte5 243/0xF3 Halt]`: Returned on ABI revision or lower-leaf drift.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_tape_verify_status(rev: u32, ready: bool) -> TapeLeafStatus {                                      // | || [B.3] FN_EV     ||
    if TAPE_TYPES_SEALED != 1 || TAPE_SCAN_SEALED != 1 || rev != TAPE_VERIFY_INTERFACE_REV {                         // | || [B.3] EV_C1     ||
        TapeLeafStatus::Halt                                                                                         // | || [B.3] EV_H      ||
    } else if !ready {                                                                                               // | || [B.3] EV_C2     ||
        TapeLeafStatus::Rollback                                                                                     // | || [B.3] EV_R      ||
    } else {                                                                                                         // | || [B.3] EV_C3     ||
        TapeLeafStatus::Proceed                                                                                    // ==| || [B.3] EV_P      ||
    }                                                                                                                // | || [B.3] EV_END    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - + || [B.4] CONTRACT  ||
// ||   : For Everyday Builders: Audits `.tape` ribbons for ordered 5-stage spines, safety, borders, and flow arrows.   : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Pairs `scan_tape_source` with coded `DIAG_OMNI_TAPE_*` & Rung-6 5-Block dispatch.: || [B.4] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Pure `rust_body.lib` Wing-7C leaf (`subsystems=3`, zero `#[test]`).     : || [B.4] ENGINE    ||
// ||   : @body_contract class=rust_body.lib | subsystems=3 | zero_deps=true | zero_unsafe=true | no_leak=true          : || [B.4] CONTR_1   ||
// ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=3 | groups=3                                : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | `tape::verify` QA       | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Calipers | [A.2] Self-Audit | [A.3] Triad | [A.4] Tests | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX (class=rust_audit.lib | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ATRIUM ]-------------------+ || [MIN/REQ] A.0   ||
// || | - [A.1] [VERIFY]   Calipers    : Compile-time pins for `types`/`scan` seals, Rev 5, `0x04` & 12B/16B POD ABI.   | || [A.0] STEP_1    ||
// || | - [A.2] [VALIDATE] Self-Audit  : `tape_self_audit` proving valid 5-stage ribbon & missing `REEL` rollback.      | || [A.0] STEP_2    ||
// || | - [A.3] [TRIAD]    Triad Gate  : `tape_verify_triad_gate` & O(1) `DAR_MAP` for `tape::verify`.                  | || [A.0] STEP_3    ||
// || | - [A.4] [UNIT]     Unit Suite  : Four-Section inline tests auditing live 5-block `templates/tape/` ribbon.      | || [A.0] STEP_4    ||
// || | - [A.5] [PROOF]    Proof Sheet : 1x executable `tape_verify_proof_sheet` synthesizing 16B Proof Sheet.          | || [A.0] STEP_5    ||
// || | - [A.6] [WHY]      Contract    : Tri-Audience WHY + `@audit_contract` sealing Block 4.                          | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 VERIFY ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks `TAPE_TYPES_SEALED`, `TAPE_SCAN_SEALED`, Rev 5, baton `0x04` & 1B/12B/16B POD sizes.          | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops compilation immediately if lower seals or POD ABI layout drift.                               | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Six zero-cost `const _: () = assert!(...)` assertions verified before runtime.                      | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Pins & C-ABI Layout Assertions ([MIN/REQ]) ]------------------------------------------------ | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Compile-Time `tape::verify` Calipers ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(TAPE_TYPES_SEALED == 1 && TAPE_SCAN_SEALED == 1);                                            // ==| || [A.1] LWR_PIN   ||
const _: () = assert!(TAPE_VERIFY_INTERFACE_REV == 5 && TAPE_VERIFY_BATON_BIT == 0x04);                            // ==| || [A.1] REV_PIN   ||
const _: () = assert!(!TAPE_VERIFY_MODULE_ID.is_empty());                                                          // ==| || [A.1] ID_PIN    ||
const _: () = assert!(core::mem::size_of::<TapeLeafStatus>() == 1);                                                // ==| || [A.1] ENM_PIN   ||
const _: () = assert!(core::mem::size_of::<TapeVerifyFlightCard>() == 12);                                         // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<TapeVerifyProofSheet>() == 16);                                         // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (In-Memory Verifier Self-Audit) | Z=0 VALIDATE ]---------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies `audit_tape_content` accepts valid 5-stage ribbons & rejects missing `REEL` cleanly.       | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Certifies native `.tape` policy verification stays sound before `omni_tape` or CLI invokes it.      | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive `tape_self_audit()` running in memory with zero filesystem writes.                  | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive `tape_self_audit` Probe ([MIN/REQ]) ]---------------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `tape_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Runs a non-destructive in-memory self-audit verifying `audit_tape_content` positive and
 * negative DAR paths.
 *
 * # Arguments
 * None (evaluates synthetic in-memory `.tape` buffers with zero disk I/O).
 *
 * # Returns
 * `Ok(())` when clean 5-stage `.tape` passes with zero issues and missing `REEL` trips rollback.
 *
 * # Errors
 * Returns a static `[E-OMNI-0204]` diagnostic string if any positive or negative probe fails.
 *
 * # Panics & Invariants
 * Pure in-memory audit; never panics or mutates disk.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0204 | Tryte5 243/0xF3 Halt]`: Returned if any self-audit probe fails.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn tape_self_audit() -> Result<(), &'static str> {                                                               // | || [A.2] FN_SA     ||
    let ok_src = concat!(                                                                                            // | || [A.2] SA_OK0    ||
        "# BLOCK 1:\nMETADATA [ Probe ] { [ X ] --> [ Y ] }\n",                                                      // | || [A.2] SA_OK1    ||
        "# BLOCK 2:\nHEAD [ H ] { [ A ] }\n",                                                                        // | || [A.2] SA_OK2    ||
        "# BLOCK 3:\nBODY [ B ] { [ C ] }\n",                                                                        // | || [A.2] SA_OK3    ||
        "# BLOCK 4:\nAUDIT [ A ] { [ D ] }\n",                                                                       // | || [A.2] SA_OK4    ||
        "# BLOCK 5:\nREEL [ R ] { [ E ] }\n",                                                                        // | || [A.2] SA_OK5    ||
    );                                                                                                               // | || [A.2] SA_OKS    ||
    let mut r_ok = CheckReport::default();                                                                           // | || [A.2] SA_R1     ||
    audit_tape_content(Path::new("probe.ok.tape"), ok_src.as_bytes(), &mut r_ok);                                    // | || [A.2] SA_C1     ||
    if r_ok.verdict() != T4Verdict::Proceed || !r_ok.issues.is_empty() || r_ok.traces.len() != 1 {                   // | || [A.2] SA_E10    ||
        return Err("[E-OMNI-0204] tape self-audit failed: valid .tape fixture rejected");                            // | || [A.2] SA_E11    ||
    }                                                                                                                // | || [A.2] SA_E1E    ||
    let missing_reel = concat!(                                                                                      // | || [A.2] SA_BD0    ||
        "# BLOCK 1:\nMETADATA [ P ] { [ X ] --> [ Y ] }\n",                                                          // | || [A.2] SA_BD1    ||
        "# BLOCK 2:\nHEAD [ H ] {}\n# BLOCK 3:\nBODY [ B ] {}\n",                                                    // | || [A.2] SA_BD2    ||
        "# BLOCK 4:\nAUDIT [ A ] {}\n# BLOCK 5:\n",                                                                  // | || [A.2] SA_BD3    ||
    );                                                                                                               // | || [A.2] SA_BDS    ||
    let mut r_bad = CheckReport::default();                                                                          // | || [A.2] SA_R2     ||
    audit_tape_content(Path::new("probe.bad.tape"), missing_reel.as_bytes(), &mut r_bad);                            // | || [A.2] SA_C2     ||
    if r_bad.verdict() != T4Verdict::Rollback {                                                                      // | || [A.2] SA_E20    ||
        return Err("[E-OMNI-0204] tape self-audit failed: missing REEL escaped");                                    // | || [A.2] SA_E21    ||
    }                                                                                                                // | || [A.2] SA_E2E    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate & Tryte5 DAR Ledger | Z=0 TRIAD ]----------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `tape_verify_triad_gate(rev)` and pins `DAR_MAP` for `tape::verify`.                           | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) on revision drift or self-audit fault before releasing `0x04`.                | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `tape_self_audit()` then `eval_tape_verify_status(rev, true)`.                                | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `tape_verify_triad_gate` & O(1) DAR Fault Map ([STD]) ]-------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `tape_verify_triad_gate` & O(1) `DAR_MAP` ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// || | DAR_MAP  : A.1=O.3_pins_12B@R20 | A.2=tape_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5              | || [A.3] DAR_MAP   ||
/**
 * Runs the Wing-7C `tape::verify` Signal Triad gate for revision `rev`.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 *
 * # Returns
 * [`TapeLeafStatus::Proceed`] when self-audit passes at Rev 5, else [`TapeLeafStatus::Halt`].
 *
 * # Panics & Invariants
 * Fails closed on any self-audit failure or revision mismatch; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0204 | Tryte5 243/0xF3 Halt]`: Returned whenever self-audit or revision fails.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn tape_verify_triad_gate(rev: u32) -> TapeLeafStatus {                                                          // | || [A.3] FN_TG     ||
    if tape_self_audit().is_err() { return TapeLeafStatus::Halt; }                                                   // | || [A.3] TG_SA     ||
    eval_tape_verify_status(rev, true)                                                                             // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [UNIT] Section 4 - Four-Section Inline Unit Tests | Z=0 UNIT_TESTS ]-----------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Verifies `tape_self_audit`, coded `0201`/`0203`, disk `templates/tape/` & `0x04` commit.            | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Wing-7C `tape::verify` audits the 5 live disk `.tape` templates with zero errors.          | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]` with zero test leakage outside Block 4.                      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section `tape::verify` Unit Suite ([STD]) ]--------------------------------------------------- | || [A.4.1] SUITE   ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Disk Templates / Emergence ] - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    /**
     * Section 1 (`Always Pass`) inline test verifying `tape_self_audit` and triad gate.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `tape_self_audit()` returns `Ok(())` and triad gate returns `Proceed`.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` on self-audit regression.
     *
     * # Diagnostic & DAR Codes
     * Confirms clean `+1:PROCEED` verifier baseline.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_tape_verify_sec1_always_pass_self_audit_and_triad() {                                                    // | || [A.4] T1_FN     ||
        assert!(tape_self_audit().is_ok());                                                                          // | || [A.4] T1_A1     ||
        assert_eq!(tape_verify_triad_gate(5), TapeLeafStatus::Proceed);                                              // | || [A.4] T1_A2     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test verifying coded `0201` spine & `0203` shebang errors.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when swapped spine emits `0201` and `#!` emits `0203`.
     *
     * # Panics & Invariants
     * Panics via `assert!` if coded diagnostics fail to fire.
     *
     * # Diagnostic & DAR Codes
     * Asserts `E-OMNI-0201` (`SPINE_ORDER`) and `E-OMNI-0203` (`WX_OR_CLASS`).
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_tape_verify_sec2_never_fail_swapped_spine_and_shebang() {                                                // | || [A.4] T2_FN     ||
        let swap = concat!(                                                                                          // | || [A.4] T2_S0     ||
            "# BLOCK 1:\nHEAD [ H ] { [ A ] --> [ B ] }\n",                                                          // | || [A.4] T2_S1     ||
            "# BLOCK 2:\nMETADATA [ M ] {}\n# BLOCK 3:\nBODY [ B ] {}\n",                                            // | || [A.4] T2_S2     ||
            "# BLOCK 4:\nAUDIT [ A ] {}\n# BLOCK 5:\nREEL [ R ] {}\n",                                               // | || [A.4] T2_S3     ||
        );                                                                                                           // | || [A.4] T2_SE     ||
        let mut r1 = CheckReport::default();                                                                         // | || [A.4] T2_R1     ||
        audit_tape_content(Path::new("swap.tape"), swap.as_bytes(), &mut r1);                                        // | || [A.4] T2_C1     ||
        assert!(r1.issues.iter().any(|i| i.diag_code == Some(DIAG_OMNI_TAPE_SPINE_ORDER)));                          // | || [A.4] T2_A1     ||
        let sh = concat!(                                                                                            // | || [A.4] T2_SH0    ||
            "#!/bin/sh\n# BLOCK 1:\nMETADATA [ M ] {}\n",                                                            // | || [A.4] T2_SH1    ||
            "# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",                                                      // | || [A.4] T2_SH2    ||
        );                                                                                                           // | || [A.4] T2_SH     ||
        let mut r2 = CheckReport::default();                                                                         // | || [A.4] T2_R2     ||
        audit_tape_content(Path::new("sh.tape"), sh.as_bytes(), &mut r2);                                            // | || [A.4] T2_C2     ||
        assert!(r2.issues.iter().any(|i| i.diag_code == Some(DIAG_OMNI_TAPE_WX_OR_CLASS)));                          // | || [A.4] T2_A2     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test assembling all 5 disk `templates/tape/` `.tape` blocks.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when the assembled 5-block `.tape` ribbon template passes with zero errors.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if any canonical `.tape` template block drifts.
     *
     * # Diagnostic & DAR Codes
     * Confirms `0` errors across all 5 `validator/templates/tape/` living schemas.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_tape_verify_sec3_invariants_disk_5block_templates_pass() {                                               // | || [A.4] T3_FN     ||
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../templates/tape");                                   // | || [A.4] T3_DIR    ||
        let names = [                                                                                                // | || [A.4] T3_N0     ||
            "metadata_block.tape", "opening_block.tape", "body_block.tape",                                          // | || [A.4] T3_N1     ||
            "audit_block.tape", "closing_block.tape",                                                                // | || [A.4] T3_N2     ||
        ];                                                                                                           // | || [A.4] T3_NE     ||
        let mut combined = String::new();                                                                            // | || [A.4] T3_BUF    ||
        for name in names {                                                                                          // | || [A.4] T3_LP     ||
            let part = std::fs::read_to_string(dir.join(name)).expect("read tape template");                         // | || [A.4] T3_RD     ||
            combined.push_str(&part);                                                                                // | || [A.4] T3_PS     ||
            combined.push('\n');                                                                                     // | || [A.4] T3_NL     ||
        }                                                                                                            // | || [A.4] T3_ELP    ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T3_RL     ||
        let mut rep = CheckReport::default();                                                                        // | || [A.4] T3_RP     ||
        audit_tape_content_scoped(                                                                                   // | || [A.4] T3_AU0    ||
            &dir.join("combined_template.tape"), combined.as_bytes(), &rules, ScopeMode::Block,                      // | || [A.4] T3_AU1    ||
            &mut rep,                                                                                                // | || [A.4] T3_AU2    ||
        );                                                                                                           // | || [A.4] T3_AUE    ||
        assert_eq!(rep.error_count(), 0, "tape templates errors: {:?}", rep.issues);                                 // | || [A.4] T3_AS     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying 16B Proof Sheet, Flight Card & `0x04` commit.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `tape_verify_proof_sheet` packs `0x04` and `commit_tape_verify_baton` succeeds.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on proof or commit law regression.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x04` release without `[E-OMNI-0204 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_tape_verify_sec4_emergence_proof_sheet_and_commit() {                                                    // | || [A.4] T4_FN     ||
        let ps = tape_verify_proof_sheet();                                                                          // | || [A.4] T4_PS     ||
        let card = tape_verify_flight_card();                                                                        // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_tape_verify_ready());                                                                             // | || [A.4] T4_RD     ||
        assert_eq!(commit_tape_verify_baton(&card), Ok(TAPE_VERIFY_BATON_BIT));                                      // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `TapeVerifyProofSheet` evaluating Sec 1..Sec 4 once (`1x`) & releasing `0x04`.      | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `tape/mod.rs` verify `tape::verify` in O(1) without cascading re-evaluations.                  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `tape_verify_flight_card` and `is_tape_verify_ready`.                        | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `tape_verify_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `tape::verify` criteria once (`1x`) and synthesizes a 16-byte [`TapeVerifyProofSheet`].
 *
 * # Arguments
 * None (evaluates compiled static pins and [`tape_self_audit`] in a single pass).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`TapeVerifyProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x04` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 204` (`[E-OMNI-0204 | Tryte5 243/0xF3 Halt]`) on failure.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn tape_verify_proof_sheet() -> TapeVerifyProofSheet {                                                           // | || [A.5] FN_PS     ||
    let s1: i8 = if TAPE_TYPES_SEALED == 1 && TAPE_SCAN_SEALED == 1                                                  // | || [A.5] PS_S1A    ||
        && TAPE_VERIFY_INTERFACE_REV == 5                                                                            // | || [A.5] PS_S1B    ||
    { 1 } else { -2 };                                                                                               // | || [A.5] PS_S1E    ||
    let s2: i8 = if tape_self_audit().is_ok() { 1 } else { -2 };                                                     // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 {                                                                                        // | || [A.5] PS_S3A    ||
        eval_tape_verify_status(TAPE_VERIFY_INTERFACE_REV, true) as i8                                               // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3E    ||
    let s4: i8 = if s1 == 1 && s2 == 1 && TAPE_VERIFY_SEALED == 1 { s3 } else { -2 };                                // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let validity: i8 = if s1 == 1 && s2 == 1 { 1 } else { -2 };                                                      // | || [A.5] PS_VAL    ||
    let soundness: i8 = if t4 >= 1 { 1 } else if t4 == 0 { 0 } else { -1 };                                          // | || [A.5] PS_SND    ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if s1 >= 0 { mask |= 0x0001; }                                                                                   // | || [A.5] PS_M1     ||
    if s2 >= 0 { mask |= 0x0002; }                                                                                   // | || [A.5] PS_M2     ||
    if s3 >= 0 { mask |= 0x0004; }                                                                                   // | || [A.5] PS_M3     ||
    if s4 >= 0 { mask |= 0x0008; }                                                                                   // | || [A.5] PS_M4     ||
    let esc: u16 = if t4 < 0 { 204 } else { 0 };                                                                     // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_E0     ||
        (TAPE_VERIFY_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                            // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    TapeVerifyProofSheet {                                                                                           // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RETE   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Proves the `.tape` auditor passes live 5-stage templates and catches broken order.     : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs in-memory self-audit, disk template check & 16B Proof Sheet synthesis.     : || [A.6] INTERMED  ||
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
// || | - [C.1] [PLAY]    : `TAPE_VERIFY_SEALED = 1` & 1x `is_tape_verify_ready()` readiness probe.                     | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] : Double-Rail CPI-SI projector (`project_tape_verify_rail`) & Tryte5 trunk mapper.            | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  : 1x `tape_verify_flight_card()` packing Block 4 A.5 Proof Sheet into 12B stack POD.          | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  : Pure `const fn` `can_commit_tape_verify` & `commit_tape_verify_baton` (`0x04`).             | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] : Tri-Audience WHY, 4 witness states, `@closing_contract` & `@scripture_third_key`.           | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] Leaf Readiness Seal & Health Handshake | Z=0 PLAY ]---------------------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Publishes `TAPE_VERIFY_SEALED = 1` and 1x Proof-bound `is_tape_verify_ready()`.                     | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Lets `tape/mod.rs` and `omni_tape::verify` confirm leaf `0x04` readiness in O(1).                   | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `tape_verify_proof_sheet().earned_baton != 0`.                                            | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `TAPE_VERIFY_SEALED` & `is_tape_verify_ready` ([MIN/REQ]) ]---------------------------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: Leaf `0x04` Seal & Readiness Probe ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Compile-time seal pin attesting Wing-7C `tape::verify` Option A `5/5 +1:STANDARD` alignment.
 *
 * # Value & Invariants
 * Fixed to `1u8`; checked statically by `tape/mod.rs` and `omni_tape::verify`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0204 | Tryte5 243/0xF3 Halt]`: Unset seal halts downstream compilation.
 */                                                                                                                  // | || [C.1] DOC_SL    ||
pub const TAPE_VERIFY_SEALED: u8 = 1;                                                                              // ==| || [SEAL] VERIFY=1 ||
/**
 * Returns `true` when `tape::verify` synthesizes a non-zero earned baton in its 16B Proof Sheet.
 *
 * # Arguments
 * None (evaluates [`tape_verify_proof_sheet`] once).
 *
 * # Returns
 * `true` on clean `+1:PROCEED` baton release, else `false`.
 *
 * # Panics & Invariants
 * Pure read-only readiness probe; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0204 | Tryte5 243/0xF3 Halt]`: Returns `false` if any self-audit check fails.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_tape_verify_ready() -> bool {                                                                              // | || [C.1] FN_RDY    ||
    tape_verify_proof_sheet().earned_baton != 0                                                                    // ==| || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail CPI-SI & Tryte5 Trunk Projectors | Z=0 PROJECT ]---------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `TapeVerifyFlightCard` into Double-Rail CPI-SI string & `Tryte5Trunk` sentinel.            | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps safe-stop quad-state diagnostics uniform across Wing-7C leaves.                               | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` match over `(macro_cpi, micro_si)`.                                                 | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: `project_tape_verify_rail` & `project_tape_verify_trunk` ([STD]) ]--------------------------------- | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: Double-Rail String & Tryte5 Trunk Mapping ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects a [`TapeVerifyFlightCard`] onto its Double-Rail CPI-SI status string.
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`TapeVerifyFlightCard`] to project.
 *
 * # Returns
 * Static posture string (`"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"CLEAR:ROLLBACK"`, or `"HALT:HALT"`).
 *
 * # Panics & Invariants
 * Pure `const fn` with zero allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps `[E-OMNI-0204]` halts strictly onto `"HALT:HALT"`.
 */                                                                                                                  // | || [C.2] DOC_PR    ||
#[must_use]                                                                                                          // | || [C.2] MU_PR     ||
pub const fn project_tape_verify_rail(card: &TapeVerifyFlightCard) -> &'static str {                                 // | || [C.2] FN_PR     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] PR_M0     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] PR_P1     ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] PR_0      ||
        (1, -1) => "CLEAR:ROLLBACK",                                                                                 // | || [C.2] PR_N1     ||
        _ => "HALT:HALT",                                                                                            // | || [C.2] PR_HL     ||
    }                                                                                                              // ==| || [C.2] PR_END    ||
}                                                                                                                    // | || [C.2] FN_PRE    ||
/**
 * Maps a [`TapeVerifyFlightCard`] onto its Tryte5 sentinel trunk (`Proceed/Await/Rollback/Halt`).
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`TapeVerifyFlightCard`] to classify.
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
pub const fn project_tape_verify_trunk(card: &TapeVerifyFlightCard) -> crate::error::Tryte5Trunk {                   // | || [C.2] FN_PT     ||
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
// || | DOC: WHAT - Synthesizes 12B `TapeVerifyFlightCard` consuming Block 4 A.5 `tape_verify_proof_sheet` once (`1x`). | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Prevents redundant self-audit cascades by binding Block 5 directly to A.5 Proof Sheet truth.        | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reads `ps.validity` and `ps.t4_verdict` into stack-only C-ABI fields.                               | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: `tape_verify_flight_card` Proof-Bound Constructor ([MIN/REQ]) ]------------------------------------ | || [C.3.1] CARD    ||
// || | - - [ Group C.3.1.a: `tape_verify_flight_card` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/**
 * Synthesizes a 12-byte [`TapeVerifyFlightCard`] bound directly to Block 4 A.5 Proof Sheet truth.
 *
 * # Arguments
 * None (consumes [`tape_verify_proof_sheet`] in a single pass).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`TapeVerifyFlightCard`] reflecting live leaf readiness.
 *
 * # Panics & Invariants
 * Stack-only zero-heap constructor; never panics.
 *
 * # Diagnostic & DAR Codes
 * Sets `macro_cpi = -2` whenever Proof Sheet validity fails (`E-OMNI-0204`).
 */                                                                                                                  // | || [C.3] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.3] MU_FC     ||
pub fn tape_verify_flight_card() -> TapeVerifyFlightCard {                                                           // | || [C.3] FN_FC     ||
    let ps = tape_verify_proof_sheet();                                                                              // | || [C.3] FC_PS     ||
    let macro_cpi: i8 = if ps.validity > 0 { 1 } else { -2 };                                                        // | || [C.3] FC_MC     ||
    let lower: u8 = (TAPE_TYPES_SEALED & 1) | ((TAPE_SCAN_SEALED & 1) << 1);                                         // | || [C.3] FC_LW     ||
    TapeVerifyFlightCard {                                                                                           // | || [C.3] FC_R0     ||
        baton_bit: TAPE_VERIFY_BATON_BIT, interface_rev: TAPE_VERIFY_INTERFACE_REV,                                  // | || [C.3] FC_R1     ||
        macro_cpi, micro_si: ps.t4_verdict, lower_mask: lower, reserved: 0,                                          // | || [C.3] FC_R2     ||
    }                                                                                                              // ==| || [C.3] FC_RE     ||
}                                                                                                                    // | || [C.3] FN_FCE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate (`0x04`) | Z=0 COMMIT ]------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Verifies Commit Law via `can_commit_tape_verify` & releases baton `0x04` cleanly.                   | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses forged or degraded Flight Cards fail-closed before `tape/mod.rs` accepts `0x04`.            | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` guard checking `baton_bit`, `interface_rev`, `lower_mask == 0x03` & rails.          | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: `can_commit_tape_verify` & `commit_tape_verify_baton` ([MIN/REQ]) ]-------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: Atomic `0x04` Leaf Commit Gate ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
/**
 * Returns `true` iff `card` satisfies Commit Law for Wing-7C `tape::verify` (`0x04`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`TapeVerifyFlightCard`].
 *
 * # Returns
 * `true` when `baton_bit == 0x04`, `interface_rev == 5`, `lower_mask == 0x03`, `macro_cpi == 1`,
 * and `micro_si >= 0`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Prevents `[E-OMNI-0204]` degraded cards from committing `0x04`.
 */                                                                                                                  // | || [C.4] DOC_CC    ||
#[must_use]                                                                                                          // | || [C.4] MU_CC     ||
pub const fn can_commit_tape_verify(card: &TapeVerifyFlightCard) -> bool {                                           // | || [C.4] FN_CC     ||
    card.baton_bit == TAPE_VERIFY_BATON_BIT                                                                          // | || [C.4] CC_1      ||
        && card.interface_rev == TAPE_VERIFY_INTERFACE_REV                                                           // | || [C.4] CC_2      ||
        && card.lower_mask == 0x03                                                                                   // | || [C.4] CC_3      ||
        && card.macro_cpi == 1                                                                                       // | || [C.4] CC_4      ||
        && card.micro_si >= 0                                                                                      // ==| || [C.4] CC_5      ||
}                                                                                                                    // | || [C.4] FN_CCE    ||
/**
 * Atomically verifies [`can_commit_tape_verify`] before releasing leaf baton `0x04`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`TapeVerifyFlightCard`] seeking baton commit.
 *
 * # Returns
 * `Ok(TAPE_VERIFY_BATON_BIT)` (`0x04`) on clean Commit Law pass.
 *
 * # Errors
 * Returns `Err("E-OMNI-0204")` whenever Commit Law refuses release.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0204 | Tryte5 243/0xF3 Halt]`: Returned on Commit Law refusal.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_tape_verify_baton(card: &TapeVerifyFlightCard) -> Result<u32, &'static str> {                    // | || [C.4] FN_CMT    ||
    if can_commit_tape_verify(card) { Ok(TAPE_VERIFY_BATON_BIT) } else { Err("E-OMNI-0204") }                      // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes the `.tape` verifier cleanly so every 5-stage ribbon is checked reliably.       : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `TAPE_VERIFY_SEALED`, 12B Flight Card & atomic `0x04` commit gate.     : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Wing-7C leaf port sealing `tape::verify` with V2 3rd witness. : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=rust_closing_port | t4_state=+1:PROCEED                  : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4 | double_rail=true | proof_bound=true | commit_mode=pass_on | no_leak=true  : || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ witness_states=4 | audience=tri | schema_tier=standard | third_key=true                    : || [C.5] CONTR_3   ||
// ||   : @closing_contract+ subsections=4 | groups=4                                                                   : || [C.5] CONTR_4   ||
// ||   : - witness_proceed  (+1:PROCEED)  : `tape::verify` verified Sound; committing baton `0x04` cleanly.            : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Verifier rests calmly at equilibrium awaiting next grammar wave.           : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk `Closing <-- Audit` localizes verifier drift via DAR.         : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : ABI drift or `[E-OMNI-0204]` fault locks `0x04` promotion closed.          : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Numbers 26:64 (open:WEB) [C18.179[+-0++]]                                                : || [C.5] 3RD_KEY   ||
// ||   :   "But among these there was not a man of them who were numbered by Moses and Aaron the priest, who numbered  : || [C.5] 3RD_TXT   ||
// ||   :    the children of Israel in the wilderness of Sinai."                                                        : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
