// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7C .tape Auditor Scan Leaf         | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/languages/omnicode/tape/scan.rs                                 | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.languages.omnicode.tape.scan                        | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.omnicode.tape                                      | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7C (`0x0002`) - Native `.tape` 5-Section Spine, Six-Clause & W^X Scanner (`0x02`)   | || [M.2] LAYER     ||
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
// || | @role          Scan `.tape` Active Non-Comment Lines for 5-Section Spine, Six Clauses, Lowering & W^X Safety    | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7C `.tape` Scan Leaf)                        | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) comment-safe line scanner over `.tape` prose ribbons preserving Tier-1 grammar freedom      | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x02 (scan) | IDEAL=O(N) Comment-Safe Spine | MAX=Rung-2 .tape Ribbons      | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: tape/mod.rs | below: tape/types.rs + Rungs 1..6 (`0x007F`) | out: tape/verify.rs         | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Locates `METADATA..HEAD..BODY..AUDIT..REEL` strictly on active lines outside comment banners. | || [M.6] INVAR 2   ||
// || |                3. Detects Six-Clause cues (`HOLD`, `SEAL`, `CATCH`, `THROW`, `END`, `FLOW`) & W^X `#!` breaches.| || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 2 Samuel 1:18                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "(Also he bade them teach the children of Judah the use of the bow: behold, it is written in the book of    : || [Z:-1] KJV_TXT  ||
// ||   :    Jasher.)"                                                                                                  : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web 1 Kings 14:29                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "Now the rest of the acts of Rehoboam, and all that he did, aren't they written in the book of the          : || [Z:-1] WEB_TXT  ||
// ||   :    chronicles of the kings of Judah?"                                                                         : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C33.21[--+0-]] (2 Samuel 1:18) | [C38.13[--000]] (1 Kings 14:29) dual-witness coordinates     : || [Z:-1] ANCHOR   ||
// ||   : @principle     Comment-safe `.tape` scanning traces the active 5-Block ribbon spine without prose confusion   : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:97de1f6711592682ef999547:449dfd10ba44878ebab147899565e2844ceca0e8fb41d8bb      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Scans `.tape` prose ribbons line by line, ignoring comments so documentation lists   : || [M.8] HUMAN     ||
// ||   :     never confuse the 5-section order (`METADATA -> HEAD -> BODY -> AUDIT -> REEL`).                          : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `scan_tape_content()` populating `TapeScanOutcome` with section     : || [M.8] INTERMED  ||
// ||   :     line indices, Six-Clause counts, lowering anchors, Option A framing flags, and W^X shebang diagnostics.   : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Wing-7C `.tape` scan leaf (`0x02`) strictly downward over             : || [M.8] ENGINE    ||
// ||   :     `tape::types` (`0x01`) and Rungs `1..6` (`0x007F`), feeding pure observations into `tape::verify`.        : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, native `.tape` scanner contract, and ALGO-02 V2 witness locked; yielding Static Hemisphere X.       : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Native `.tape` Ribbon Scanner      | [Z:+1] OPEN   || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Module Doc | [O.2] Imports | [O.3] Pins | [O.4] Proof PODs | [O.5..6] Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index (class=rust_opening.lib | O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------------+ || [MIN/REQ] O.0   ||
// || | - [O.1] Module Doc  : Inner `/*! ... */` documentation for Wing-7C `omnicode::tape::scan`.                      | || [O.0] ITEM_1    ||
// || | - [O.2] Imports     : Downward `tape::types` & `omni::{types,scan}` comment/border helpers (`zero_deps`).       | || [O.0] ITEM_2    ||
// || | - [O.3] Pins        : Rev 5, leaf baton `0x02`, and `TAPE_SCAN_MODULE_ID`.                                      | || [O.0] ITEM_3    ||
// || | - [O.4] Proof PODs  : Fixed 12-byte `TapeScanFlightCard` and 16-byte `TapeScanProofSheet` C-ABI PODs.           | || [O.0] ITEM_4    ||
// || | - [O.5..6] Posture  : Tri-Audience mental model and `@intake_posture` gate into Block 3.                        | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module-Level Rustdoc Header | Z=0 DOCS ]---------------------------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Documents Wing-7C `omnicode::tape::scan` pure single-pass 5-stage ribbon scanner.                   | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps monotonic spine order, Six-Clause bitmask & lowering detection pure and read-only.            | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Inner `/*! ... */` module rustdoc verified cleanly under `cargo doc -D warnings`.                   | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Inner Module Documentation ([MIN/REQ]) ]----------------------------------------------------------- | || [O.1.1] DOC     ||
// || | - - [ Group O.1.1.a: `omnicode::tape::scan` Module Rustdoc ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Pure single-pass 5-stage spine and Six-Clause scanner for native `.tape` keyword ribbons inside
 * Wing 7C (`auditors::languages::omnicode::tape::scan`).
 *
 * # Purpose
 * Strips `#` comments safely using `omni::scan::strip_hash_comment`, tracks monotonic
 * `METADATA -> HEAD -> BODY -> AUDIT -> REEL` spine order across active code lines, counts spatial
 * borders and flow operators, records Six-Clause (`WHO..HOW`) bitmask coverage, and flags `#!`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0201 | Tryte5 244/0xF4 Rollback]`: Feeds missing and out-of-order spine coordinates.
 * - `[E-OMNI-0202 | Tryte5 244/0xF4 Rollback]`: Feeds border, flow, clause, and lowering metrics.
 * - `[E-OMNI-0203 | Tryte5 243/0xF3 Halt]`: Flags `has_shebang` for W^X passivity rejection.
 * - `[E-OMNI-0204 | Tryte5 243/0xF3 Halt]`: Scanner self-audit or Proof Sheet tripwire.
 */                                                                                                                  // | || [O.1] MOD_DOCE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Approved Downward Crate Imports | Z=0 IMPORTS ]--------------------------------------------------------+ || [O.2] IMPORTS   ||
// || | DOC: WHAT - Imports `tape::types` and downward `omni` comment/border helpers (`OMNI_SCAN_SEALED`).              | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Reuses one verified `#` comment stripper across `.omni` and `.tape` without duplication.            | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports strictly downward (`omni` `0x0001` -> `tape` `0x0002`).                      | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Downward `tape::types` & `omni` Imports ([MIN/REQ]) ]---------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Intra-Capsule & Downward `.omni` Dependencies ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use super::types::{                                                                                                  // | || [O.2] USE_TY0   ||
    TAPE_SIX_CLAUSES, TAPE_TYPES_SEALED, TapeLeafStatus, TapeScanOutcome, opens_spine_keyword,                       // | || [O.2] USE_TY1   ||
};                                                                                                                   // | || [O.2] USE_TYE   ||
use crate::auditors::languages::omnicode::omni::scan::{OMNI_SCAN_SEALED, strip_hash_comment};                        // | || [O.2] USE_OSC   ||
use crate::auditors::languages::omnicode::omni::types::{OMNI_FLOW_OPERATORS, count_spatial_borders};                 // | || [O.2] USE_OTY   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Leaf Baton & Module Identity Pins | Z=0 CONSTANTS ]--------------------------------+ || [O.3] PINS      ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x02`, and `TAPE_SCAN_MODULE_ID`.                                          | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors downward seals (`TAPE_TYPES_SEALED`, `OMNI_SCAN_SEALED`) in Block 4 `A.1`.                  | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Static `pub const` pins checked at compile time prior to runtime scanning.                          | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Baton & Module Identity Pins ([MIN/REQ]) ]----------------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Immutable `tape::scan` Constants ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/**
 * Interface revision pin locked by Wing-7C `tape::scan` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed to `5u32`; verified at compile time in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0204 | Tryte5 243/0xF3 Halt]`: Revision drift halts scan commit.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const TAPE_SCAN_INTERFACE_REV: u32 = 5;                                                                        // ==| || [PIN] REV=5     ||
/**
 * Intra-capsule leaf baton bit owned by `tape::scan` (`0x02`).
 *
 * # Value & Invariants
 * Disjoint bit `0x02` OR-ed with `types` (`0x01`) and `verify` (`0x04`) into `0x07`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0204 | Tryte5 243/0xF3 Halt]`: Missing bit blocks `tape/mod.rs` rollup.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const TAPE_SCAN_BATON_BIT: u32 = 0x02;                                                                         // ==| || [PIN] BIT=0x02  ||
