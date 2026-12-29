// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7C .omni Auditor Scan Leaf         | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/languages/omnicode/omni/scan.rs                                 | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.languages.omnicode.omni.scan                        | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.omnicode.omni                                      | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7C (`0x0001`) - Native `.omni` Transition, Lane, Container & W^X Scanner (`0x02`)   | || [M.2] LAYER     ||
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
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck` Wing 7C Native `.omni` Capsule)               | || [M.4] SYSTEM    ||
// || | @role          Scan `.omni` Assembly Sources for Transitions, Lane Heads, Modal Bangs, Containers & W^X Safety  | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7C `.omni` Scan Leaf)                        | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) single-pass byte scanner over `.omni` objects without freezing `tier_1_working` grammar     | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x02 (scan) | IDEAL=O(N) Grammar-Safe Pass | MAX=Track 0..3 .omni Objects   | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: omni/mod.rs | below: omni/types.rs + Rungs 1..6 (`0x007F`) | out: omni/verify.rs         | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Tracks `{...}`, `[...]`, `(...)`, `<...>` balance, transitions, lanes & modal bangs cleanly.  | || [M.6] INVAR 2   ||
// || |                3. Detects `#!` shebangs (W^X breach) while leaving unquarantined Tier-1 ribbons free to evolve. | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 2 Kings 21:25                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "Now the rest of the acts of Amon which he did, are they not written in the book of the chronicles of the   : || [Z:-1] KJV_TXT  ||
// ||   :    kings of Judah?"                                                                                           : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web 2 Kings 23:21                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "The king commanded all the people, saying, Keep the Passover to Yahweh your God, as it is written in this  : || [Z:-1] WEB_TXT  ||
// ||   :    book of the covenant."                                                                                     : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C41.181[+-+-0]] (2 Kings 21:25) | [C41.223[++-+0]] (2 Kings 23:21) dual-witness coordinates   : || [Z:-1] ANCHOR   ||
// ||   : @principle     Pure `.omni` scanning verifies living structural lanes while honoring the covenant of W^X      : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:cf617a857b7bb098e28bfb0f:816c48d561eea8c94495d2d2a8778c05f2e59ec37bec01e3      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Reads native `.omni` assembly files line by line to confirm matched containers,      : || [M.8] HUMAN     ||
// ||   :     clear transition arrows, valid lane markers, and non-executable W^X safety.                               : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `scan_omni_content()` populating `OmniScanOutcome` with transition  : || [M.8] INTERMED  ||
// ||   :     counts, lane-head records, modal-bang counts, container balance, and W^X shebang diagnostics.             : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Wing-7C `.omni` scan leaf (`0x02`) strictly downward over             : || [M.8] ENGINE    ||
// ||   :     `omni::types` (`0x01`) and Rungs `1..6` (`0x007F`), feeding pure observations into `omni::verify`.        : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, native `.omni` scanner contract, and ALGO-02 V2 witness locked; yielding Static Hemisphere X.       : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Native `.omni` Assembly Scanner    | [Z:+1] OPEN   || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Module Doc | [O.2] Imports | [O.3] Pins | [O.4] Proof PODs | [O.5..6] Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index (class=rust_opening.lib | O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------------+ || [MIN/REQ] O.0   ||
// || | - [O.1] Module Doc  : Inner `/*! ... */` documentation for Wing-7C `omnicode::omni::scan`.                      | || [O.0] ITEM_1    ||
// || | - [O.2] Imports     : Downward `super::types` constants & `OmniScanOutcome` (`zero_deps`).                      | || [O.0] ITEM_2    ||
// || | - [O.3] Pins        : Rev 5, leaf baton `0x02`, and `OMNI_SCAN_MODULE_ID`.                                      | || [O.0] ITEM_3    ||
// || | - [O.4] Proof PODs  : Fixed 12-byte `OmniScanFlightCard` and 16-byte `OmniScanProofSheet` C-ABI PODs.           | || [O.0] ITEM_4    ||
// || | - [O.5..6] Posture  : Tri-Audience mental model and `@intake_posture` gate into Block 3.                        | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module-Level Rustdoc Header | Z=0 DOCS ]---------------------------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Documents Wing-7C `omnicode::omni::scan` pure single-pass `.omni` lexical scanner.                  | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Separates string-safe comment stripping & operator observation from verifier policy emission.       | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Inner `/*! ... */` module rustdoc verified cleanly under `cargo doc -D warnings`.                   | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Inner Module Documentation ([MIN/REQ]) ]----------------------------------------------------------- | || [O.1.1] DOC     ||
// || | - - [ Group O.1.1.a: `omnicode::omni::scan` Module Rustdoc ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Pure single-pass lexical and structural scanner for native `.omni` symbolic assembly files
 * inside Wing 7C (`auditors::languages::omnicode::omni::scan`).
 *
 * # Purpose
 * Strips `#` comments safely outside double-quoted strings, counts spatial container borders
 * (`[`, `{`, `<`, `(`), detects Tier-0/1 directional and border-cast lane operators, counts
 * graduated modal bang guards, checks per-line container balance, and flags Line-1 `#!` shebangs.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0101 | Tryte5 244/0xF4 Rollback]`: Feeds missing border/flow findings to `verify`.
 * - `[E-OMNI-0102 | Tryte5 244/0xF4 Rollback]`: Feeds container imbalance lines to `verify`.
 * - `[E-OMNI-0103 | Tryte5 243/0xF3 Halt]`: Flags `has_shebang` for W^X passivity rejection.
 * - `[E-OMNI-0104 | Tryte5 243/0xF3 Halt]`: Scanner self-audit or Proof Sheet tripwire.
 */                                                                                                                  // | || [O.1] MOD_DOCE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Approved Downward Crate Imports | Z=0 IMPORTS ]--------------------------------------------------------+ || [O.2] IMPORTS   ||
// || | DOC: WHAT - Imports `super::types` operator tables, `OmniLeafStatus`, `OmniScanOutcome` & `OMNI_TYPES_SEALED`.  | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict intra-capsule downward flow (`types -> scan`) with zero upward coupling.            | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports only (`zero_deps`, zero glob imports).                                       | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Downward `omni::types` Imports ([MIN/REQ]) ]------------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Intra-Capsule `types` Dependencies ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use super::types::{                                                                                                  // | || [O.2] USE_TY0   ||
    OMNI_FLOW_OPERATORS, OMNI_LANE_OPERATORS, OMNI_TYPES_SEALED, OmniLeafStatus, OmniScanOutcome,                    // | || [O.2] USE_TY1   ||
    count_spatial_borders, has_modal_bang_marker,                                                                    // | || [O.2] USE_TY2   ||
};                                                                                                                   // | || [O.2] USE_TYE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Leaf Baton & Module Identity Pins | Z=0 CONSTANTS ]--------------------------------+ || [O.3] PINS      ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x02`, and `OMNI_SCAN_MODULE_ID`.                                          | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors downward interlock (`OMNI_TYPES_SEALED`) and static calipers in Block 4 `A.1`.              | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Static `pub const` pins checked at compile time prior to any runtime scan.                          | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Baton & Module Identity Pins ([MIN/REQ]) ]----------------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Immutable `omni::scan` Constants ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/**
 * Interface revision pin locked by Wing-7C `omni::scan` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed to `5u32`; verified at compile time in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0104 | Tryte5 243/0xF3 Halt]`: Revision drift halts scan commit.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const OMNI_SCAN_INTERFACE_REV: u32 = 5;                                                                        // ==| || [PIN] REV=5     ||
/**
 * Intra-capsule leaf baton bit owned by `omni::scan` (`0x02`).
 *
 * # Value & Invariants
 * Disjoint bit `0x02` OR-ed with `types` (`0x01`) and `verify` (`0x04`) into `0x07`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0104 | Tryte5 243/0xF3 Halt]`: Missing bit blocks `omni/mod.rs` rollup.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const OMNI_SCAN_BATON_BIT: u32 = 0x02;                                                                         // ==| || [PIN] BIT=0x02  ||
/**
 * Canonical dot-separated module identifier for `omni::scan` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Fixed string `"omnicode.track7.validator.omnicheck.auditors.languages.omnicode.omni.scan"`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0104 | Tryte5 243/0xF3 Halt]`: Verified unique by `omni/mod.rs`.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const OMNI_SCAN_MODULE_ID: &str =                                                                                // | || [O.3] MID_0     ||
    "omnicode.track7.validator.omnicheck.auditors.languages.omnicode.omni.scan";                                   // ==| || [PIN] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: C-ABI Flight Card & Proof Sheet PODs | Z=0 ONTOLOGY ]--------------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Declares exact 12-byte `OmniScanFlightCard` and 16-byte `OmniScanProofSheet` PODs.                  | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Carries zero-heap O(1) scan readiness and criteria proofs upward to `verify` and `omni/mod.rs`.     | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` zero-padding layouts locked statically in Block 4 `A.1`.                               | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: `OmniScanFlightCard` & `OmniScanProofSheet` ([STD]) ]---------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: 12B Flight Card & 16B Proof Sheet PODs ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `omni::scan`.
 *
 * # Fields
 * - `baton_bit`: Disjoint leaf baton (`OMNI_SCAN_BATON_BIT == 0x02`).
 * - `interface_rev`: Locked Rev-5 ABI pin (`5`).
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `types_sealed` / `reserved`: Lower leaf seal mirror (`1`) and zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0104 | Tryte5 243/0xF3 Halt]`: Returned when Commit Law refuses release.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct OmniScanFlightCard {                                                                                      // | || [O.4] FC_DEF    ||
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
     * Lower `omni::types` seal witness (`1`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub types_sealed: u8,                                                                                            // | || [POD] LOWER     ||
    /**
     * Zero alignment tail (`0`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD for `omni::scan`.
 *
 * # Fields
 * - `earned_baton`: Packed baton word (`0x02` in high 16 bits when valid and sound, else `0`).
 * - `criteria_mask` / `escalation_code`: 4-bit pass mask (`0x000F`) and DAR subcode (`0`/`104`).
 * - `sec1_verify..sec4_emerge`, `validity`, `soundness`, `t4_verdict`, `reserved`: T4 verdicts.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `16` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0104 | Tryte5 243/0xF3 Halt]`: Encodes `escalation_code = 104` on fault.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct OmniScanProofSheet {                                                                                      // | || [O.4] PS_DEF    ||
    /**
     * Packed baton word (`0x02` in high 16 bits when valid and sound, else `0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Sec 1..Sec 4 (`0x000F` on full pass).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * DAR escalation subcode (`0` none, `104` halt).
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
// ||   : For Everyday Builders: Reads `.omni` assembly lines safely without altering files or tripping over comments.  : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Separates `#` comment stripping & operator telemetry from policy error emission. : || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Wing-7C leaf (`0x02`) feeding `omni::verify` (`0x04`).        : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Pure `.omni` Comment Stripper & Scanner   | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] Stripper | [B.2] Balance & Source Scanner | [B.3] Status Gate | [B.4] WHY/Gate  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Scanner Map (class=rust_body.lib | B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 MAP ]------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Comment Strip   : `strip_hash_comment` string-safe `#` comment stripper (`\"` aware).        | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Source Scanner  : `scan_omni_source` counting borders, flow, lanes, modals & pair balance.   | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Status Gate     : `eval_omni_scan_status` pure `const fn` quad-state evaluator.              | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Aud WHY     : Zero-`#[test]` Body boundary + `@body_contract` handoff to Block 4.        | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] String-Safe `#` Comment Stripper | Z=0 STRIPPER ]---------------------------------------------+ || [B.1] STRIPPER  ||
// || | DOC: WHAT - Strips unquoted `# ...` comments from a single `.omni` or `.tape` source line.                      | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents `#` inside quoted strings from truncating active code while silencing Option A gutters.    | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Single-pass byte scan tracking double-quote state and `\` escape prefixes (`zero_heap`).            | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `strip_hash_comment` Pure Helper ([MIN/REQ]) ]----------------------------------------------------- | || [B.1.1] STRIP   ||
// || | - - [ Group B.1.1.a: `strip_hash_comment` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Strips `# ...` comments outside double-quoted strings on a single `.omni` or `.tape` line.
 *
 * # Arguments
 * - `line`: Single UTF-8 source line without trailing newline.
 *
 * # Returns
 * Subslice of `line` preceding the first unquoted `#`, or the full `line` when none exists.
 *
 * # Panics & Invariants
 * Pure O(N) byte scan returning a borrowed slice with zero heap allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0101..0102]`: Ensures Option A `#` right-wall gutter comments never distort scans.
 */                                                                                                                  // | || [B.1] DOC_SHC   ||