/**
 * Canonical dot-separated module identifier for `tape::scan` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Fixed string `"omnicode.track7.validator.omnicheck.auditors.languages.omnicode.tape.scan"`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0204 | Tryte5 243/0xF3 Halt]`: Verified unique by `tape/mod.rs`.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const TAPE_SCAN_MODULE_ID: &str =                                                                                // | || [O.3] MID_0     ||
    "omnicode.track7.validator.omnicheck.auditors.languages.omnicode.tape.scan";                                   // ==| || [PIN] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: C-ABI Flight Card & Proof Sheet PODs | Z=0 ONTOLOGY ]--------------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Declares exact 12-byte `TapeScanFlightCard` and 16-byte `TapeScanProofSheet` PODs.                  | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Carries zero-heap O(1) scan readiness and criteria proofs upward to `verify` and `tape/mod.rs`.     | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` zero-padding layouts locked statically in Block 4 `A.1`.                               | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: `TapeScanFlightCard` & `TapeScanProofSheet` ([STD]) ]---------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: 12B Flight Card & 16B Proof Sheet PODs ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `tape::scan`.
 *
 * # Fields
 * - `baton_bit`: Disjoint leaf baton (`TAPE_SCAN_BATON_BIT == 0x02`).
 * - `interface_rev`: Locked Rev-5 ABI pin (`5`).
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `lower_mask` / `reserved`: Lower seal witness (`0x03` = tape::types | omni::scan) & tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0204 | Tryte5 243/0xF3 Halt]`: Returned when Commit Law refuses release.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct TapeScanFlightCard {                                                                                      // | || [O.4] FC_DEF    ||
    /**
     * Disjoint leaf baton (`0x02`).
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
     * Lower seal witness mask (`0x03` = `tape::types` | `omni::scan`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub lower_mask: u8,                                                                                              // | || [POD] LOWER     ||
    /**
     * Zero alignment tail (`0`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD for `tape::scan`.
 *
 * # Fields
 * - `earned_baton`: Packed baton word (`0x02` in high 16 bits when valid and sound, else `0`).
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
pub struct TapeScanProofSheet {                                                                                      // | || [O.4] PS_DEF    ||
    /**
     * Packed baton word (`0x02` in high 16 bits when valid and sound, else `0`).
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
// ||   : For Everyday Builders: Walks `.tape` ribbon lines to verify all 5 stages stay in exact order cleanly.         : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Reuses `omni::scan::strip_hash_comment` & computes Six-Clause coverage masks.    : || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Wing-7C leaf (`0x02`) feeding `tape::verify` (`0x04`).        : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Pure `.tape` 5-Stage Ribbon Scanner       | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] Spine & Clause Scanner | [B.2] Status Gate | [B.3] Tri-Aud WHY & Contract       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Scanner Map (class=rust_body.lib | B.1..B.2 -> B.3 | BODY --> AUDIT) | Z=0 MAP ]------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Ribbon Scanner  : `scan_tape_source` tracking 5-stage spine, Six Clauses, borders & flow.    | || [B.0] ITEM_1    ||
// || | - [B.2] {Circle}   Status Gate     : `eval_tape_scan_status` pure `const fn` quad-state evaluator.              | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Tri-Aud WHY     : Zero-`#[test]` Body boundary + `@body_contract` handoff to Block 4.        | || [B.0] ITEM_3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Pure Single-Pass `.tape` 5-Stage Spine Scanner | Z=0 SCANNER ]--------------------------------+ || [B.1] SCANNER   ||
// || | DOC: WHAT - Scans `.tape` ribbon text into `TapeScanOutcome` checking spine monotonicity & Six-Clause coverage. | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `#` comments immune from spoofing spine headers while preserving exact 1-based fault lines.   | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Reuses `omni::scan::strip_hash_comment` and `tape::types::{opens_spine_keyword,clause_bit_for_line}`| || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `scan_tape_source` Pure Scanner ([MIN/REQ]) ]------------------------------------------------------ | || [B.1.1] SCAN    ||
// || | - - [ Group B.1.1.a: `scan_tape_source` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Scans native `.tape` keyword ribbon source text into a read-only [`TapeScanOutcome`].
 *
 * # Arguments
 * - `text`: Full UTF-8 `.tape` source text.
 * - `spine`: Ordered mandatory spine keywords (normally `rules.tape_spine`).
 * - `flow_ops`: Configured directional/flow operator strings from `RuleSet::flow_operators`.
 *
 * # Returns
 * Owned [`TapeScanOutcome`] capturing W^X shebang flag, spine line coordinates, missing and
 * out-of-order spine sections, border count, flow presence, Six-Clause mask, and `.omni` lowering.
 *
 * # Panics & Invariants
 * Pure read-only scanner ignoring `#` comment text; never mutates disk or panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0201]`: Populates `missing_spine` and `out_of_order_spine`.
 * - `[E-OMNI-0202]`: Populates `border_count`, `has_flow_op`, `clause_mask`, `has_omni_lowering`.
 * - `[E-OMNI-0203]`: Sets `has_shebang` when Line 1 starts with `#!`.
 */                                                                                                                  // | || [B.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [B.1] MU_STS    ||
pub fn scan_tape_source(text: &str, spine: &[String], flow_ops: &[String]) -> TapeScanOutcome {                      // | || [B.1] FN_STS    ||
    let mut out = TapeScanOutcome {                                                                                  // | || [B.1] STS_O0    ||
        has_shebang: text.starts_with("#!"),                                                                         // | || [B.1] STS_SHB   ||
        spine_lines: vec![None; spine.len()],                                                                        // | || [B.1] STS_SL    ||
        ..Default::default()                                                                                         // | || [B.1] STS_DEF   ||
    };                                                                                                               // | || [B.1] STS_OE    ||
    for (idx, line) in text.lines().enumerate() {                                                                    // | || [B.1] STS_LP    ||
        let line_no = idx + 1;                                                                                       // | || [B.1] STS_LN    ||
        let code = strip_hash_comment(line).trim();                                                                  // | || [B.1] STS_CD    ||
        if code.is_empty() { continue; }                                                                             // | || [B.1] STS_EMP   ||
        out.active_lines += 1;                                                                                       // | || [B.1] STS_ACT   ||
        out.border_count += count_spatial_borders(code);                                                             // | || [B.1] STS_BRD   ||
        if !out.has_flow_op                                                                                          // | || [B.1] STS_FL0   ||
            && (flow_ops.iter().any(|op| code.contains(op.as_str()))                                                 // | || [B.1] STS_FL1   ||
                || OMNI_FLOW_OPERATORS.iter().any(|op| code.contains(op)))                                           // | || [B.1] STS_FL2   ||
        {                                                                                                            // | || [B.1] STS_FL3   ||
            out.has_flow_op = true;                                                                                  // | || [B.1] STS_FL4   ||
        }                                                                                                            // | || [B.1] STS_FLE   ||
        for (c_idx, kw) in TAPE_SIX_CLAUSES.iter().enumerate() {                                                     // | || [B.1] STS_CL0   ||
            if let Some(rest) = code.strip_prefix(kw)                                                                // | || [B.1] STS_CL1   ||
                && (rest.is_empty()                                                                                  // | || [B.1] STS_CL2   ||
                    || rest.starts_with(char::is_whitespace)                                                         // | || [B.1] STS_CL3   ||
                    || rest.starts_with(':'))                                                                        // | || [B.1] STS_CL4   ||
            {                                                                                                        // | || [B.1] STS_CL5   ||
                out.clause_mask |= 1u8 << c_idx;                                                                     // | || [B.1] STS_CL6   ||
            }                                                                                                        // | || [B.1] STS_CL7   ||
        }                                                                                                            // | || [B.1] STS_CLE   ||
        if code.contains(".omni") { out.has_omni_lowering = true; }                                                  // | || [B.1] STS_LOW   ||
        for (k_idx, kw) in spine.iter().enumerate() {                                                                // | || [B.1] STS_SP0   ||
            if opens_spine_keyword(code, kw) && out.spine_lines[k_idx].is_none() {                                   // | || [B.1] STS_SP1   ||
                out.spine_lines[k_idx] = Some(line_no);                                                              // | || [B.1] STS_SP2   ||
            }                                                                                                        // | || [B.1] STS_SP3   ||
        }                                                                                                            // | || [B.1] STS_SPE   ||
    }                                                                                                                // | || [B.1] STS_ELP   ||
    let mut prev_line = 0usize;                                                                                      // | || [B.1] STS_PRV   ||
    for (k_idx, kw) in spine.iter().enumerate() {                                                                    // | || [B.1] STS_OR0   ||
        match out.spine_lines[k_idx] {                                                                               // | || [B.1] STS_OR1   ||
            Some(ln) => {                                                                                            // | || [B.1] STS_OR2   ||
                if ln < prev_line { out.out_of_order_spine.push((ln, kw.clone())); }                                 // | || [B.1] STS_OR3   ||
                prev_line = ln;                                                                                      // | || [B.1] STS_OR4   ||
            }                                                                                                        // | || [B.1] STS_OR5   ||
            None => out.missing_spine.push(kw.clone()),                                                              // | || [B.1] STS_OR6   ||
        }                                                                                                            // | || [B.1] STS_ORE   ||
    }                                                                                                                // | || [B.1] STS_OR9   ||
    out                                                                                                            // ==| || [B.1] STS_RET   ||
}                                                                                                                    // | || [B.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: {Circle} Pure Quad-State Leaf Status Evaluator | Z=0 GATE ]--------------------------------------------+ || [B.2] GATE      ||
// || | DOC: WHAT - Evaluates Rev 5 and readiness into `TapeLeafStatus` (`Proceed/Rollback/Halt`).                      | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 triad gate and 16B Proof Sheet synthesis on one pure `const fn`.                    | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Checks `TAPE_TYPES_SEALED == 1`, `OMNI_SCAN_SEALED == 1`, `rev == 5`, and `ready`.                  | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `eval_tape_scan_status` Pure Evaluator ([MIN/REQ]) ]----------------------------------------------- | || [B.2.1] EVAL    ||
// || | - - [ Group B.2.1.a: `eval_tape_scan_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Evaluates [`TapeLeafStatus`] for `tape::scan` from ABI revision and readiness flag.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 * - `ready`: `true` when 5-stage spine scanner passed self-check.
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
 */                                                                                                                  // | || [B.2] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.2] MU_EV     ||