#[must_use]                                                                                                          // | || [B.1] MU_SHC    ||
pub fn strip_hash_comment(line: &str) -> &str {                                                                      // | || [B.1] FN_SHC    ||
    let bytes = line.as_bytes();                                                                                     // | || [B.1] SHC_B     ||
    let mut in_quote = false;                                                                                        // | || [B.1] SHC_Q     ||
    let mut i = 0usize;                                                                                              // | || [B.1] SHC_I     ||
    while i < bytes.len() {                                                                                          // | || [B.1] SHC_LP    ||
        let b = bytes[i];                                                                                            // | || [B.1] SHC_CH    ||
        if b == b'"' {                                                                                               // | || [B.1] SHC_DQ0   ||
            let escaped = i > 0 && bytes[i - 1] == b'\\';                                                            // | || [B.1] SHC_ESC   ||
            if !escaped { in_quote = !in_quote; }                                                                    // | || [B.1] SHC_TGL   ||
        } else if b == b'#' && !in_quote {                                                                           // | || [B.1] SHC_HS0   ||
            return &line[..i];                                                                                       // | || [B.1] SHC_RET1  ||
        }                                                                                                            // | || [B.1] SHC_HSE   ||
        i += 1;                                                                                                      // | || [B.1] SHC_INC   ||
    }                                                                                                                // | || [B.1] SHC_ELP   ||
    line                                                                                                           // ==| || [B.1] SHC_RET   ||
}                                                                                                                    // | || [B.1] FN_SHCE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Pure Single-Pass `.omni` Assembly Scanner | Z=0 SCANNER ]-----------------------------------+ || [B.2] SCANNER   ||
// || | DOC: WHAT - Scans `.omni` source into `OmniScanOutcome` (W^X, borders, flow, lanes, modals, origin & balance).  | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Separates pure structural observation from `omni::verify` policy decisions and Rung-6 dispatch.     | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Single-pass line walk maintaining a whole-file `[`/`{`/`(` container stack across multi-line cells. | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `scan_omni_source` & Container Balance Stack ([MIN/REQ]) ]----------------------------------------- | || [B.2.1] SCAN    ||
// || | - - [ Group B.2.1.a: `scan_omni_source` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * Scans native `.omni` symbolic assembly source text into a read-only [`OmniScanOutcome`].
 *
 * # Arguments
 * - `text`: Full UTF-8 `.omni` source text.
 * - `flow_ops`: Configured directional/flow operator strings from `RuleSet::flow_operators`.
 *
 * # Returns
 * Owned [`OmniScanOutcome`] reporting shebang status, border count, flow presence, lane and modal
 * bang counts, `=<God>=` origin presence, container-imbalance lines, and active line count.
 *
 * # Panics & Invariants
 * Pure read-only scanner tolerating arbitrary multi-line `{ ... }` blocks; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0101]`: Populates `border_count`, `has_flow_op`, and `lane_op_count`.
 * - `[E-OMNI-0102]`: Populates `modal_bang_count` and `unbalanced_lines`.
 * - `[E-OMNI-0103]`: Sets `has_shebang` when Line 1 starts with `#!`.
 */                                                                                                                  // | || [B.2] DOC_SOS   ||