pub const fn eval_tape_scan_status(rev: u32, ready: bool) -> TapeLeafStatus {                                        // | || [B.2] FN_EV     ||
    if TAPE_TYPES_SEALED != 1 || OMNI_SCAN_SEALED != 1 || rev != TAPE_SCAN_INTERFACE_REV {                           // | || [B.2] EV_C1     ||
        TapeLeafStatus::Halt                                                                                         // | || [B.2] EV_H      ||
    } else if !ready {                                                                                               // | || [B.2] EV_C2     ||
        TapeLeafStatus::Rollback                                                                                     // | || [B.2] EV_R      ||
    } else {                                                                                                         // | || [B.2] EV_C3     ||
        TapeLeafStatus::Proceed                                                                                    // ==| || [B.2] EV_P      ||
    }                                                                                                                // | || [B.2] EV_END    ||
}                                                                                                                    // | || [B.2] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||   + - [ B.3: Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - + || [B.3] CONTRACT  ||
// ||   : For Everyday Builders: Confirms every `.tape` ribbon stays in exact `METADATA..REEL` order ignoring comments. : || [B.3] HUMAN     ||
// ||   : For Intermediate Developers: Reuses `omni::scan::strip_hash_comment` & computes Six-Clause bitmask coverage.  : || [B.3] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Pure `rust_body.lib` Wing-7C leaf (`subsystems=2`, zero `#[test]`).     : || [B.3] ENGINE    ||
// ||   : @body_contract class=rust_body.lib | subsystems=2 | zero_deps=true | zero_unsafe=true | no_leak=true          : || [B.3] CONTR_1   ||
// ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=2                                : || [B.3] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.3] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | `tape::scan` QA         | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Calipers | [A.2] Self-Audit | [A.3] Triad | [A.4] Tests | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX (class=rust_audit.lib | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ATRIUM ]-------------------+ || [MIN/REQ] A.0   ||
// || | - [A.1] [VERIFY]   Calipers    : Compile-time pins for `TAPE_TYPES_SEALED`, `OMNI_SCAN_SEALED` & POD ABI.       | || [A.0] STEP_1    ||
// || | - [A.2] [VALIDATE] Self-Audit  : `tape_scan_self_audit` proving 5-stage monotonicity & comment immunity.        | || [A.0] STEP_2    ||
// || | - [A.3] [TRIAD]    Triad Gate  : `tape_scan_triad_gate` & O(1) `DAR_MAP` for `tape::scan`.                      | || [A.0] STEP_3    ||
// || | - [A.4] [UNIT]     Unit Suite  : Four-Section inline `#[cfg(test)]` tests for `tape::scan`.                     | || [A.0] STEP_4    ||
// || | - [A.5] [PROOF]    Proof Sheet : 1x executable `tape_scan_proof_sheet` synthesizing 16B Proof Sheet.            | || [A.0] STEP_5    ||
// || | - [A.6] [WHY]      Contract    : Tri-Audience WHY + `@audit_contract` sealing Block 4.                          | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 VERIFY ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks `TAPE_TYPES_SEALED`, `OMNI_SCAN_SEALED`, Rev 5, `0x02` & 1B/12B/16B POD sizes.                | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops compilation immediately if lower seals or POD ABI layout drift.                               | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Six zero-cost `const _: () = assert!(...)` assertions verified before runtime.                      | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Pins & C-ABI Layout Assertions ([MIN/REQ]) ]------------------------------------------------ | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Compile-Time `tape::scan` Calipers ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(TAPE_TYPES_SEALED == 1 && OMNI_SCAN_SEALED == 1);                                            // ==| || [A.1] LWR_PIN   ||
const _: () = assert!(TAPE_SCAN_INTERFACE_REV == 5 && TAPE_SCAN_BATON_BIT == 0x02);                                // ==| || [A.1] REV_PIN   ||
const _: () = assert!(!TAPE_SCAN_MODULE_ID.is_empty());                                                            // ==| || [A.1] ID_PIN    ||
const _: () = assert!(core::mem::size_of::<TapeLeafStatus>() == 1);                                                // ==| || [A.1] ENM_PIN   ||
const _: () = assert!(core::mem::size_of::<TapeScanFlightCard>() == 12);                                           // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<TapeScanProofSheet>() == 16);                                           // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (In-Memory Scanner Self-Audit) | Z=0 VALIDATE ]----------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies `scan_tape_source` passes ordered 5-stage ribbons & catches swapped/missing stages.        | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees pure `.tape` spine scanning stays faithful before `tape::verify` grades policy.          | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure in-memory `tape_scan_self_audit()` running with zero filesystem I/O.                           | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive `tape_scan_self_audit` ([MIN/REQ]) ]----------------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `tape_scan_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Runs a pure in-memory self-audit verifying `scan_tape_source` spine order & Six-Clause scan.
 *
 * # Arguments
 * None (evaluates fixed static `.tape` ribbon probes in memory).
 *
 * # Returns
 * `Ok(())` when an ordered 5-stage ribbon passes cleanly and a swapped/missing ribbon fails.
 *
 * # Errors
 * Returns a static `[E-OMNI-0204]` diagnostic string if any scanner invariant drifts.
 *
 * # Panics & Invariants
 * Pure in-memory validation; never panics or touches disk.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0204 | Tryte5 243/0xF3 Halt]`: Emitted on any scanner self-audit failure.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn tape_scan_self_audit() -> Result<(), &'static str> {                                                          // | || [A.2] FN_SA     ||
    let spine: Vec<String> = super::types::TAPE_SPINE_KEYWORDS                                                       // | || [A.2] SA_SP0    ||
        .iter().map(|s| (*s).into()).collect();                                                                      // | || [A.2] SA_SP     ||
    let ok = concat!(                                                                                                // | || [A.2] SA_OK0    ||
        "METADATA [ P ] { [ X ] --> [ Y ] }\nHEAD [ H ] {}\n",                                                       // | || [A.2] SA_OK1    ||
        "BODY [ B ] {}\nAUDIT [ A ] {}\nREEL [ R ] {}\n",                                                            // | || [A.2] SA_OK2    ||
    );                                                                                                               // | || [A.2] SA_OKS    ||
    if !scan_tape_source(ok, &spine, &[]).is_clean() {                                                               // | || [A.2] SA_C1     ||
        return Err("[E-OMNI-0204] tape::scan self-audit failed: valid 5-stage ribbon rejected");                     // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_C1E    ||
    let swap = concat!(                                                                                              // | || [A.2] SA_SW0    ||
        "HEAD [ H ] { [ X ] --> [ Y ] }\nMETADATA [ P ] {}\n",                                                       // | || [A.2] SA_SW1    ||
        "BODY [ B ] {}\nAUDIT [ A ] {}\n",                                                                           // | || [A.2] SA_SW2    ||
    );                                                                                                               // | || [A.2] SA_SWS    ||
    let bad = scan_tape_source(swap, &spine, &[]);                                                                   // | || [A.2] SA_O2     ||
    if bad.out_of_order_spine.is_empty() || bad.missing_spine != vec!["REEL"] {                                      // | || [A.2] SA_C2     ||
        return Err("[E-OMNI-0204] tape::scan self-audit failed: spine fault detection drifted");                     // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_C2E    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate & Tryte5 DAR Ledger | Z=0 TRIAD ]----------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `tape_scan_triad_gate(rev)` and pins `DAR_MAP` for `tape::scan`.                               | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) on revision drift or self-audit fault before releasing `0x02`.                | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `tape_scan_self_audit()` then `eval_tape_scan_status(rev, true)`.                             | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `tape_scan_triad_gate` & O(1) DAR Fault Map ([STD]) ]---------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `tape_scan_triad_gate` & O(1) `DAR_MAP` ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// || | DAR_MAP  : A.1=O.3_pins_12B@R20 | A.2=scan_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5              | || [A.3] DAR_MAP   ||
/**
 * Runs the Wing-7C `tape::scan` Signal Triad gate for revision `rev`.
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
pub fn tape_scan_triad_gate(rev: u32) -> TapeLeafStatus {                                                            // | || [A.3] FN_TG     ||
    if tape_scan_self_audit().is_err() { return TapeLeafStatus::Halt; }                                              // | || [A.3] TG_SA     ||
    eval_tape_scan_status(rev, true)                                                                               // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [UNIT] Section 4 - Four-Section Inline Unit Tests | Z=0 UNIT_TESTS ]-----------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Verifies Six-Clause mask `0x3F`, comment immunity, spine fault lines & `0x02` commit.               | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Wing-7C `tape::scan` stays deterministic under `cargo test --lib`.                         | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]` with zero test leakage outside Block 4.                      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section `tape::scan` Unit Suite ([STD]) ]----------------------------------------------------- | || [A.4.1] SUITE   ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    /**
     * Section 1 (`Always Pass`) inline test verifying 5-stage spine, 6 clauses & `.omni` lowering.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `clause_mask == 0x3F`, `has_omni_lowering == true`, and `is_clean()` holds.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` on scanner regression.
     *
     * # Diagnostic & DAR Codes
     * Confirms clean `+1:PROCEED` scanning over full 6-clause `.tape` ribbons.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_tape_scan_sec1_always_pass_spine_clauses_and_lowering() {                                                // | || [A.4] T1_FN     ||
        let sp: Vec<String> = super::super::types::TAPE_SPINE_KEYWORDS                                               // | || [A.4] T1_SP0    ||
            .iter().map(|s| (*s).into()).collect();                                                                  // | || [A.4] T1_SP1    ||
        let src = concat!(                                                                                           // | || [A.4] T1_S0     ||
            "METADATA [ M ] {}\nHEAD [ H ] {}\nBODY [ B ] {\n",                                                      // | || [A.4] T1_S1     ||
            "WHO := {}\nWHAT := {}\nWHEN := {}\nWHY := {}\nWHERE := {}\nHOW := {}\n",                                // | || [A.4] T1_S2     ||
            "[ R ] --> [ mod.omni ]\n}\nAUDIT [ A ] {}\nREEL [ R ] {}\n",                                            // | || [A.4] T1_S3     ||
        );                                                                                                           // | || [A.4] T1_SE     ||
        let out = scan_tape_source(src, &sp, &[]);                                                                   // | || [A.4] T1_O      ||
        assert!(out.is_clean());                                                                                     // | || [A.4] T1_A1     ||
        assert_eq!(out.clause_mask, 0x3F);                                                                           // | || [A.4] T1_A2     ||
        assert!(out.has_omni_lowering);                                                                              // | || [A.4] T1_A3     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test verifying comment-spoofed spine immunity & shebang.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `# REEL` in a comment does not satisfy `REEL` and `#!` sets `has_shebang`.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` if negative scanner guards leak.
     *
     * # Diagnostic & DAR Codes
     * Exercises `0201` missing spine and `0203` W^X shebang observation paths.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_tape_scan_sec2_never_fail_comment_immunity_and_shebang() {                                               // | || [A.4] T2_FN     ||
        let sp: Vec<String> = super::super::types::TAPE_SPINE_KEYWORDS                                               // | || [A.4] T2_SP0    ||
            .iter().map(|s| (*s).into()).collect();                                                                  // | || [A.4] T2_SP1    ||
        let src = "#!/bin/sh\n# METADATA HEAD BODY AUDIT REEL\n[ A ] --> [ B ]\n";                                   // | || [A.4] T2_S      ||
        let out = scan_tape_source(src, &sp, &[]);                                                                   // | || [A.4] T2_O      ||
        assert!(out.has_shebang);                                                                                    // | || [A.4] T2_A1     ||
        assert_eq!(out.missing_spine.len(), 5);                                                                      // | || [A.4] T2_A2     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test verifying exact out-of-order line & triad gate.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when swapped `HEAD` reports line `1` and `tape_scan_triad_gate(5)` returns `Proceed`.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` on coordinate drift.
     *
     * # Diagnostic & DAR Codes
     * Locks exact 1-based line reporting for `[E-OMNI-0201 | Tryte5 244/0xF4 Rollback]`.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_tape_scan_sec3_invariants_exact_ooo_line_and_triad() {                                                   // | || [A.4] T3_FN     ||
        let sp: Vec<String> = super::super::types::TAPE_SPINE_KEYWORDS                                               // | || [A.4] T3_SP0    ||
            .iter().map(|s| (*s).into()).collect();                                                                  // | || [A.4] T3_SP1    ||
        let src = concat!(                                                                                           // | || [A.4] T3_S0     ||
            "HEAD [ H ] {}\nMETADATA [ M ] {}\nBODY [ B ] {}\n",                                                     // | || [A.4] T3_S1     ||
            "AUDIT [ A ] {}\nREEL [ R ] {}\n",                                                                       // | || [A.4] T3_S2     ||
        );                                                                                                           // | || [A.4] T3_S      ||
        let out = scan_tape_source(src, &sp, &[]);                                                                   // | || [A.4] T3_O      ||
        assert_eq!(out.out_of_order_spine, vec![(1, "HEAD".to_string())]);                                           // | || [A.4] T3_A1     ||
        assert_eq!(tape_scan_triad_gate(5), TapeLeafStatus::Proceed);                                                // | || [A.4] T3_A2     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying 16B Proof Sheet, Flight Card & `0x02` commit.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `tape_scan_proof_sheet` packs `0x02` and `commit_tape_scan_baton` succeeds.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on proof or commit law regression.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x02` release without `[E-OMNI-0204 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_tape_scan_sec4_emergence_proof_sheet_and_commit() {                                                      // | || [A.4] T4_FN     ||
        let ps = tape_scan_proof_sheet();                                                                            // | || [A.4] T4_PS     ||
        let card = tape_scan_flight_card();                                                                          // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_tape_scan_ready());                                                                               // | || [A.4] T4_RD     ||
        assert_eq!(commit_tape_scan_baton(&card), Ok(TAPE_SCAN_BATON_BIT));                                          // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `TapeScanProofSheet` evaluating Sec 1..Sec 4 once (`1x`) & releasing `0x02`.        | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `tape/mod.rs` verify `tape::scan` in O(1) without cascading re-evaluations.                    | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `tape_scan_flight_card` and `is_tape_scan_ready`.                            | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `tape_scan_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `tape::scan` criteria once (`1x`) and synthesizes a 16-byte [`TapeScanProofSheet`].
 *
 * # Arguments
 * None (evaluates compiled static pins and [`tape_scan_self_audit`] in a single pass).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`TapeScanProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x02` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 204` (`[E-OMNI-0204 | Tryte5 243/0xF3 Halt]`) on failure.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn tape_scan_proof_sheet() -> TapeScanProofSheet {                                                               // | || [A.5] FN_PS     ||
    let s1: i8 = if TAPE_TYPES_SEALED == 1 && OMNI_SCAN_SEALED == 1                                                  // | || [A.5] PS_S1A    ||
        && TAPE_SCAN_INTERFACE_REV == 5                                                                              // | || [A.5] PS_S1B    ||
    { 1 } else { -2 };                                                                                               // | || [A.5] PS_S1E    ||
    let s2: i8 = if tape_scan_self_audit().is_ok() { 1 } else { -2 };                                                // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 {                                                                                        // | || [A.5] PS_S3A    ||
        eval_tape_scan_status(TAPE_SCAN_INTERFACE_REV, true) as i8                                                   // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3E    ||
    let s4: i8 = if s1 == 1 && s2 == 1 && TAPE_SCAN_SEALED == 1 { s3 } else { -2 };                                  // | || [A.5] PS_S4     ||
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
        (TAPE_SCAN_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                              // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    TapeScanProofSheet {                                                                                             // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RETE   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Proves the `.tape` scanner tracks all 5 stages cleanly without comment false hits.     : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs monotonic spine checks, Six-Clause mask `0x3F` & 16B Proof Sheet.          : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Wing-7C `rust_audit.lib` certifying leaf `0x02` cleanly.      : || [A.6] ENGINE    ||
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
// || | - [C.1] [PLAY]    : `TAPE_SCAN_SEALED = 1` & 1x `is_tape_scan_ready()` readiness probe.                         | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] : Double-Rail CPI-SI projector (`project_tape_scan_rail`) & Tryte5 trunk mapper.              | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  : 1x `tape_scan_flight_card()` packing Block 4 A.5 Proof Sheet into 12B stack POD.            | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  : Pure `const fn` `can_commit_tape_scan` & `commit_tape_scan_baton` (`0x02`).                 | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] : Tri-Audience WHY, 4 witness states, `@closing_contract` & `@scripture_third_key`.           | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] Leaf Readiness Seal & Health Handshake | Z=0 PLAY ]---------------------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Publishes `TAPE_SCAN_SEALED = 1` and 1x Proof-bound `is_tape_scan_ready()`.                         | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Lets `tape::verify` and `tape/mod.rs` confirm leaf `0x02` readiness in O(1).                        | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `tape_scan_proof_sheet().earned_baton != 0`.                                              | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `TAPE_SCAN_SEALED` & `is_tape_scan_ready` ([MIN/REQ]) ]-------------------------------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: Leaf `0x02` Seal & Readiness Probe ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Compile-time seal pin attesting Wing-7C `tape::scan` Option A `5/5 +1:STANDARD` alignment.
 *
 * # Value & Invariants
 * Fixed to `1u8`; checked statically by `tape::verify` and `tape/mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0204 | Tryte5 243/0xF3 Halt]`: Unset seal halts downstream compilation.
 */                                                                                                                  // | || [C.1] DOC_SL    ||
pub const TAPE_SCAN_SEALED: u8 = 1;                                                                                // ==| || [SEAL] SCAN=1   ||
/**
 * Returns `true` when `tape::scan` synthesizes a non-zero earned baton in its 16B Proof Sheet.
 *
 * # Arguments
 * None (evaluates [`tape_scan_proof_sheet`] once).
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
pub fn is_tape_scan_ready() -> bool {                                                                                // | || [C.1] FN_RDY    ||
    tape_scan_proof_sheet().earned_baton != 0                                                                      // ==| || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail CPI-SI & Tryte5 Trunk Projectors | Z=0 PROJECT ]---------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `TapeScanFlightCard` into Double-Rail CPI-SI string & `Tryte5Trunk` sentinel.              | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps safe-stop quad-state diagnostics uniform across Wing-7C leaves.                               | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` match over `(macro_cpi, micro_si)`.                                                 | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: `project_tape_scan_rail` & `project_tape_scan_trunk` ([STD]) ]------------------------------------- | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: Double-Rail String & Tryte5 Trunk Mapping ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects a [`TapeScanFlightCard`] onto its Double-Rail CPI-SI status string.
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`TapeScanFlightCard`] to project.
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
pub const fn project_tape_scan_rail(card: &TapeScanFlightCard) -> &'static str {                                     // | || [C.2] FN_PR     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] PR_M0     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] PR_P1     ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] PR_0      ||
        (1, -1) => "CLEAR:ROLLBACK",                                                                                 // | || [C.2] PR_N1     ||
        _ => "HALT:HALT",                                                                                            // | || [C.2] PR_HL     ||
    }                                                                                                              // ==| || [C.2] PR_END    ||
}                                                                                                                    // | || [C.2] FN_PRE    ||
/**
 * Maps a [`TapeScanFlightCard`] onto its Tryte5 sentinel trunk (`Proceed/Await/Rollback/Halt`).
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`TapeScanFlightCard`] to classify.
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
pub const fn project_tape_scan_trunk(card: &TapeScanFlightCard) -> crate::error::Tryte5Trunk {                       // | || [C.2] FN_PT     ||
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
// || | DOC: WHAT - Synthesizes 12B `TapeScanFlightCard` consuming Block 4 A.5 `tape_scan_proof_sheet` once (`1x`).     | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Prevents redundant self-audit cascades by binding Block 5 directly to A.5 Proof Sheet truth.        | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reads `ps.validity` and `ps.t4_verdict` into stack-only C-ABI fields.                               | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: `tape_scan_flight_card` Proof-Bound Constructor ([MIN/REQ]) ]-------------------------------------- | || [C.3.1] CARD    ||
// || | - - [ Group C.3.1.a: `tape_scan_flight_card` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/**
 * Synthesizes a 12-byte [`TapeScanFlightCard`] bound directly to Block 4 A.5 Proof Sheet truth.
 *
 * # Arguments
 * None (consumes [`tape_scan_proof_sheet`] in a single pass).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`TapeScanFlightCard`] reflecting live leaf readiness.
 *
 * # Panics & Invariants
 * Stack-only zero-heap constructor; never panics.
 *
 * # Diagnostic & DAR Codes
 * Sets `macro_cpi = -2` whenever Proof Sheet validity fails (`E-OMNI-0204`).
 */                                                                                                                  // | || [C.3] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.3] MU_FC     ||