#[must_use]                                                                                                          // | || [B.2] MU_SOS    ||
pub fn scan_omni_source(text: &str, flow_ops: &[String]) -> OmniScanOutcome {                                        // | || [B.2] FN_SOS    ||
    let mut out = OmniScanOutcome {                                                                                  // | || [B.2] SOS_O0    ||
        has_shebang: text.starts_with("#!"),                                                                         // | || [B.2] SOS_SHB   ||
        ..Default::default()                                                                                         // | || [B.2] SOS_DEF   ||
    };                                                                                                               // | || [B.2] SOS_OE    ||
    let mut stack: Vec<(u8, usize)> = Vec::new();                                                                    // | || [B.2] SOS_STK   ||
    for (idx, line) in text.lines().enumerate() {                                                                    // | || [B.2] SOS_LP    ||
        let line_no = idx + 1;                                                                                       // | || [B.2] SOS_LN    ||
        let code = strip_hash_comment(line).trim();                                                                  // | || [B.2] SOS_CD    ||
        if code.is_empty() { continue; }                                                                             // | || [B.2] SOS_EMP   ||
        out.active_lines += 1;                                                                                       // | || [B.2] SOS_ACT   ||
        out.border_count += count_spatial_borders(code);                                                             // | || [B.2] SOS_BRD   ||
        if !out.has_flow_op                                                                                          // | || [B.2] SOS_FL0   ||
            && (flow_ops.iter().any(|op| code.contains(op.as_str()))                                                 // | || [B.2] SOS_FL1   ||
                || OMNI_FLOW_OPERATORS.iter().any(|op| code.contains(op)))                                           // | || [B.2] SOS_FL2   ||
        {                                                                                                            // | || [B.2] SOS_FL3   ||
            out.has_flow_op = true;                                                                                  // | || [B.2] SOS_FL4   ||
        }                                                                                                            // | || [B.2] SOS_FLE   ||
        for op in OMNI_LANE_OPERATORS { out.lane_op_count += code.matches(op).count(); }                             // | || [B.2] SOS_LAN   ||
        if has_modal_bang_marker(code) { out.modal_bang_count += 1; }                                                // | || [B.2] SOS_MOD   ||
        if code.contains("=<God>=") { out.has_origin_anchor = true; }                                                // | || [B.2] SOS_ORG   ||
        let bytes = code.as_bytes();                                                                                 // | || [B.2] SOS_BY    ||
        let mut in_q = false;                                                                                        // | || [B.2] SOS_IQ    ||
        let mut bi = 0usize;                                                                                         // | || [B.2] SOS_BI    ||
        while bi < bytes.len() {                                                                                     // | || [B.2] SOS_BLP   ||
            let b = bytes[bi];                                                                                       // | || [B.2] SOS_BCH   ||
            if b == b'"' && (bi == 0 || bytes[bi - 1] != b'\\') {                                                    // | || [B.2] SOS_BQ    ||
                in_q = !in_q;                                                                                        // | || [B.2] SOS_BQT   ||
            } else if !in_q {                                                                                        // | || [B.2] SOS_NQ    ||
                match b {                                                                                            // | || [B.2] SOS_M0    ||
                    b'[' | b'{' | b'(' => stack.push((b, line_no)),                                                  // | || [B.2] SOS_OP    ||
                    b']' | b'}' | b')' => {                                                                          // | || [B.2] SOS_CL0   ||
                        let want = match b { b']' => b'[', b'}' => b'{', _ => b'(' };                                // | || [B.2] SOS_WNT   ||
                        if stack.last().is_some_and(|(o, _)| *o == want) {                                           // | || [B.2] SOS_POP   ||
                            let _ = stack.pop();                                                                     // | || [B.2] SOS_PP    ||
                        } else if out.unbalanced_lines.last().copied() != Some(line_no) {                            // | || [B.2] SOS_UB0   ||
                            out.unbalanced_lines.push(line_no);                                                      // | || [B.2] SOS_UB1   ||
                        }                                                                                            // | || [B.2] SOS_UBE   ||
                    }                                                                                                // | || [B.2] SOS_CLE   ||
                    _ => {}                                                                                          // | || [B.2] SOS_OT    ||
                }                                                                                                    // | || [B.2] SOS_ME    ||
            }                                                                                                        // | || [B.2] SOS_NQE   ||
            bi += 1;                                                                                                 // | || [B.2] SOS_BIN   ||
        }                                                                                                            // | || [B.2] SOS_ELB   ||
    }                                                                                                                // | || [B.2] SOS_ELP   ||
    for (_, open_ln) in stack {                                                                                      // | || [B.2] SOS_REM0  ||
        if !out.unbalanced_lines.contains(&open_ln) { out.unbalanced_lines.push(open_ln); }                          // | || [B.2] SOS_REM1  ||
    }                                                                                                                // | || [B.2] SOS_REME  ||
    out                                                                                                            // ==| || [B.2] SOS_RET   ||
}                                                                                                                    // | || [B.2] FN_SOSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Leaf Status Evaluator | Z=0 GATE ]--------------------------------------------+ || [B.3] GATE      ||
// || | DOC: WHAT - Evaluates Rev 5 and readiness into `OmniLeafStatus` (`Proceed/Rollback/Halt`).                      | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 triad gate and 16B Proof Sheet synthesis on one pure `const fn`.                    | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Checks `OMNI_TYPES_SEALED == 1`, `rev == OMNI_SCAN_INTERFACE_REV`, and `ready`.                     | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `eval_omni_scan_status` Pure Evaluator ([MIN/REQ]) ]----------------------------------------------- | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_omni_scan_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Evaluates [`OmniLeafStatus`] for `omni::scan` from ABI revision and readiness flag.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 * - `ready`: `true` when comment stripping and container scanner passed self-check.
 *
 * # Returns
 * - [`OmniLeafStatus::Halt`] (`-2`) if `OMNI_TYPES_SEALED != 1` or `rev != 5`.
 * - [`OmniLeafStatus::Rollback`] (`-1`) if `ready` is `false`.
 * - [`OmniLeafStatus::Proceed`] (`+1`) otherwise.
 *
 * # Panics & Invariants
 * Pure `const fn` with zero allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0104 | Tryte5 243/0xF3 Halt]`: Returned on ABI revision or lower-leaf drift.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_omni_scan_status(rev: u32, ready: bool) -> OmniLeafStatus {                                        // | || [B.3] FN_EV     ||
    if OMNI_TYPES_SEALED != 1 || rev != OMNI_SCAN_INTERFACE_REV {                                                    // | || [B.3] EV_C1     ||
        OmniLeafStatus::Halt                                                                                         // | || [B.3] EV_H      ||
    } else if !ready {                                                                                               // | || [B.3] EV_C2     ||
        OmniLeafStatus::Rollback                                                                                     // | || [B.3] EV_R      ||
    } else {                                                                                                         // | || [B.3] EV_C3     ||
        OmniLeafStatus::Proceed                                                                                    // ==| || [B.3] EV_P      ||
    }                                                                                                                // | || [B.3] EV_END    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - + || [B.4] CONTRACT  ||
// ||   : For Everyday Builders: Reads `.omni` assembly lines safely and spots unclosed brackets or missing arrows.     : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Combines string-safe `#` comment stripping with whole-file `[`/`{`/`(` balance.  : || [B.4] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Pure `rust_body.lib` Wing-7C leaf (`subsystems=3`, zero `#[test]`).     : || [B.4] ENGINE    ||
// ||   : @body_contract class=rust_body.lib | subsystems=3 | zero_deps=true | zero_unsafe=true | no_leak=true          : || [B.4] CONTR_1   ||
// ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=3 | groups=3                                : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | `omni::scan` QA         | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Calipers | [A.2] Self-Audit | [A.3] Triad | [A.4] Tests | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX (class=rust_audit.lib | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ATRIUM ]-------------------+ || [MIN/REQ] A.0   ||
// || | - [A.1] [VERIFY]   Calipers    : Compile-time pins for `OMNI_TYPES_SEALED`, Rev 5, `0x02` & 12B/16B POD ABI.    | || [A.0] STEP_1    ||
// || | - [A.2] [VALIDATE] Self-Audit  : `omni_scan_self_audit` proving comment stripping, balance & shebang detection. | || [A.0] STEP_2    ||
// || | - [A.3] [TRIAD]    Triad Gate  : `omni_scan_triad_gate` & O(1) `DAR_MAP` for `omni::scan`.                      | || [A.0] STEP_3    ||
// || | - [A.4] [UNIT]     Unit Suite  : Four-Section inline `#[cfg(test)]` tests for `omni::scan`.                     | || [A.0] STEP_4    ||
// || | - [A.5] [PROOF]    Proof Sheet : 1x executable `omni_scan_proof_sheet` synthesizing 16B Proof Sheet.            | || [A.0] STEP_5    ||
// || | - [A.6] [WHY]      Contract    : Tri-Audience WHY + `@audit_contract` sealing Block 4.                          | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 VERIFY ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks `OMNI_TYPES_SEALED`, Rev 5, baton `0x02`, module ID & 1B/12B/16B POD sizes.                   | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops compilation immediately if lower `omni::types` seal or POD ABI layout drifts.                 | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Six zero-cost `const _: () = assert!(...)` assertions verified before runtime.                      | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Pins & C-ABI Layout Assertions ([MIN/REQ]) ]------------------------------------------------ | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Compile-Time `omni::scan` Calipers ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(OMNI_TYPES_SEALED == 1 && OMNI_SCAN_INTERFACE_REV == 5);                                     // ==| || [A.1] REV_PIN   ||
const _: () = assert!(OMNI_SCAN_BATON_BIT == 0x02);                                                                // ==| || [A.1] BIT_PIN   ||
const _: () = assert!(!OMNI_SCAN_MODULE_ID.is_empty());                                                            // ==| || [A.1] ID_PIN    ||
const _: () = assert!(core::mem::size_of::<OmniLeafStatus>() == 1);                                                // ==| || [A.1] ENM_PIN   ||
const _: () = assert!(core::mem::size_of::<OmniScanFlightCard>() == 12);                                           // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<OmniScanProofSheet>() == 16);                                           // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (In-Memory Scanner Self-Audit) | Z=0 VALIDATE ]----------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies `strip_hash_comment` & `scan_omni_source` across clean, shebang & unbalanced buffers.      | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees pure `.omni` scanning stays faithful before `omni::verify` builds policy on top.         | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure in-memory `omni_scan_self_audit()` running with zero filesystem I/O.                           | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive `omni_scan_self_audit` ([MIN/REQ]) ]----------------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `omni_scan_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Runs a pure in-memory self-audit verifying `strip_hash_comment` and `scan_omni_source`.
 *
 * # Arguments
 * None (evaluates fixed static `.omni` assembly probes in memory).
 *
 * # Returns
 * `Ok(())` when clean multi-line `.omni` passes and shebang / unbalanced probes flag faults.
 *
 * # Errors
 * Returns a static `[E-OMNI-0104]` diagnostic string if any scanner invariant drifts.
 *
 * # Panics & Invariants
 * Pure in-memory validation; never panics or touches disk.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0104 | Tryte5 243/0xF3 Halt]`: Emitted on any scanner self-audit failure.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn omni_scan_self_audit() -> Result<(), &'static str> {                                                          // | || [A.2] FN_SA     ||
    if strip_hash_comment("a \"#kept\" # dropped").trim() != "a \"#kept\"" {                                         // | || [A.2] SA_C1     ||
        return Err("[E-OMNI-0104] omni::scan self-audit failed: quote-safe strip drifted");                          // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_C1E    ||
    let ok = "ORIGIN :: { =<God>= --> [ Steward ] }\n[!guard] --> [ 0 : AWAIT ]\n";                                  // | || [A.2] SA_OKS    ||
    let out_ok = scan_omni_source(ok, &[]);                                                                          // | || [A.2] SA_O1     ||
    if !out_ok.is_clean() || !out_ok.has_origin_anchor || out_ok.modal_bang_count != 1 {                             // | || [A.2] SA_C2     ||
        return Err("[E-OMNI-0104] omni::scan self-audit failed: clean .omni scan drifted");                          // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_C2E    ||
    let bad = "#!/bin/sh\n[ Unclosed --> { B\n";                                                                     // | || [A.2] SA_BDS    ||
    let out_bad = scan_omni_source(bad, &[]);                                                                        // | || [A.2] SA_O2     ||
    if !out_bad.has_shebang || out_bad.unbalanced_lines.is_empty() {                                                 // | || [A.2] SA_C3     ||
        return Err("[E-OMNI-0104] omni::scan self-audit failed: fault detection drifted");                           // | || [A.2] SA_E3     ||
    }                                                                                                                // | || [A.2] SA_C3E    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate & Tryte5 DAR Ledger | Z=0 TRIAD ]----------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `omni_scan_triad_gate(rev)` and pins `DAR_MAP` for `omni::scan`.                               | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) on revision drift or self-audit fault before releasing `0x02`.                | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `omni_scan_self_audit()` then `eval_omni_scan_status(rev, true)`.                             | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `omni_scan_triad_gate` & O(1) DAR Fault Map ([STD]) ]---------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `omni_scan_triad_gate` & O(1) `DAR_MAP` ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// || | DAR_MAP  : A.1=O.3_pins_12B@R20 | A.2=scan_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5              | || [A.3] DAR_MAP   ||
/**
 * Runs the Wing-7C `omni::scan` Signal Triad gate for revision `rev`.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 *
 * # Returns
 * [`OmniLeafStatus::Proceed`] when self-audit passes at Rev 5, else [`OmniLeafStatus::Halt`].
 *
 * # Panics & Invariants
 * Fails closed on any self-audit failure or revision mismatch; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0104 | Tryte5 243/0xF3 Halt]`: Returned whenever self-audit or revision fails.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn omni_scan_triad_gate(rev: u32) -> OmniLeafStatus {                                                            // | || [A.3] FN_TG     ||
    if omni_scan_self_audit().is_err() { return OmniLeafStatus::Halt; }                                              // | || [A.3] TG_SA     ||
    eval_omni_scan_status(rev, true)                                                                               // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [UNIT] Section 4 - Four-Section Inline Unit Tests | Z=0 UNIT_TESTS ]-----------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Verifies multi-line `{}` balance, quoted `#` immunity, lane/modal telemetry & `0x02` commit.        | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Wing-7C `omni::scan` stays deterministic under `cargo test --lib`.                         | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]` with zero test leakage outside Block 4.                      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section `omni::scan` Unit Suite ([STD]) ]----------------------------------------------------- | || [A.4.1] SUITE   ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    /**
     * Section 1 (`Always Pass`) inline test verifying multi-line `{}` balance & lane/modal scan.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when multi-line `.omni` scans cleanly with origin, lane, and modal counts intact.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` on scanner regression.
     *
     * # Diagnostic & DAR Codes
     * Confirms clean `+1:PROCEED` scanning over structured `.omni` cells.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_omni_scan_sec1_always_pass_multiline_and_telemetry() {                                                   // | || [A.4] T1_FN     ||
        let src = "ORIGIN :: {\n  =<God>= --> [ Steward ]\n}\n{ [a] [&] [b] } [-->] [c]\n";                          // | || [A.4] T1_S      ||
        let out = scan_omni_source(src, &[]);                                                                        // | || [A.4] T1_O      ||
        assert!(out.is_clean());                                                                                     // | || [A.4] T1_A1     ||
        assert!(out.has_origin_anchor);                                                                              // | || [A.4] T1_A2     ||
        assert_eq!(out.lane_op_count, 2);                                                                            // | || [A.4] T1_A3     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test verifying shebang, borderless & unbalanced detection.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `#!`, borderless text, and mismatched `]` are all captured cleanly.
     *
     * # Panics & Invariants
     * Panics via `assert!` if any negative scanner guard leaks.
     *
     * # Diagnostic & DAR Codes
     * Exercises `0101`, `0102`, and `0103` scanner observation paths.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_omni_scan_sec2_never_fail_shebang_and_unbalanced() {                                                     // | || [A.4] T2_FN     ||
        let s1 = "#!/usr/bin/env bash\nplain_only\n";                                                                // | || [A.4] T2_S1     ||
        let o1 = scan_omni_source(s1, &[]);                                                                          // | || [A.4] T2_O1     ||
        assert!(o1.has_shebang && o1.border_count == 0 && !o1.is_clean());                                           // | || [A.4] T2_A1     ||
        let o2 = scan_omni_source("[ A --> { B ]\n", &[]);                                                           // | || [A.4] T2_O2     ||
        assert!(!o2.unbalanced_lines.is_empty());                                                                    // | || [A.4] T2_A2     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test verifying quoted `#` preservation & escaped quotes.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `#` inside strings survives stripping and triad gate returns `Proceed`.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` on comment-stripper drift.
     *
     * # Diagnostic & DAR Codes
     * Guarantees Option A `#` right-wall gutter comments never distort active code scans.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_omni_scan_sec3_invariants_quote_immunity_and_triad() {                                                   // | || [A.4] T3_FN     ||
        assert_eq!(strip_hash_comment("[ \"a\\\"#b\" ] # tail").trim(), "[ \"a\\\"#b\" ]");                          // | || [A.4] T3_A1     ||
        assert_eq!(omni_scan_triad_gate(5), OmniLeafStatus::Proceed);                                                // | || [A.4] T3_A2     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying 16B Proof Sheet, Flight Card & `0x02` commit.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `omni_scan_proof_sheet` packs `0x02` and `commit_omni_scan_baton` succeeds.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on proof or commit law regression.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x02` release without `[E-OMNI-0104 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_omni_scan_sec4_emergence_proof_sheet_and_commit() {                                                      // | || [A.4] T4_FN     ||
        let ps = omni_scan_proof_sheet();                                                                            // | || [A.4] T4_PS     ||
        let card = omni_scan_flight_card();                                                                          // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_omni_scan_ready());                                                                               // | || [A.4] T4_RD     ||
        assert_eq!(commit_omni_scan_baton(&card), Ok(OMNI_SCAN_BATON_BIT));                                          // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `OmniScanProofSheet` evaluating Sec 1..Sec 4 once (`1x`) & releasing `0x02`.        | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `omni/mod.rs` verify `omni::scan` in O(1) without cascading re-evaluations.                    | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `omni_scan_flight_card` and `is_omni_scan_ready`.                            | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `omni_scan_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `omni::scan` criteria once (`1x`) and synthesizes a 16-byte [`OmniScanProofSheet`].
 *
 * # Arguments
 * None (evaluates compiled static pins and [`omni_scan_self_audit`] in a single pass).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`OmniScanProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x02` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 104` (`[E-OMNI-0104 | Tryte5 243/0xF3 Halt]`) on failure.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn omni_scan_proof_sheet() -> OmniScanProofSheet {                                                               // | || [A.5] FN_PS     ||
    let s1: i8 = if OMNI_TYPES_SEALED == 1 && OMNI_SCAN_INTERFACE_REV == 5 { 1 } else { -2 };                        // | || [A.5] PS_S1     ||
    let s2: i8 = if omni_scan_self_audit().is_ok() { 1 } else { -2 };                                                // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 {                                                                                        // | || [A.5] PS_S3A    ||
        eval_omni_scan_status(OMNI_SCAN_INTERFACE_REV, true) as i8                                                   // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3E    ||
    let s4: i8 = if s1 == 1 && s2 == 1 && OMNI_SCAN_SEALED == 1 { s3 } else { -2 };                                  // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let validity: i8 = if s1 == 1 && s2 == 1 { 1 } else { -2 };                                                      // | || [A.5] PS_VAL    ||
    let soundness: i8 = if t4 >= 1 { 1 } else if t4 == 0 { 0 } else { -1 };                                          // | || [A.5] PS_SND    ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if s1 >= 0 { mask |= 0x0001; }                                                                                   // | || [A.5] PS_M1     ||
    if s2 >= 0 { mask |= 0x0002; }                                                                                   // | || [A.5] PS_M2     ||
    if s3 >= 0 { mask |= 0x0004; }                                                                                   // | || [A.5] PS_M3     ||
    if s4 >= 0 { mask |= 0x0008; }                                                                                   // | || [A.5] PS_M4     ||
    let esc: u16 = if t4 < 0 { 104 } else { 0 };                                                                     // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_E0     ||
        (OMNI_SCAN_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                              // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    OmniScanProofSheet {                                                                                             // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RETE   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Proves the `.omni` scanner reads lines accurately before policy grading runs.          : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs quote-safe `#` stripping, container balance checks & 16B Proof Sheet.      : || [A.6] INTERMED  ||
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
// || | - [C.1] [PLAY]    : `OMNI_SCAN_SEALED = 1` & 1x `is_omni_scan_ready()` readiness probe.                         | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] : Double-Rail CPI-SI projector (`project_omni_scan_rail`) & Tryte5 trunk mapper.              | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  : 1x `omni_scan_flight_card()` packing Block 4 A.5 Proof Sheet into 12B stack POD.            | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  : Pure `const fn` `can_commit_omni_scan` & `commit_omni_scan_baton` (`0x02`).                 | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] : Tri-Audience WHY, 4 witness states, `@closing_contract` & `@scripture_third_key`.           | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] Leaf Readiness Seal & Health Handshake | Z=0 PLAY ]---------------------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Publishes `OMNI_SCAN_SEALED = 1` and 1x Proof-bound `is_omni_scan_ready()`.                         | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Lets `omni::verify`, `tape::scan`, and `omni/mod.rs` confirm leaf `0x02` readiness in O(1).         | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `omni_scan_proof_sheet().earned_baton != 0`.                                              | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `OMNI_SCAN_SEALED` & `is_omni_scan_ready` ([MIN/REQ]) ]-------------------------------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: Leaf `0x02` Seal & Readiness Probe ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Compile-time seal pin attesting Wing-7C `omni::scan` Option A `5/5 +1:STANDARD` alignment.
 *
 * # Value & Invariants
 * Fixed to `1u8`; checked statically by `omni::verify`, `tape::scan`, and `omni/mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0104 | Tryte5 243/0xF3 Halt]`: Unset seal halts downstream compilation.
 */                                                                                                                  // | || [C.1] DOC_SL    ||
pub const OMNI_SCAN_SEALED: u8 = 1;                                                                                // ==| || [SEAL] SCAN=1   ||
/**
 * Returns `true` when `omni::scan` synthesizes a non-zero earned baton in its 16B Proof Sheet.
 *
 * # Arguments
 * None (evaluates [`omni_scan_proof_sheet`] once).
 *
 * # Returns
 * `true` on clean `+1:PROCEED` baton release, else `false`.
 *
 * # Panics & Invariants
 * Pure read-only readiness probe; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0104 | Tryte5 243/0xF3 Halt]`: Returns `false` if any self-audit check fails.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_omni_scan_ready() -> bool {                                                                                // | || [C.1] FN_RDY    ||
    omni_scan_proof_sheet().earned_baton != 0                                                                      // ==| || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail CPI-SI & Tryte5 Trunk Projectors | Z=0 PROJECT ]---------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `OmniScanFlightCard` into Double-Rail CPI-SI string & `Tryte5Trunk` sentinel.              | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps safe-stop quad-state diagnostics uniform across Wing-7C leaves.                               | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` match over `(macro_cpi, micro_si)`.                                                 | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: `project_omni_scan_rail` & `project_omni_scan_trunk` ([STD]) ]------------------------------------- | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: Double-Rail String & Tryte5 Trunk Mapping ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects an [`OmniScanFlightCard`] onto its Double-Rail CPI-SI status string.
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`OmniScanFlightCard`] to project.
 *
 * # Returns
 * Static posture string (`"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"CLEAR:ROLLBACK"`, or `"HALT:HALT"`).
 *
 * # Panics & Invariants
 * Pure `const fn` with zero allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps `[E-OMNI-0104]` halts strictly onto `"HALT:HALT"`.
 */                                                                                                                  // | || [C.2] DOC_PR    ||
#[must_use]                                                                                                          // | || [C.2] MU_PR     ||
pub const fn project_omni_scan_rail(card: &OmniScanFlightCard) -> &'static str {                                     // | || [C.2] FN_PR     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] PR_M0     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] PR_P1     ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] PR_0      ||
        (1, -1) => "CLEAR:ROLLBACK",                                                                                 // | || [C.2] PR_N1     ||
        _ => "HALT:HALT",                                                                                            // | || [C.2] PR_HL     ||
    }                                                                                                              // ==| || [C.2] PR_END    ||
}                                                                                                                    // | || [C.2] FN_PRE    ||
/**
 * Maps an [`OmniScanFlightCard`] onto its Tryte5 sentinel trunk (`Proceed/Await/Rollback/Halt`).
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`OmniScanFlightCard`] to classify.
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
pub const fn project_omni_scan_trunk(card: &OmniScanFlightCard) -> crate::error::Tryte5Trunk {                       // | || [C.2] FN_PT     ||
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
// || | DOC: WHAT - Synthesizes 12B `OmniScanFlightCard` consuming Block 4 A.5 `omni_scan_proof_sheet` once (`1x`).     | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Prevents redundant self-audit cascades by binding Block 5 directly to A.5 Proof Sheet truth.        | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reads `ps.validity` and `ps.t4_verdict` into stack-only C-ABI fields.                               | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: `omni_scan_flight_card` Proof-Bound Constructor ([MIN/REQ]) ]-------------------------------------- | || [C.3.1] CARD    ||
// || | - - [ Group C.3.1.a: `omni_scan_flight_card` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/**
 * Synthesizes a 12-byte [`OmniScanFlightCard`] bound directly to Block 4 A.5 Proof Sheet truth.
 *
 * # Arguments
 * None (consumes [`omni_scan_proof_sheet`] in a single pass).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`OmniScanFlightCard`] reflecting live leaf readiness.
 *
 * # Panics & Invariants
 * Stack-only zero-heap constructor; never panics.
 *
 * # Diagnostic & DAR Codes
 * Sets `macro_cpi = -2` whenever Proof Sheet validity fails (`E-OMNI-0104`).
 */                                                                                                                  // | || [C.3] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.3] MU_FC     ||
pub fn omni_scan_flight_card() -> OmniScanFlightCard {                                                               // | || [C.3] FN_FC     ||
    let ps = omni_scan_proof_sheet();                                                                                // | || [C.3] FC_PS     ||
    let macro_cpi: i8 = if ps.validity > 0 { 1 } else { -2 };                                                        // | || [C.3] FC_MC     ||
    OmniScanFlightCard {                                                                                             // | || [C.3] FC_R0     ||
        baton_bit: OMNI_SCAN_BATON_BIT, interface_rev: OMNI_SCAN_INTERFACE_REV,                                      // | || [C.3] FC_R1     ||
        macro_cpi, micro_si: ps.t4_verdict, types_sealed: OMNI_TYPES_SEALED, reserved: 0,                            // | || [C.3] FC_R2     ||
    }                                                                                                              // ==| || [C.3] FC_RE     ||
}                                                                                                                    // | || [C.3] FN_FCE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate (`0x02`) | Z=0 COMMIT ]------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Verifies Commit Law via `can_commit_omni_scan` & releases baton `0x02` cleanly.                     | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses forged or degraded Flight Cards fail-closed before `omni/mod.rs` accepts `0x02`.            | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` guard checking `baton_bit`, `interface_rev`, `types_sealed` & rails.                | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: `can_commit_omni_scan` & `commit_omni_scan_baton` ([MIN/REQ]) ]------------------------------------ | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: Atomic `0x02` Leaf Commit Gate ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
/**
 * Returns `true` iff `card` satisfies Commit Law for Wing-7C `omni::scan` (`0x02`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`OmniScanFlightCard`].
 *
 * # Returns
 * `true` when `baton_bit == 0x02`, `interface_rev == 5`, `types_sealed == 1`, `macro_cpi == 1`,
 * and `micro_si >= 0`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Prevents `[E-OMNI-0104]` degraded cards from committing `0x02`.
 */                                                                                                                  // | || [C.4] DOC_CC    ||
#[must_use]                                                                                                          // | || [C.4] MU_CC     ||
pub const fn can_commit_omni_scan(card: &OmniScanFlightCard) -> bool {                                               // | || [C.4] FN_CC     ||
    card.baton_bit == OMNI_SCAN_BATON_BIT                                                                            // | || [C.4] CC_1      ||
        && card.interface_rev == OMNI_SCAN_INTERFACE_REV                                                             // | || [C.4] CC_2      ||
        && card.types_sealed == 1                                                                                    // | || [C.4] CC_3      ||
        && card.macro_cpi == 1                                                                                       // | || [C.4] CC_4      ||
        && card.micro_si >= 0                                                                                      // ==| || [C.4] CC_5      ||
}                                                                                                                    // | || [C.4] FN_CCE    ||
/**
 * Atomically verifies [`can_commit_omni_scan`] before releasing leaf baton `0x02`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`OmniScanFlightCard`] seeking baton commit.
 *
 * # Returns
 * `Ok(OMNI_SCAN_BATON_BIT)` (`0x02`) on clean Commit Law pass.
 *
 * # Errors
 * Returns `Err("E-OMNI-0104")` whenever Commit Law refuses release.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0104 | Tryte5 243/0xF3 Halt]`: Returned on Commit Law refusal.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_omni_scan_baton(card: &OmniScanFlightCard) -> Result<u32, &'static str> {                        // | || [C.4] FN_CMT    ||
    if can_commit_omni_scan(card) { Ok(OMNI_SCAN_BATON_BIT) } else { Err("E-OMNI-0104") }                          // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes the `.omni` scanner cleanly so verifier & `.tape` scanner can trust it.         : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `OMNI_SCAN_SEALED`, 12B Flight Card & atomic `0x02` commit gate.       : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Wing-7C leaf port sealing `omni::scan` with V2 3rd witness.   : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=rust_closing_port | t4_state=+1:PROCEED                  : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4 | double_rail=true | proof_bound=true | commit_mode=pass_on | no_leak=true  : || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ witness_states=4 | audience=tri | schema_tier=standard | third_key=true                    : || [C.5] CONTR_3   ||
// ||   : @closing_contract+ subsections=4 | groups=4                                                                   : || [C.5] CONTR_4   ||
// ||   : - witness_proceed  (+1:PROCEED)  : `omni::scan` verified Sound; committing baton `0x02` cleanly.              : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Scanner rests calmly at equilibrium awaiting next grammar wave.            : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk `Closing <-- Audit` localizes scanner drift via DAR.          : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : ABI drift or `[E-OMNI-0104]` fault locks `0x02` promotion closed.          : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Ezekiel 46:8 (open:WEB) [C89.41[-000+]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "When the prince shall enter, he shall go in by the way of the porch of the gate, and he shall go forth     : || [C.5] 3RD_TXT   ||
// ||   :    by the way of it."                                                                                         : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