pub fn tape_scan_flight_card() -> TapeScanFlightCard {                                                               // | || [C.3] FN_FC     ||
    let ps = tape_scan_proof_sheet();                                                                                // | || [C.3] FC_PS     ||
    let macro_cpi: i8 = if ps.validity > 0 { 1 } else { -2 };                                                        // | || [C.3] FC_MC     ||
    let lower: u8 = (TAPE_TYPES_SEALED & 1) | ((OMNI_SCAN_SEALED & 1) << 1);                                         // | || [C.3] FC_LW     ||
    TapeScanFlightCard {                                                                                             // | || [C.3] FC_R0     ||
        baton_bit: TAPE_SCAN_BATON_BIT, interface_rev: TAPE_SCAN_INTERFACE_REV,                                      // | || [C.3] FC_R1     ||
        macro_cpi, micro_si: ps.t4_verdict, lower_mask: lower, reserved: 0,                                          // | || [C.3] FC_R2     ||
    }                                                                                                              // ==| || [C.3] FC_RE     ||
}                                                                                                                    // | || [C.3] FN_FCE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate (`0x02`) | Z=0 COMMIT ]------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Verifies Commit Law via `can_commit_tape_scan` & releases baton `0x02` cleanly.                     | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses forged or degraded Flight Cards fail-closed before `tape/mod.rs` accepts `0x02`.            | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` guard checking `baton_bit`, `interface_rev`, `lower_mask == 0x03` & rails.          | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: `can_commit_tape_scan` & `commit_tape_scan_baton` ([MIN/REQ]) ]------------------------------------ | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: Atomic `0x02` Leaf Commit Gate ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
/**
 * Returns `true` iff `card` satisfies Commit Law for Wing-7C `tape::scan` (`0x02`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`TapeScanFlightCard`].
 *
 * # Returns
 * `true` when `baton_bit == 0x02`, `interface_rev == 5`, `lower_mask == 0x03`, `macro_cpi == 1`,
 * and `micro_si >= 0`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Prevents `[E-OMNI-0204]` degraded cards from committing `0x02`.
 */                                                                                                                  // | || [C.4] DOC_CC    ||
#[must_use]                                                                                                          // | || [C.4] MU_CC     ||
pub const fn can_commit_tape_scan(card: &TapeScanFlightCard) -> bool {                                               // | || [C.4] FN_CC     ||
    card.baton_bit == TAPE_SCAN_BATON_BIT                                                                            // | || [C.4] CC_1      ||
        && card.interface_rev == TAPE_SCAN_INTERFACE_REV                                                             // | || [C.4] CC_2      ||
        && card.lower_mask == 0x03                                                                                   // | || [C.4] CC_3      ||
        && card.macro_cpi == 1                                                                                       // | || [C.4] CC_4      ||
        && card.micro_si >= 0                                                                                      // ==| || [C.4] CC_5      ||
}                                                                                                                    // | || [C.4] FN_CCE    ||
/**
 * Atomically verifies [`can_commit_tape_scan`] before releasing leaf baton `0x02`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`TapeScanFlightCard`] seeking baton commit.
 *
 * # Returns
 * `Ok(TAPE_SCAN_BATON_BIT)` (`0x02`) on clean Commit Law pass.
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
pub const fn commit_tape_scan_baton(card: &TapeScanFlightCard) -> Result<u32, &'static str> {                        // | || [C.4] FN_CMT    ||
    if can_commit_tape_scan(card) { Ok(TAPE_SCAN_BATON_BIT) } else { Err("E-OMNI-0204") }                          // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes the `.tape` 5-stage ribbon scanner cleanly so policy checks can trust it.       : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `TAPE_SCAN_SEALED`, 12B Flight Card & atomic `0x02` commit gate.       : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Wing-7C leaf port sealing `tape::scan` with V2 3rd witness.   : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=rust_closing_port | t4_state=+1:PROCEED                  : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4 | double_rail=true | proof_bound=true | commit_mode=pass_on | no_leak=true  : || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ witness_states=4 | audience=tri | schema_tier=standard | third_key=true                    : || [C.5] CONTR_3   ||
// ||   : @closing_contract+ subsections=4 | groups=4                                                                   : || [C.5] CONTR_4   ||
// ||   : - witness_proceed  (+1:PROCEED)  : `tape::scan` verified Sound; committing baton `0x02` cleanly.              : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Scanner rests calmly at equilibrium awaiting next grammar wave.            : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk `Closing <-- Audit` localizes scanner drift via DAR.          : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : ABI drift or `[E-OMNI-0204]` fault locks `0x02` promotion closed.          : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key 1 Kings 8:25 (open:WEB) [C37.20[--+-+]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "Now therefore, Yahweh, the God of Israel, keep with your servant David my father that which you have       : || [C.5] 3RD_TXT   ||
// ||   :    promised him, saying, There shall not fail you a man in my sight to sit on the throne of Israel, if only   : || [C.5] 3RD_TXT+  ||
// ||   :    your children take heed to their way, to walk before me as you have walked before me."                     : || [C.5] 3RD_TXT2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
