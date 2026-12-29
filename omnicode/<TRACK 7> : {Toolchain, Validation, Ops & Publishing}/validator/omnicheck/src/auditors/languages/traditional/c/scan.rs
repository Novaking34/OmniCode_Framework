// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7B C/C++ Auditor Scan Leaf         | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/languages/traditional/c/scan.rs                                 | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.languages.traditional.c.scan                        | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.traditional.c                                      | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7B (`0x0001`) - C/C++ Comment-Safe Preprocessor, Guard & Symbol Scanner (`0x02`)    | || [M.2] LAYER     ||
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
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck` Wing 7B C/C++ Capsule)                        | || [M.4] SYSTEM    ||
// || | @role          Scan C/C++ Sources Outside Comments for Guards, Extern-C, Backslashes, Includes & Allocators     | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7B C Scan Leaf)                              | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) single-pass byte scanner over `.h`/`.c`/`.hpp`/`.cpp` with comment & string FSM             | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x02 (scan) | IDEAL=O(N) Comment-Safe Pass | MAX=Track 0 Bedrock Headers    | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: c/mod.rs | below: c/types.rs + Rungs 1..6 (`0x007F`) | out: c/verify.rs                  | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Strips `//` and `/* ... */` outside string literals so doc prose never triggers false hits.   | || [M.6] INVAR 2   ||
// || |                3. Detects Option A framed `143`-col geometry, backslash escapes, Doxygen docs & C++ linkage.    | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Ezekiel 4:11                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "Thou shalt drink also water by measure, the sixth part of an hin: from time to time shalt thou drink."     : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Ezekiel 42:18                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "He measured on the south side five hundred reeds with the measuring reed."                                 : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C84.128[00+-+]] (Ezekiel 4:11) | [C88.186[+-++-]] (Ezekiel 42:18) dual-witness coordinates    : || [Z:-1] ANCHOR   ||
// ||   : @principle     A comment-safe measuring reed inspects live C code without misreading documentation comments   : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:6cebc74df652b27db1780a7f:c92dd69eaa76d85fff6713aaa518cf001e9e45b20c63e0c5      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Reads C and C++ files line by line, ignoring plain comments so remarks like "no      : || [M.8] HUMAN     ||
// ||   :     malloc here" never trigger false alarms while real unsafe calls get caught cleanly.                       : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `scan_c_source()` producing a complete `CScanOutcome` with header   : || [M.8] INTERMED  ||
// ||   :     guard state, `extern "C"` linkage, `#include` tokens, allocator hits, backslash lines & doc signals.      : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Wing-7B C scan leaf (`0x02`) strictly downward over `c::types`        : || [M.8] ENGINE    ||
// ||   :     (`0x01`) and Rungs `1..6` (`0x007F`), feeding pure structural observations into `c::verify` (`0x04`).     : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, C/C++ scanner contract, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.     : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | C/C++ Comment-Safe Scanner Intake | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Doc | O.2 Firewall | O.3 Pins | O.4 PODs | O.5 Model | O.6 Gate                 || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & C Scan Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Wing-7B C/C++ scanner leaf (`0x02`) stripping comments & inspecting Option A docs.| || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc      : Closed `/*! ... */` docs mapping comment-safe C/C++ scanning.        | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Firewall   : Admits `c::types` (`0x01`), `common::lex`, `core`, `rules`.          | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable Leaf Pins : Rev 5, leaf baton `0x02` & canonical `C_SCAN_MODULE_ID`.             | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Leaf Flight & Proof : 12B `CScanFlightCard` & 16B `CScanProofSheet` `#[repr(C)]` PODs.     | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Multi-Line Rustdoc Header | Z=0 THRESHOLD ]-----------------------------------------------------+ || [O.1] CRATE_DOC ||
// || | DOC: WHAT - Documents Wing-7B C/C++ scanner leaf (`0x02`), comment stripping & Option A docstring heuristics.   | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps pure read-only scanning separate from `CheckReport` emission inside `c::verify`.              | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A `/*! ... */` header before `// | ||` rail (`<= 96` cols, zero rail pollution).      | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Tri-Audience Module Header & C/C++ Scanner Scope ] - - - - - - - - - - - - - - - - - - - - | || [GRP] O.1.1.a   ||
/*!
 * Wing-7B (`0x0001`) comment-safe C/C++ preprocessor, allocator, and Option A docstring scanner.
 *
 * # Diagnostic & DAR Codes
 * Produces pure [`CScanOutcome`] observations mapped by `c::verify` onto:
 * - `[E-LANG-0101 | Tryte5 244/0xF4 Rollback]`: Missing header guard or C/C++ subclass drift.
 * - `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]`: Hosted libc include or bedrock heap alloc call.
 * - `[W-LANG-0103 | Tryte5 245/0xF5 Await]`: Missing extern-C, `using namespace`, or doc drift.
 * - `[E-LANG-0104 | Tryte5 243/0xF3 Halt]`: Scanner self-audit or Proof Sheet failure.
 *
 * # For Everyday Builders & Non-Programmers
 * Reads C and C++ files while ignoring comments so remarks explaining zero-heap rules never
 * trigger false alarms while real unsafe calls get surfaced accurately.
 *
 * # For Systems Programmers & Crate Architects
 * Leaf `0x02` strictly downward over `c::types` (`0x01`) and Rungs `1..6` (`0x007F`), running
 * an explicit string/comment byte FSM with zero external parser or regex crates.
 */                                                                                                                  // | || [O.1] DOC_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward-DAG Import Firewall | Z=0 FIREWALL ]----------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits `c::types` (`0x01`), `common::lex`, `core` vault inspectors & `RuleSet`.                     | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward leaf ordering (`types 0x01 -> scan 0x02 -> verify 0x04`).                  | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports; zero imports from `c::verify` or sibling languages.                         | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Sealed Downward Imports ([MIN/REQ]) ]-------------------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Standard Path, Rung 2..4 Helpers & `c::types` ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PATH  ||
use crate::common::lex::is_multiline_doc_window_open;                                                                // | || [O.2] USE_LEX   ||
use crate::core::{inspect_framed_code_line, is_sovereign_vault_line, strip_vault_comment_prefix};                    // | || [O.2] USE_CORE  ||
use crate::rules::RuleSet;                                                                                           // | || [O.2] USE_RULE  ||
use super::types::{                                                                                                  // | || [O.2] USE_TY0   ||
    C_COHERENCE_CLASS_ROOTS, C_TYPES_SEALED, CDocIssueKind, CLeafStatus, CScanOutcome,                               // | || [O.2] USE_TY1   ||
    Tryte5Trunk, classify_c_source_flavor, is_c_any_header,                                                          // | || [O.2] USE_TY2   ||
};                                                                                                                 // ==| || [O.2] USE_TYE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Leaf Revision, Baton Bit & Identity Pins | Z=0 PINS ]----------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x02`, and canonical `C_SCAN_MODULE_ID`.                                   | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Certifies scanner leaf identity and baton bit for `c/mod.rs` 3-leaf rollup (`0x07`).                | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Pinned statically in Block 4 `A.1` calipers alongside `C_TYPES_SEALED == 1`.                        | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Immutable Revision, Leaf Baton & Module Identity ([MIN/REQ]) ]------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Rev 5, Leaf Baton 0x02 & Canonical Scan Module ID ] - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * C/C++ scanner leaf ABI revision pin (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed to `5u32`; verified statically in Block 4 `A.1` calipers.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0104 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Revision drift halts scan leaf.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const C_SCAN_INTERFACE_REV: u32 = 5;                                                                           // ==| || [PIN] REV=5     ||
/**
 * Earned intra-capsule baton bit for `traditional::c::scan` (`0x02`).
 *
 * # Value & Invariants
 * Disjoint bit `0x02` rolled by `c/mod.rs` into capsule mask `0x07`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0104 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Missing bit blocks capsule baton.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const C_SCAN_BATON_BIT: u32 = 0x02;                                                                            // ==| || [PIN] BIT=0x02  ||
/**
 * Canonical dot-separated module identity constant for `c::scan` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Published to `c/mod.rs` submodule roster and verified non-empty in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0104 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Empty ID fails leaf commit gate.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const C_SCAN_MODULE_ID: &str =                                                                                   // | || [O.3] MID_DEF   ||
    "omnicode.track7.validator.omnicheck.auditors.languages.traditional.c.scan";                                   // ==| || [PIN] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: C Scanner Flight Card & Proof Sheet POD Ontology | Z=0 ONTOLOGY ]--------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines fixed 12B `CScanFlightCard` and 16B `CScanProofSheet` `#[repr(C)]` PODs.                    | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Provides O(1) zero-heap proof telemetry consumed 1x by `c/mod.rs` capsule rollup.                   | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` layouts pinned strictly to `12` and `16` bytes in Block 4 `A.1`.                       | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Scanner Leaf 12B Flight Card & 16B Proof Sheet Records ([STD]) ]----------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: `CScanFlightCard` (12B) & `CScanProofSheet` (16B) ] - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `c::scan` leaf readiness.
 *
 * # Fields
 * - `baton_mask`: Earned leaf baton (`0x02` when ready, else `0x00`).
 * - `dar_code`: Escalation subcode (`0` clean, `104` halt).
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `leaf_index` / `reserved`: Leaf ordinal (`2`) and zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Invariants
 * `reserved == 0` enforced by Block 5 Commit Law.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0104 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Emitted on halt card projection.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct CScanFlightCard {                                                                                         // | || [O.4] FC_DEF    ||
    /**
     * Earned intra-capsule baton bitmask (`0x02` when ready, else `0x00`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub baton_mask: u32,                                                                                             // | || [POD] BATON     ||
    /**
     * DAR diagnostic subcode (`0` when clean, `104` on self-audit halt).
     */                                                                                                              // | || [O.4] FC_F2     ||
    pub dar_code: u32,                                                                                               // | || [POD] DAR       ||
    /**
     * Macro CPI- rail ground clarity (`+1` clear, `-2` trip).
     */                                                                                                              // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /**
     * Micro -SI execution verdict (`+1`, `0`, `-1`, `-2`).
     */                                                                                                              // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /**
     * Leaf ordinal inside the C capsule (`2` for `scan`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub leaf_index: u8,                                                                                              // | || [POD] LEAF      ||
    /**
     * Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized in `c::scan` Block 4.
 *
 * # Fields
 * - `earned_baton`: Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
 * - `criteria_mask`: 4-bit section pass mask (`0x000F` full pass).
 * - `escalation_code`: Zero when clean, else `104` (`E-LANG-0104`).
 * - `sec1_verify..sec4_emerge`: Section 1..4 verdicts (`+1/0/-1/-2`).
 * - `validity` / `soundness` / `t4_verdict` / `reserved`: Formal proof summary and zero pad.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `16` bytes, alignment `4`, zero hidden padding.
 *
 * # Invariants
 * Synthesized once (`1x`) in Block 4 `A.5` and rolled by `c/mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0104 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Non-zero `escalation_code = 104`.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct CScanProofSheet {                                                                                         // | || [O.4] PS_DEF    ||
    /**
     * Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Section 1..Section 4 (`0x000F` full pass).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else DAR escalation subcode `104` (`E-LANG-0104`).
     */                                                                                                              // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /**
     * Section 1 static ABI caliper verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /**
     * Section 2 runtime self-audit verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /**
     * Section 3 comment-safe scanning invariant verdict (`+1`, `0`, `-1`, or `-2`).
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
// ||   : For Everyday Builders: Prepares the comment-safe C/C++ reader so prose never trips false safety alarms.       : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Wires `c::types` (`0x01`), `common::lex`, and `core` vault inspectors strictly   : || [O.5] INTERMED  ||
// ||   :   downward so `scan_c_source()` stays pure and reusable across unit and integration tests.                    : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B C scan leaf (`0x02`) locking 12B/16B `#[repr(C)]` PODs and      : || [O.5] ENGINE    ||
// ||   :   downward `C_TYPES_SEALED == 1` interlock inside Static Hemisphere X ahead of Block 3 byte FSMs.             : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | C/C++ Comment-Safe FSM & Doc Scanner      | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Comment FSM | [B.2] Option A Docs & Subclass | [B.3] Scan Driver | [B.4] Gate || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION ]---------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Comment & Token FSM : `is_bedrock_path_with`, `extract_code_lines`, `has_call_tok`.| || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Option A & Subclass : `strip_c_framed_rail`, `scan_c_option_a_docstrings`, coher.  | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Primary Scan Driver : `scan_c_source` & `eval_c_scan_status` pure leaf output.     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate    : Pure read-only C/C++ scanning boundary + `@body_contract`.   | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Comment-Safe Byte FSM & Call Token Helpers | Z=0 LEXER ]--------------------------------------+ || [B.1] LEXER     ||
// || | DOC: WHAT - Strips `//` and `/* ... */` comments outside strings and locates exact `sym(...)` allocator calls.  | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents prose mentioning `malloc` or `<stdlib.h>` from triggering false bedrock failures.          | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Explicit single-pass byte scanner preserving 1-based line numbers without regex crates.             | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Bedrock Layer Classifier, Comment Stripper & Call Token Detector ([MIN/REQ]) ]--------------------- | || [B.1.1] FSM_FNS ||
// || | - - [ Group B.1.1.a: `is_bedrock_path_with`, `extract_code_lines` & `has_call_token` ] - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Returns `true` when `path` enters any freestanding zero-heap layer outside test exemptions.
 *
 * # Arguments
 * - `path`: Target file path whose components are matched against rule directory names.
 * - `zero_heap_layers`: Configured zero-heap directory components (e.g. `bedrock`).
 * - `test_exempt`: Configured test directory exemptions (e.g. `tests`).
 *
 * # Returns
 * `true` iff at least one zero-heap layer component appears and zero test-exempt components do.
 *
 * # Panics & Invariants
 * Never panics; compares normalized OS path components strictly by exact string equality.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]`: Activates bedrock hosted-header and heap bans.
 */                                                                                                                  // | || [B.1] DOC_BED   ||
#[must_use]                                                                                                          // | || [B.1] BED_MU    ||
pub fn is_bedrock_path_with(                                                                                         // | || [B.1] FN_BED    ||
    path: &Path, zero_heap_layers: &[String], test_exempt: &[String],                                                // | || [B.1] BED_A1    ||
) -> bool {                                                                                                          // | || [B.1] BED_SIG   ||
    let mut saw_zero_heap = false;                                                                                   // | || [B.1] BED_ZH    ||
    let mut saw_exempt = false;                                                                                      // | || [B.1] BED_EX    ||
    for comp in path.components() {                                                                                  // | || [B.1] BED_FOR   ||
        let s = comp.as_os_str().to_string_lossy();                                                                  // | || [B.1] BED_STR   ||
        if zero_heap_layers.iter().any(|l| l == s.as_ref()) { saw_zero_heap = true; }                                // | || [B.1] BED_M1    ||
        if test_exempt.iter().any(|t| t == s.as_ref()) { saw_exempt = true; }                                        // | || [B.1] BED_M2    ||
    }                                                                                                                // | || [B.1] BED_ENDF  ||
    saw_zero_heap && !saw_exempt                                                                                   // ==| || [B.1] BED_RET   ||
}                                                                                                                    // | || [B.1] FN_BEDE   ||
/**
 * Extracts non-comment C/C++ code slices per 1-based line without collapsing line numbers.
 *
 * # Arguments
 * - `text`: Full UTF-8 C or C++ source buffer to scan byte by byte.
 *
 * # Returns
 * `Vec<(usize, String)>` pairing each 1-based line number with its active non-comment code text.
 *
 * # Panics & Invariants
 * Never panics; respects string quotes and backslash escapes so comment markers inside strings
 * remain active code while `//` and block comments are stripped cleanly.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0101 | Tryte5 244/0xF4 Rollback]`: Feeds accurate include-guard observation.
 * - `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]`: Feeds comment-immune include and alloc scans.
 */                                                                                                                  // | || [B.1] DOC_ECL   ||
#[must_use]                                                                                                          // | || [B.1] ECL_MU    ||
pub fn extract_code_lines(text: &str) -> Vec<(usize, String)> {                                                      // | || [B.1] FN_ECL    ||
    let bytes = text.as_bytes();                                                                                     // | || [B.1] ECL_BY    ||
    let mut out = Vec::new();                                                                                        // | || [B.1] ECL_OUT   ||
    let mut current = String::new();                                                                                 // | || [B.1] ECL_CUR   ||
    let mut line_no = 1usize;                                                                                        // | || [B.1] ECL_LN    ||
    let mut in_block_comment = false;                                                                                // | || [B.1] ECL_BC    ||
    let mut in_line_comment = false;                                                                                 // | || [B.1] ECL_LC    ||
    let mut in_string = false;                                                                                       // | || [B.1] ECL_ST    ||
    let mut i = 0usize;                                                                                              // | || [B.1] ECL_I     ||
    while i < bytes.len() {                                                                                          // | || [B.1] ECL_WH    ||
        let b = bytes[i];                                                                                            // | || [B.1] ECL_B     ||
        if b == b'\n' {                                                                                              // | || [B.1] ECL_NL    ||
            out.push((line_no, std::mem::take(&mut current)));                                                       // | || [B.1] ECL_PSH   ||
            line_no += 1;                                                                                            // | || [B.1] ECL_INC   ||
            in_line_comment = false;                                                                                 // | || [B.1] ECL_RLC   ||
            in_string = false;                                                                                       // | || [B.1] ECL_RST   ||
            i += 1;                                                                                                  // | || [B.1] ECL_IN1   ||
            continue;                                                                                                // | || [B.1] ECL_CT1   ||
        }                                                                                                            // | || [B.1] ECL_ENL   ||
        if in_line_comment { i += 1; continue; }                                                                     // | || [B.1] ECL_SLC   ||
        if in_block_comment {                                                                                        // | || [B.1] ECL_SBC   ||
            if b == b'*' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {                                            // | || [B.1] ECL_EBC   ||
                in_block_comment = false;                                                                            // | || [B.1] ECL_FBC   ||
                i += 2;                                                                                              // | || [B.1] ECL_I2    ||
            } else { i += 1; }                                                                                       // | || [B.1] ECL_I1    ||
            continue;                                                                                                // | || [B.1] ECL_CT2   ||
        }                                                                                                            // | || [B.1] ECL_EBCE  ||
        if !in_string && b == b'/' && i + 1 < bytes.len() {                                                          // | || [B.1] ECL_CM0   ||
            if bytes[i + 1] == b'/' { in_line_comment = true; i += 2; continue; }                                    // | || [B.1] ECL_CM1   ||
            if bytes[i + 1] == b'*' { in_block_comment = true; i += 2; continue; }                                   // | || [B.1] ECL_CM2   ||
        }                                                                                                            // | || [B.1] ECL_CME   ||
        if b == b'"' && !(i > 0 && bytes[i - 1] == b'\\') { in_string = !in_string; }                                // | || [B.1] ECL_QT    ||
        current.push(b as char);                                                                                     // | || [B.1] ECL_APP   ||
        i += 1;                                                                                                      // | || [B.1] ECL_INC2  ||
    }                                                                                                                // | || [B.1] ECL_EWH   ||
    if !current.is_empty() || out.is_empty() { out.push((line_no, current)); }                                       // | || [B.1] ECL_LAST  ||
    out                                                                                                            // ==| || [B.1] ECL_RET   ||
}                                                                                                                    // | || [B.1] FN_ECLE   ||
/**
 * Detects an exact identifier `sym(...)` call token on an active C/C++ code line.
 *
 * # Arguments
 * - `code`: Comment-stripped active C/C++ line slice.
 * - `sym`: Allocator or function identifier to search for (e.g. `malloc`, `free`).
 *
 * # Returns
 * `true` when `sym` is bounded on the left by a non-identifier byte and followed by `(`.
 *
 * # Panics & Invariants
 * Never panics; handles empty `sym` safely by returning `false`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]`: Flags `ALLOC_ZERO_HEAP` calls in bedrock C.
 */                                                                                                                  // | || [B.1] DOC_HCT   ||
#[must_use]                                                                                                          // | || [B.1] HCT_MU    ||
pub fn has_call_token(code: &str, sym: &str) -> bool {                                                               // | || [B.1] FN_HCT    ||
    if sym.is_empty() { return false; }                                                                              // | || [B.1] HCT_EMP   ||
    let bytes = code.as_bytes();                                                                                     // | || [B.1] HCT_BY    ||
    let mut offset = 0usize;                                                                                         // | || [B.1] HCT_OFF   ||
    while let Some(pos) = code[offset..].find(sym) {                                                                 // | || [B.1] HCT_WH    ||
        let start = offset + pos;                                                                                    // | || [B.1] HCT_ST    ||
        let end = start + sym.len();                                                                                 // | || [B.1] HCT_EN    ||
        let left_ok = start == 0                                                                                     // | || [B.1] HCT_L0    ||
            || !(bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'_');                              // | || [B.1] HCT_L1    ||
        if left_ok && code[end..].trim_start().starts_with('(') { return true; }                                     // | || [B.1] HCT_HIT   ||
        offset = end;                                                                                                // | || [B.1] HCT_ADV   ||
    }                                                                                                                // | || [B.1] HCT_EWH   ||
    false                                                                                                          // ==| || [B.1] HCT_RET   ||
}                                                                                                                    // | || [B.1] FN_HCTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Option A Rail Stripper, Docstring & Subclass Scanners | Z=0 OPTION_A ]----------------------+ || [B.2] OPTION_A  ||
// || | DOC: WHAT - Inspects Option A framed C/C++ docstrings and cross-block dotted subclass coherence.                | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Catches rail-polluted `///`, detached macro docs, missing AST docs & subclass drift cleanly.        | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Pure read-only scanners returning typed `CDocIssueKind` lists and optional mismatch tuples.         | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Framed Rail Stripper, Option A Docstring Scan & Cross-Block Coherence ([MIN/REQ]) ]---------------- | || [B.2.1] OA_FNS  ||
// || | - - [ Group B.2.1.a: `strip_c_framed_rail`, `scan_c_option_a_docstrings` & Subclass Scan ] - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Strips trailing Option A framed C/C++ right-hand rail delimiters from a single line.
 *
 * # Arguments
 * - `line`: Raw single source line potentially ending in an Option A framed rail.
 *
 * # Returns
 * `Some(left_lane)` before the rail delimiter when present, else `None`.
 *
 * # Panics & Invariants
 * Pure slice split with zero heap allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[W-LANG-0103 | Tryte5 245/0xF5 Await]`: Isolates code lane for docstring rail inspection.
 */                                                                                                                  // | || [B.2] DOC_SFR   ||
#[must_use]                                                                                                          // | || [B.2] SFR_MU    ||
pub fn strip_c_framed_rail(line: &str) -> Option<&str> {                                                             // | || [B.2] FN_SFR    ||
    line.split_once("// ==| ||")                                                                                     // | || [B.2] SFR_1     ||
        .or_else(|| line.split_once("// =| ||"))                                                                     // | || [B.2] SFR_2     ||
        .or_else(|| line.split_once("// | ||"))                                                                      // | || [B.2] SFR_3     ||
        .map(|(left, _)| left)                                                                                     // ==| || [B.2] SFR_RET   ||
}                                                                                                                    // | || [B.2] FN_SFRE   ||
/**
 * Scans Option A (`143`-col) C/C++ text for docstring hygiene hazards and missing AST docs.
 *
 * # Arguments
 * - `text`: Full UTF-8 C or C++ file text.
 * - `rules`: Active [`RuleSet`] supplying `vault_cols`, `c_forbid_framed_line_doc` & AST markers.
 *
 * # Returns
 * Tuple `(issues, missing_ast_doc)` where `issues` holds `(line_no, CDocIssueKind)` pairs and
 * `missing_ast_doc` is `true` iff substantive declarations exist with zero AST doc markers.
 *
 * # Panics & Invariants
 * Returns `(Vec::new(), false)` immediately when no Option A Sovereign Vault hull is present.
 *
 * # Diagnostic & DAR Codes
 * - `[W-LANG-0103 | Tryte5 245/0xF5 Await]`: Every returned issue maps to `DIAG_LANG_C_DOCSTRING`.
 */                                                                                                                  // | || [B.2] DOC_SOA   ||
#[must_use]                                                                                                          // | || [B.2] SOA_MU    ||
pub fn scan_c_option_a_docstrings(                                                                                   // | || [B.2] FN_SOA    ||
    text: &str, rules: &RuleSet,                                                                                     // | || [B.2] FN_SOAA   ||
) -> (Vec<(usize, CDocIssueKind)>, bool) {                                                                           // | || [B.2] FN_SOAR   ||
    let has_hull = text.lines().any(|l| {                                                                            // | || [B.2] SOA_H0    ||
        is_sovereign_vault_line(l, rules.vault_cols)                                                                 // | || [B.2] SOA_H1    ||
            && strip_vault_comment_prefix(l).starts_with("+===")                                                     // | || [B.2] SOA_H2    ||
    });                                                                                                              // | || [B.2] SOA_HE    ||
    if !has_hull { return (Vec::new(), false); }                                                                     // | || [B.2] SOA_NH    ||
    let lines: Vec<&str> = text.lines().collect();                                                                   // | || [B.2] SOA_LN    ||
    let mut issues = Vec::new();                                                                                     // | || [B.2] SOA_IS    ||
    let mut prev_framed_javadoc = false;                                                                             // | || [B.2] SOA_PJ    ||
    let mut in_multiline_doc = false;                                                                                // | || [B.2] SOA_ML    ||
    let mut multiline_is_file_doc = false;                                                                           // | || [B.2] SOA_FD    ||
    for (idx, &raw) in lines.iter().enumerate() {                                                                    // | || [B.2] SOA_FOR   ||
        let line_no = idx + 1;                                                                                       // | || [B.2] SOA_LNO   ||
        if !in_multiline_doc && is_multiline_doc_window_open(raw) {                                                  // | || [B.2] SOA_MO0   ||
            if prev_framed_javadoc {                                                                                 // | || [B.2] SOA_MO1   ||
                issues.push((line_no, CDocIssueKind::ConsecutiveMultiJavadoc));                                      // | || [B.2] SOA_MO2   ||
            }                                                                                                        // | || [B.2] SOA_MO3   ||
            in_multiline_doc = true;                                                                                 // | || [B.2] SOA_MO4   ||
            multiline_is_file_doc = raw.contains("@file") || raw.contains("@defgroup");                              // | || [B.2] SOA_MO5   ||
            prev_framed_javadoc = false;                                                                             // | || [B.2] SOA_MO6   ||
            continue;                                                                                                // | || [B.2] SOA_MO7   ||
        }                                                                                                            // | || [B.2] SOA_MOE   ||
        if in_multiline_doc {                                                                                        // | || [B.2] SOA_IM0   ||
            if raw.contains("@file") || raw.contains("@defgroup") { multiline_is_file_doc = true; }                  // | || [B.2] SOA_IM1   ||
            if raw.contains("*/") {                                                                                  // | || [B.2] SOA_IM2   ||
                in_multiline_doc = false;                                                                            // | || [B.2] SOA_IM3   ||
                if !multiline_is_file_doc                                                                            // | || [B.2] SOA_IM4   ||
                    && let (Some(&next1), Some(&next2)) = (lines.get(idx + 1), lines.get(idx + 2))                   // | || [B.2] SOA_IM5   ||
                {                                                                                                    // | || [B.2] SOA_IM6   ||
                    let n1 = strip_c_framed_rail(next1).unwrap_or(next1).trim();                                     // | || [B.2] SOA_IM7   ||
                    let n2 = strip_c_framed_rail(next2).unwrap_or(next2).trim();                                     // | || [B.2] SOA_IM8   ||
                    if n1.starts_with("#ifndef ") && n2.starts_with("#define ") {                                    // | || [B.2] SOA_IM9   ||
                        issues.push((line_no, CDocIssueKind::DetachedMacroDoc));                                     // | || [B.2] SOA_IMA   ||
                    }                                                                                                // | || [B.2] SOA_IMB   ||
                }                                                                                                    // | || [B.2] SOA_IMC   ||
                prev_framed_javadoc = true;                                                                          // | || [B.2] SOA_IMD   ||
            }                                                                                                        // | || [B.2] SOA_IM2E  ||
            continue;                                                                                                // | || [B.2] SOA_IMCT  ||
        }                                                                                                            // | || [B.2] SOA_IME   ||
        if inspect_framed_code_line(raw, rules.vault_cols).is_none() {                                               // | || [B.2] SOA_FR0   ||
            prev_framed_javadoc = false;                                                                             // | || [B.2] SOA_FR1   ||
            continue;                                                                                                // | || [B.2] SOA_FR2   ||
        }                                                                                                            // | || [B.2] SOA_FRE   ||
        let Some(left) = strip_c_framed_rail(raw) else { prev_framed_javadoc = false; continue; };                   // | || [B.2] SOA_LFT   ||
        let code_lane = left.trim();                                                                                 // | || [B.2] SOA_CL    ||
        if rules.c_forbid_framed_line_doc                                                                            // | || [B.2] SOA_FL0   ||
            && (code_lane.starts_with("///") || code_lane.starts_with("//!"))                                        // | || [B.2] SOA_FL1   ||
        {                                                                                                            // | || [B.2] SOA_FL2   ||
            issues.push((line_no, CDocIssueKind::FramedLineDoc));                                                    // | || [B.2] SOA_FL3   ||
            prev_framed_javadoc = false;                                                                             // | || [B.2] SOA_FL4   ||
            continue;                                                                                                // | || [B.2] SOA_FL5   ||
        }                                                                                                            // | || [B.2] SOA_FLE   ||
        let is_leading_javadoc = code_lane.starts_with("/**")                                                        // | || [B.2] SOA_LJ0   ||
            && !code_lane.starts_with("/**<") && code_lane.ends_with("*/");                                          // | || [B.2] SOA_LJ1   ||
        if is_leading_javadoc {                                                                                      // | || [B.2] SOA_SJ0   ||
            if prev_framed_javadoc {                                                                                 // | || [B.2] SOA_SJ1   ||
                issues.push((line_no, CDocIssueKind::ConsecutiveSingleJavadoc));                                     // | || [B.2] SOA_SJ2   ||
            }                                                                                                        // | || [B.2] SOA_SJ3   ||
            if !code_lane.contains("@file") && !code_lane.contains("@defgroup")                                      // | || [B.2] SOA_SJ4   ||
                && let (Some(&next1), Some(&next2)) = (lines.get(idx + 1), lines.get(idx + 2))                       // | || [B.2] SOA_SJ5   ||
            {                                                                                                        // | || [B.2] SOA_SJ6   ||
                let n1 = strip_c_framed_rail(next1).unwrap_or(next1).trim();                                         // | || [B.2] SOA_SJ7   ||
                let n2 = strip_c_framed_rail(next2).unwrap_or(next2).trim();                                         // | || [B.2] SOA_SJ8   ||
                if n1.starts_with("#ifndef ") && n2.starts_with("#define ") {                                        // | || [B.2] SOA_SJ9   ||
                    issues.push((line_no, CDocIssueKind::DetachedMacroDoc));                                         // | || [B.2] SOA_SJA   ||
                }                                                                                                    // | || [B.2] SOA_SJB   ||
            }                                                                                                        // | || [B.2] SOA_SJC   ||
            prev_framed_javadoc = true;                                                                              // | || [B.2] SOA_SJD   ||
        } else {                                                                                                     // | || [B.2] SOA_SJE   ||
            prev_framed_javadoc = false;                                                                             // | || [B.2] SOA_SJF   ||
        }                                                                                                            // | || [B.2] SOA_SJG   ||
    }                                                                                                                // | || [B.2] SOA_EFOR  ||
    let has_substantive = extract_code_lines(text).into_iter().any(|(_, code)| {                                     // | || [B.2] SOA_SB0   ||
        let t = code.trim();                                                                                         // | || [B.2] SOA_SB1   ||
        !t.is_empty() && !t.starts_with("#ifndef") && !t.starts_with("#ifdef")                                       // | || [B.2] SOA_SB2   ||
            && !t.starts_with("#endif") && !t.starts_with("#else") && !t.starts_with("#elif")                        // | || [B.2] SOA_SB3   ||
            && !t.starts_with("#include") && !t.starts_with("#pragma")                                               // | || [B.2] SOA_SB4   ||
            && !t.starts_with("extern \"C\"") && t != "{" && t != "}"                                                // | || [B.2] SOA_SB5   ||
    });                                                                                                              // | || [B.2] SOA_SBE   ||
    let has_ast_doc = rules.c_ast_doc_markers.iter().any(|m| text.contains(m.as_str()));                             // | || [B.2] SOA_AST   ||
    (issues, has_substantive && !has_ast_doc)                                                                      // ==| || [B.2] SOA_RET   ||
}                                                                                                                    // | || [B.2] FN_SOAE   ||
/**
 * Detects cross-block C/C++ dotted subclass mismatches across Blocks `1..5` contract lines.
 *
 * # Arguments
 * - `text`: Full UTF-8 C or C++ file contents.
 *
 * # Returns
 * `Some((first_blk, first_sub, blk, sub))` on the first mismatching block subclass, else `None`.
 *
 * # Panics & Invariants
 * Matches roots strictly against [`C_COHERENCE_CLASS_ROOTS`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0101 | Tryte5 244/0xF4 Rollback]`: Emitted by `c::verify` when `Some(...)`.
 */                                                                                                                  // | || [B.2] DOC_SUB   ||
#[must_use]                                                                                                          // | || [B.2] SUB_MU    ||
pub fn scan_c_cross_block_subclass_mismatch(text: &str) -> Option<(u8, String, u8, String)> {                        // | || [B.2] FN_SUB    ||
    let mut observed: Vec<(u8, String)> = Vec::new();                                                                // | || [B.2] SUB_OBS   ||
    for line in text.lines() {                                                                                       // | || [B.2] SUB_FOR   ||
        let blk = if line.contains("@metadata_contract") { 1 }                                                       // | || [B.2] SUB_B1    ||
            else if line.contains("@intake_posture") { 2 }                                                           // | || [B.2] SUB_B2    ||
            else if line.contains("@body_contract") { 3 }                                                            // | || [B.2] SUB_B3    ||
            else if line.contains("@audit_contract") { 4 }                                                           // | || [B.2] SUB_B4    ||
            else if line.contains("@closing_contract") { 5 }                                                         // | || [B.2] SUB_B5    ||
            else { continue };                                                                                       // | || [B.2] SUB_SKP   ||
        let payload = line.split(": ||").next().unwrap_or(line);                                                     // | || [B.2] SUB_PAY   ||
        for tok in payload.split(|c: char| c.is_whitespace() || c == '|' || c == ':') {                              // | || [B.2] SUB_TOK   ||
            let Some((k, v)) = tok.split_once('=') else { continue; };                                               // | || [B.2] SUB_KV    ||
            if k != "class" && !(blk == 1 && k == "archetype") { continue; }                                         // | || [B.2] SUB_KEY   ||
            let Some((root, sub)) = v.split_once('.') else { continue; };                                            // | || [B.2] SUB_DOT   ||
            if C_COHERENCE_CLASS_ROOTS.contains(&root) && !sub.is_empty() {                                          // | || [B.2] SUB_CHK   ||
                observed.push((blk, sub.to_string()));                                                               // | || [B.2] SUB_PSH   ||
            }                                                                                                        // | || [B.2] SUB_CHKE  ||
        }                                                                                                            // | || [B.2] SUB_ETOK  ||
    }                                                                                                                // | || [B.2] SUB_EFOR  ||
    if let Some((first_blk, first_sub)) = observed.first() {                                                         // | || [B.2] SUB_CMP0  ||
        for (blk, sub) in observed.iter().skip(1) {                                                                  // | || [B.2] SUB_CMP1  ||
            if sub != first_sub {                                                                                    // | || [B.2] SUB_CMP2  ||
                return Some((*first_blk, first_sub.clone(), *blk, sub.clone()));                                     // | || [B.2] SUB_HIT   ||
            }                                                                                                        // | || [B.2] SUB_CMP3  ||
        }                                                                                                            // | || [B.2] SUB_CMP4  ||
    }                                                                                                                // | || [B.2] SUB_CMPE  ||
    None                                                                                                           // ==| || [B.2] SUB_RET   ||
}                                                                                                                    // | || [B.2] FN_SUBE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Primary C/C++ Source Scanner & Status Gate | Z=0 DRIVER ]-------------------------------------+ || [B.3] DRIVER    ||
// || | DOC: WHAT - Runs all pure C/C++ observations into `CScanOutcome` and evaluates `c::scan` leaf status.           | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Concentrates observation inside `c::scan` so `c::verify` remains a pure policy-to-DAR mapper.       | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Single-pass active-code loop + Option A docstring scan + cross-block coherence pass.                | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `scan_c_source` Driver & Pure Leaf Status Evaluator ([STD]) ]-------------------------------------- | || [B.3.1] DRV_FNS ||
// || | - - [ Group B.3.1.a: `scan_c_source` & `eval_c_scan_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - | || [GRP] B.3.1.a   ||
/**
 * Performs a complete comment-safe read-only scan of C/C++ source text into [`CScanOutcome`].
 *
 * # Arguments
 * - `path`: Target file path used for flavor classification and zero-heap layer detection.
 * - `text`: Full UTF-8 source buffer already verified for ASCII/encoding hygiene.
 * - `rules`: Active [`RuleSet`] supplying zero-heap layers, forbidden symbols & doc markers.
 *
 * # Returns
 * Populated [`CScanOutcome`] ready for policy grading inside `c::verify`.
 *
 * # Panics & Invariants
 * Read-only pass with zero mutation of external state or `CheckReport`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Findings map to `[E-LANG-0101]`, `[E-LANG-0102]`, and `[W-LANG-0103]` in `c::verify`.
 */                                                                                                                  // | || [B.3] DOC_SCS   ||
#[must_use]                                                                                                          // | || [B.3] SCS_MU    ||
pub fn scan_c_source(path: &Path, text: &str, rules: &RuleSet) -> CScanOutcome {                                     // | || [B.3] FN_SCS    ||
    let flavor = classify_c_source_flavor(path);                                                                     // | || [B.3] SCS_FLV   ||
    let any_hdr = is_c_any_header(flavor);                                                                           // | || [B.3] SCS_HDR   ||
    let is_bedrock = is_bedrock_path_with(path, &rules.zero_heap_layers, &rules.test_exempt_dirs);                   // | || [B.3] SCS_BED   ||
    let has_docs = rules.c_doc_markers.iter().any(|m| text.contains(m.as_str()));                                    // | || [B.3] SCS_DOC   ||
    let has_vault_hull = text.lines().any(|l| {                                                                      // | || [B.3] SCS_VH0   ||
        is_sovereign_vault_line(l, rules.vault_cols)                                                                 // | || [B.3] SCS_VH1   ||
            && strip_vault_comment_prefix(l).starts_with("+===")                                                     // | || [B.3] SCS_VH2   ||
    });                                                                                                              // | || [B.3] SCS_VHE   ||
    let mut saw_ifndef = false;                                                                                      // | || [B.3] SCS_IFN   ||
    let mut saw_define = false;                                                                                      // | || [B.3] SCS_DEF   ||
    let mut saw_pragma_once = false;                                                                                 // | || [B.3] SCS_PRG   ||
    let mut saw_cpp_guard = false;                                                                                   // | || [B.3] SCS_CPP   ||
    let mut using_ns_line = None;                                                                                    // | || [B.3] SCS_UNS   ||
    let mut forbidden_includes = Vec::new();                                                                         // | || [B.3] SCS_FINC  ||
    let mut forbidden_allocs = Vec::new();                                                                           // | || [B.3] SCS_FALC  ||
    for (line_no, code) in extract_code_lines(text) {                                                                // | || [B.3] SCS_FOR   ||
        let trimmed = code.trim();                                                                                   // | || [B.3] SCS_TRM   ||
        if trimmed.is_empty() { continue; }                                                                          // | || [B.3] SCS_EMP   ||
        if trimmed.starts_with("#ifndef ") { saw_ifndef = true; }                                                    // | || [B.3] SCS_G1    ||
        else if trimmed.starts_with("#define ") { saw_define = true; }                                               // | || [B.3] SCS_G2    ||
        else if trimmed == "#pragma once" { saw_pragma_once = true; }                                                // | || [B.3] SCS_G3    ||
        if trimmed.contains("__cplusplus") { saw_cpp_guard = true; }                                                 // | || [B.3] SCS_G4    ||
        if any_hdr && using_ns_line.is_none() && trimmed.starts_with("using namespace ") {                           // | || [B.3] SCS_U0    ||
            using_ns_line = Some(line_no);                                                                           // | || [B.3] SCS_U1    ||
        }                                                                                                            // | || [B.3] SCS_UE    ||
        if is_bedrock {                                                                                              // | || [B.3] SCS_BD0   ||
            if trimmed.starts_with("#include") {                                                                     // | || [B.3] SCS_IN0   ||
                for forbidden in &rules.forbidden_includes {                                                         // | || [B.3] SCS_IN1   ||
                    if trimmed.contains(forbidden.as_str()) {                                                        // | || [B.3] SCS_IN2   ||
                        forbidden_includes.push((line_no, forbidden.clone()));                                       // | || [B.3] SCS_IN3   ||
                    }                                                                                                // | || [B.3] SCS_IN4   ||
                }                                                                                                    // | || [B.3] SCS_IN5   ||
            }                                                                                                        // | || [B.3] SCS_INE   ||
            for alloc in &rules.forbidden_allocs {                                                                   // | || [B.3] SCS_AL0   ||
                if has_call_token(trimmed, alloc) {                                                                  // | || [B.3] SCS_AL1   ||
                    forbidden_allocs.push((line_no, alloc.clone()));                                                 // | || [B.3] SCS_AL2   ||
                }                                                                                                    // | || [B.3] SCS_AL3   ||
            }                                                                                                        // | || [B.3] SCS_ALE   ||
        }                                                                                                            // | || [B.3] SCS_BDE   ||
    }                                                                                                                // | || [B.3] SCS_EFOR  ||
    let (option_a_doc_issues, missing_option_a_ast_doc) = scan_c_option_a_docstrings(text, rules);                   // | || [B.3] SCS_OA    ||
    let subclass_mismatch = scan_c_cross_block_subclass_mismatch(text);                                              // | || [B.3] SCS_SUB   ||
    CScanOutcome {                                                                                                   // | || [B.3] SCS_OUT0  ||
        flavor, is_bedrock, has_docs, has_vault_hull, saw_ifndef, saw_define, saw_pragma_once,                       // | || [B.3] SCS_OUT1  ||
        saw_cpp_guard, using_ns_line, forbidden_includes, forbidden_allocs, option_a_doc_issues,                     // | || [B.3] SCS_OUT2  ||
        missing_option_a_ast_doc, subclass_mismatch,                                                                 // | || [B.3] SCS_OUT3  ||
    }                                                                                                              // ==| || [B.3] SCS_RET   ||
}                                                                                                                    // | || [B.3] FN_SCSE   ||
/**
 * Evaluates [`CLeafStatus`] for `c::scan` from ABI revision and scanner self-check state.
 *
 * # Arguments
 * - `rev`: Observed leaf interface revision (expected `C_SCAN_INTERFACE_REV == 5`).
 * - `ready`: `true` when downward `C_TYPES_SEALED` and scanner probes hold cleanly.
 *
 * # Returns
 * [`CLeafStatus::Halt`] on revision mismatch, [`CLeafStatus::Proceed`] when ready, else `Rollback`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics and performs zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0104 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Returned on revision drift.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] EV_MU     ||
pub const fn eval_c_scan_status(rev: u32, ready: bool) -> CLeafStatus {                                              // | || [B.3] FN_EV     ||
    if rev != C_SCAN_INTERFACE_REV { return CLeafStatus::Halt; }                                                     // | || [B.3] EV_HALT   ||
    if ready { CLeafStatus::Proceed } else { CLeafStatus::Rollback }                                               // ==| || [B.3] EV_RET    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Reads C and C++ code accurately without confusing documentation comments for calls.    : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Exposes `extract_code_lines`, `scan_c_option_a_docstrings`, and `scan_c_source`  : || [B.4] INTERMED  ||
// ||   :   with zero `CheckReport` side effects so scanners remain unit-testable in isolation.                         : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B C scan leaf (`0x02`) strictly downward over `c::types` (`0x01`) : || [B.4] ENGINE    ||
// ||   :   and Rungs `1..6` (`0x007F`), delivering typed `CScanOutcome` observations to `c::verify` (`0x04`).          : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true | zero_unsafe=true : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | C Scan 4x4 Bench        | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & C Scan 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]----------------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.lib : Wing-7B C/C++ scan leaf (`0x02`) 4x4 proof bench, ABI calipers & DAR map.            | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 compile-time calipers locking `C_TYPES_SEALED`, Rev 5, `0x02` & PODs.      | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `c_scan_self_audit` verifying comment immunity, call tokens & guard scans.   | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `c_scan_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP`.                | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section inline `#[cfg(test)]` suite verifying byte FSM & Proof Sheet.      | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `c_scan_proof_sheet` (16B POD, 1x eval -> `0x02`).                | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`AUDIT --> CLOSING`).                  | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED (0x02) | 0:AWAIT (Standby) | -1:ROLLBACK (FSM fault) | NULL:HALT (E-LANG-0104).        | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (6 Compile-Time ABI Calipers) | Z=0 CALIBERS ]------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks `C_TYPES_SEALED == 1`, Rev 5, baton `0x02`, non-empty module ID & exact 12B/16B PODs.         | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero-cost compile-time calipers interlock `c::scan` downward on `c::types` (`0x01`).                | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Six `const _: () = assert!(...)` assertions verified on every build.                                | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Interlock, Baton Bit & C-ABI Layout Assertions ([MIN/REQ]) ]-------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Zero-Cost Compile-Time C Scan Calipers ] - - - - - - - - - - - - - - - - - - - - - - - | || [GRP] A.1.1.a   ||
const _: () = assert!(C_TYPES_SEALED == 1);                                                                        // ==| || [A.1] TY_PIN    ||
const _: () = assert!(C_SCAN_INTERFACE_REV == 5 && C_SCAN_BATON_BIT == 0x02);                                      // ==| || [A.1] REV_PIN   ||
const _: () = assert!(!C_SCAN_MODULE_ID.is_empty());                                                               // ==| || [A.1] MID_PIN   ||
const _: () = assert!(core::mem::size_of::<CDocIssueKind>() == 1);                                                 // ==| || [A.1] DIK_PIN   ||
const _: () = assert!(core::mem::size_of::<CScanFlightCard>() == 12);                                              // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<CScanProofSheet>() == 16);                                              // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Comment-Safe FSM Self-Audit) | Z=0 RUNTIME PROBE ]------------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Probes comment stripping, allocator call matching, and `scan_c_source` observation accuracy.        | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees comment prose never triggers false bedrock faults while real `malloc()` is detected.     | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure in-memory fixture probes returning `Err("[E-LANG-0104] ...")` on any scanner drift.            | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive C Scan Self-Audit ([MIN/REQ]) ]---------------------------------------------------- | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: `c_scan_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Executes a non-destructive self-audit verifying C/C++ comment stripping and scan accuracy.
 *
 * # Arguments
 * None (runs pure in-memory comment-immunity and bedrock allocation scan probes).
 *
 * # Returns
 * `Ok(())` when comment prose stays immune and live bedrock `malloc()` / `<stdlib.h>` hit.
 *
 * # Errors
 * Returns `Err("[E-LANG-0104] ...")` if comment stripping or call-token matching drifts.
 *
 * # Panics & Invariants
 * Pure in-memory probe with zero filesystem access; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0104 | Tryte5 243/0xF3 Halt | NULL:HALT]` (`DIAG_LANG_C_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn c_scan_self_audit() -> Result<(), &'static str> {                                                             // | || [A.2] FN_SA     ||
    let rules = RuleSet::builtin_rev5();                                                                             // | || [A.2] SA_RL     ||
    let clean = "/* Zero malloc(8) or <stdlib.h> here. */\nint ok(void) { return 0; }\n";                            // | || [A.2] SA_CLN    ||
    let out_ok = scan_c_source(Path::new("bedrock/ok.c"), clean, &rules);                                            // | || [A.2] SA_O1     ||
    let leak = "#include <stdlib.h>\nvoid *p = malloc(16);\n";                                                       // | || [A.2] SA_LEAK   ||
    let out_bad = scan_c_source(Path::new("bedrock/bad.c"), leak, &rules);                                           // | || [A.2] SA_O2     ||
    if !out_ok.is_bedrock || !out_ok.forbidden_includes.is_empty()                                                   // | || [A.2] SA_C1A    ||
        || !out_ok.forbidden_allocs.is_empty()                                                                       // | || [A.2] SA_C1B    ||
        || out_bad.forbidden_includes.len() != 1 || out_bad.forbidden_allocs.len() != 1                              // | || [A.2] SA_C2     ||
        || has_call_token("my_malloc(8)", "malloc") || !has_call_token("malloc(8)", "malloc")                        // | || [A.2] SA_C3     ||
    {                                                                                                                // | || [A.2] SA_ERR0   ||
        return Err("[E-LANG-0104] c::scan self-audit failed: comment/token scanner drifted");                        // | || [A.2] SA_ERR1   ||
    }                                                                                                                // | || [A.2] SA_ERRE   ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Signal Triad Gate & DAR Map | AUDIT --> CLOSING ]-----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `c_scan_triad_gate` over revision caliper and publishes 4-Signal Quad + O(1) `DAR_MAP`.        | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) whenever scanner self-audit breaks before releasing `c::scan` baton `0x02`.   | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `c_scan_self_audit()` and `eval_c_scan_status(rev, ok)` cleanly.                           | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `c_scan_triad_gate` & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the live Signal Triad gate for `c::scan` against ABI revision `rev`.
 *
 * # Arguments
 * - `rev`: Observed leaf ABI revision (expected `C_SCAN_INTERFACE_REV == 5`).
 *
 * # Returns
 * [`CLeafStatus::Halt`] when self-audit fails or `rev != 5`, else [`CLeafStatus::Proceed`].
 *
 * # Panics & Invariants
 * Fails closed before classifying `rev` if [`c_scan_self_audit`] fails; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0104 | Tryte5 243/0xF3 Halt | NULL:HALT]` on self-audit or revision failure.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn c_scan_triad_gate(rev: u32) -> CLeafStatus {                                                                  // | || [A.3] FN_TG     ||
    if c_scan_self_audit().is_err() { return CLeafStatus::Halt; }                                                    // | || [A.3] TG_HL     ||
    eval_c_scan_status(rev, true)                                                                                  // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State C Scan Signal Semantics                             | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_pins_12B@R20 | A.2=scan_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5              | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Ontological Unit Suite | Z=0 UNIT_TESTS ]----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline `#[cfg(test)]` tests verifying comment FSM, rail stripping, subclass & `0x02`.        | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Validates pure C/C++ scanning directly without coupling to `CheckReport` mutation.                  | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test symbols leak into Blocks 2, 3, or 5.              | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline C Scan Unit Tests ([STD]) ]---------------------------------------------------- | || [A.4.1] UNIT    ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW_IT  ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUP   ||
    /**
     * Section 1 (`Always Pass`) inline test verifying polyglot header observation.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `#ifndef`, `#define`, and `__cplusplus` are observed with zero faults.
     *
     * # Panics & Invariants
     * Panics via `assert!` if header guard or C++ linkage scanning drifts.
     *
     * # Diagnostic & DAR Codes
     * Confirms clean `+1:PROCEED` observation for polyglot Track 0 headers.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_c_scan_sec1_always_pass_polyglot_observation() {                                                         // | || [A.4] T1_FN     ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T1_RL     ||
        let src = "#ifndef X_H\n#define X_H\n#ifdef __cplusplus\nextern \"C\" {\n#endif\n#endif\n";                  // | || [A.4] T1_SRC    ||
        let out = scan_c_source(Path::new("bedrock/x.h"), src, &rules);                                              // | || [A.4] T1_OUT    ||
        assert!(out.saw_ifndef && out.saw_define && out.saw_cpp_guard);                                              // | || [A.4] T1_1      ||
        assert!(out.forbidden_includes.is_empty() && out.forbidden_allocs.is_empty());                               // | || [A.4] T1_2      ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test verifying fault detection and fail-closed triad gate.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when bedrock includes, `using namespace`, and bad rev are caught cleanly.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if any bedrock violation or revision check fails.
     *
     * # Diagnostic & DAR Codes
     * Covers `[E-LANG-0102]`, `[W-LANG-0103]`, and `[E-LANG-0104]` fail-closed gates.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_c_scan_sec2_never_fail_bedrock_and_triad() {                                                             // | || [A.4] T2_FN     ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T2_RL     ||
        let src = "#include <stdio.h>\nusing namespace std;\nvoid *p = calloc(1, 8);\n";                             // | || [A.4] T2_SRC    ||
        let out = scan_c_source(Path::new("bedrock/bad.hpp"), src, &rules);                                          // | || [A.4] T2_OUT    ||
        assert_eq!(out.forbidden_includes.len(), 1);                                                                 // | || [A.4] T2_1      ||
        assert_eq!(out.forbidden_allocs.len(), 1);                                                                   // | || [A.4] T2_2      ||
        assert_eq!(out.using_ns_line, Some(2));                                                                      // | || [A.4] T2_3      ||
        assert_eq!(c_scan_triad_gate(0), CLeafStatus::Halt);                                                         // | || [A.4] T2_4      ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test verifying string immunity and cross-block mismatch.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when comment markers inside quotes survive and subclass mismatches report cleanly.
     *
     * # Panics & Invariants
     * Panics via `assert!` if string-escape handling or subclass detection breaks.
     *
     * # Diagnostic & DAR Codes
     * Guards `[E-LANG-0101 | Tryte5 244/0xF4 Rollback]` subclass coherence accuracy.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_c_scan_sec3_invariants_strings_and_subclass() {                                                          // | || [A.4] T3_FN     ||
        let lines = extract_code_lines("const char *s = \"/* not comment */\"; // trailing\n");                      // | || [A.4] T3_LN     ||
        assert!(lines[0].1.contains("not comment") && !lines[0].1.contains("trailing"));                             // | || [A.4] T3_1      ||
        let bad_sub = concat!(                                                                                       // | || [A.4] T3_SUB0   ||
            "@metadata_contract archetype=c_metadata.base\n",                                                        // | || [A.4] T3_SUB1   ||
            "@body_contract class=c_body.header\n",                                                                  // | || [A.4] T3_SUB2   ||
        );                                                                                                           // | || [A.4] T3_SUBE   ||
        assert!(scan_c_cross_block_subclass_mismatch(bad_sub).is_some());                                            // | || [A.4] T3_2      ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying 16B Proof Sheet and `0x02` commit gate.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `c_scan_proof_sheet` sets `0x000F`, readiness holds, and commit clears.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` if Proof Sheet baton or Commit Law fails.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x02` release without `[E-LANG-0104 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_c_scan_sec4_emergence_proof_sheet_and_commit() {                                                         // | || [A.4] T4_FN     ||
        let ps = c_scan_proof_sheet();                                                                               // | || [A.4] T4_PS     ||
        let card = c_scan_flight_card();                                                                             // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_c_scan_ready());                                                                                  // | || [A.4] T4_RD     ||
        assert_eq!(commit_c_scan_baton(&card), Ok(C_SCAN_BATON_BIT));                                                // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `CScanProofSheet` evaluating Sec 1..Sec 4 once (`1x`) & releasing `0x02`.           | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `c/mod.rs` verify `c::scan` in O(1) without cascading re-evaluations.                          | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `c_scan_flight_card` and `is_c_scan_ready`.                                  | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `c_scan_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - - - - - - - | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `c::scan` criteria once (`1x`) and synthesizes a 16-byte [`CScanProofSheet`].
 *
 * # Arguments
 * None (evaluates downward `C_TYPES_SEALED` and [`c_scan_self_audit`] in a single pass).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`CScanProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x02` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 104` (`[E-LANG-0104 | Tryte5 243/0xF3 Halt]`) on failure.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn c_scan_proof_sheet() -> CScanProofSheet {                                                                     // | || [A.5] FN_PS     ||
    let s1: i8 = if C_TYPES_SEALED == 1 && C_SCAN_INTERFACE_REV == 5 { 1 } else { -2 };                              // | || [A.5] PS_S1     ||
    let s2: i8 = if c_scan_self_audit().is_ok() { 1 } else { -2 };                                                   // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 { eval_c_scan_status(C_SCAN_INTERFACE_REV, true) as i8 } else { -2 };                    // | || [A.5] PS_S3     ||
    let s4: i8 = if s1 == 1 && s2 == 1 && C_SCAN_SEALED == 1 { s3 } else { -2 };                                     // | || [A.5] PS_S4     ||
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
        (C_SCAN_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                                 // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    CScanProofSheet {                                                                                                // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RETE   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms C/C++ comment filtering stays accurate before verdicts ever run.              : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks 6 compile-time calipers, self-audit, 4 unit tests & 16B Proof Sheet.       : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B C scan leaf (`0x02`) `rust_audit.lib` bench releasing `0x02`    : || [A.6] ENGINE    ||
// ||   :   strictly when downward `C_TYPES_SEALED == 1` and byte FSM checks hold (`no_leak=true`).                     : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    Readiness & Card : `c_scan_flight_card` & `is_c_scan_ready`.                                  | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] Double-Rail/T5   : `project_c_scan_rail` & `project_c_scan_tryte5`.                           | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  Earned Baton     : `C_SCAN_SEALED = 1` & Proof Card reconciliation (`0x02`).                  | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  Commit Gate      : `can_commit_c_scan` & `commit_c_scan_baton`.                               | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] 4 States & 3rd   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live Readiness & 12B Flight Card Synthesizer | Z=0 PLAY ]--------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12B `CScanFlightCard` via 1x `c_scan_proof_sheet` & exposes leaf readiness.             | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero double-eval: Flight Card reads `ProofSheet` once (`1x`) and maps its verdict onto both rails.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only constructors returning exact 12B POD and boolean readiness predicate.                    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `c_scan_flight_card` & `is_c_scan_ready` ([MIN/REQ]) ]--------------------------------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: 1x Flight Card & Readiness Predicate ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes the 12-byte [`CScanFlightCard`] by evaluating [`c_scan_proof_sheet`] once (`1x`).
 *
 * # Arguments
 * None (evaluates Block 4 `c_scan_proof_sheet()` once cleanly).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`CScanFlightCard`] carrying `baton_mask`, `dar_code`,
 * CPI-/SI rails, `leaf_index = 2`, and zero `reserved`.
 *
 * # Panics & Invariants
 * Single-pass zero-heap synthesis avoiding double evaluation of Block 4 checks; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Valid proof -> `baton_mask = 0x02`, `dar_code = 0`, `macro_cpi = +1`, `micro_si = +1`
 * - Self-audit halt -> `dar_code = 104` (`[E-LANG-0104 | Tryte5 243/0xF3 Halt]`)
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn c_scan_flight_card() -> CScanFlightCard {                                                                     // | || [C.1] FN_FC     ||
    let ps = c_scan_proof_sheet();                                                                                   // | || [C.1] FC_PS     ||
    CScanFlightCard {                                                                                                // | || [C.1] FC_0      ||
        baton_mask: if ps.earned_baton != 0 { C_SCAN_BATON_BIT } else { 0 },                                         // | || [C.1] FC_1      ||
        dar_code: u32::from(ps.escalation_code),                                                                     // | || [C.1] FC_2      ||
        macro_cpi: if ps.validity > 0 { 1 } else { -2 },                                                             // | || [C.1] FC_3      ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_4      ||
        leaf_index: 2,                                                                                               // | || [C.1] FC_5      ||
        reserved: 0,                                                                                                 // | || [C.1] FC_6      ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `c::scan` earns its `0x02` leaf baton cleanly.
 *
 * # Arguments
 * None (evaluates `c_scan_proof_sheet()` once).
 *
 * # Returns
 * `true` when `earned_baton != 0`, else `false`.
 *
 * # Panics & Invariants
 * Non-destructive readiness check; never panics or writes disk.
 *
 * # Diagnostic & DAR Codes
 * Returns `false` whenever `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` trips in Block 4.
 */                                                                                                                  // | || [C.1] DOC_RD    ||
#[must_use]                                                                                                          // | || [C.1] MU_RD     ||
pub fn is_c_scan_ready() -> bool { c_scan_proof_sheet().earned_baton != 0 }                                        // ==| || [C.1] FN_RD     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail Label & Tryte5 Sentinel Projectors | Z=0 PROJECT ]-------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `CScanFlightCard` onto CPI-/SI Double-Rail labels & Tryte5 sentinel bytes.                 | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Wing-7B C scanner telemetry aligned with Track 0 Tryte5 (`243..246`) & Double-Rail posture.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` matchers reverse-walking `Closing <-- Audit` over `(macro_cpi, micro_si)`.          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail & Tryte5 Projection Functions ([STD]) ]------------------------------------------------ | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: `project_c_scan_rail` & `project_c_scan_tryte5` ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects [`CScanFlightCard`] onto its CPI-/SI Double-Rail status label.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`CScanFlightCard`].
 *
 * # Returns
 * `"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"THROW:ROLLBACK"`, or `"TRIPWIRE:HALT"`.
 *
 * # Panics & Invariants
 * Pure `const fn` matching `(card.macro_cpi, card.micro_si)`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps `-2` -> `[E-LANG-0104 | Tryte5 243/0xF3 Halt]`, `-1` ->
 * `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]`, `0` -> `[W-LANG-0103 | Tryte5 245/0xF5 Await]`.
 */                                                                                                                  // | || [C.2] DOC_RL    ||
#[must_use]                                                                                                          // | || [C.2] MU_RL     ||
pub const fn project_c_scan_rail(card: &CScanFlightCard) -> &'static str {                                           // | || [C.2] FN_RL     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] RL_MT     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] RL_1      ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] RL_2      ||
        (_, -1) => "THROW:ROLLBACK",                                                                                 // | || [C.2] RL_3      ||
        _ => "TRIPWIRE:HALT",                                                                                        // | || [C.2] RL_4      ||
    }                                                                                                                // | || [C.2] RL_MTE    ||
}                                                                                                                    // | || [C.2] FN_RLE    ||
/**
 * Projects [`CScanFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`CScanFlightCard`].
 *
 * # Returns
 * `246` (`Proceed`), `245` (`Await`), `244` (`Rollback`), or `243` (`Halt`).
 *
 * # Panics & Invariants
 * Pure `const fn` grounded on `Tryte5Trunk::as_u8`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps directly to Track 0 Tryte5 sentinels (`243/0xF3 Halt` through `246/0xF6 Proceed`).
 */                                                                                                                  // | || [C.2] DOC_T5    ||
#[must_use]                                                                                                          // | || [C.2] MU_T5     ||
pub const fn project_c_scan_tryte5(card: &CScanFlightCard) -> u8 {                                                   // | || [C.2] FN_T5     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { Tryte5Trunk::Halt.as_u8() }                                      // | || [C.2] T5_H      ||
    else if card.micro_si == -1 { Tryte5Trunk::Rollback.as_u8() }                                                    // | || [C.2] T5_R      ||
    else if card.micro_si == 0 { Tryte5Trunk::Await.as_u8() }                                                        // | || [C.2] T5_A      ||
    else { Tryte5Trunk::Proceed.as_u8() }                                                                          // ==| || [C.2] T5_P      ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Earned Leaf Baton Seal (`0x02`) | Z=0 RECORD ]------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes compile-time sealed baton `C_SCAN_SEALED = 1` consumed by `verify.rs` & `c/mod.rs`.       | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Enables O(1) earned-baton interlocking across Wing-7B `c/` without recursive runtime audits.        | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Single `pub const u32` locked by Block 4 `A.5` and verified by `c::verify` `A.1`.                   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Compile-Time Earned Baton Lock ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] BATON   ||
// || | - - [ Group C.3.1.a: `C_SCAN_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/**
 * Compile-time earned baton seal confirming Wing-7B `c::scan` (`0x02`) stands sealed.
 *
 * # Value & Invariants
 * Fixed at `1` after Block 4 static calipers verify downward `C_TYPES_SEALED == 1`, byte FSM,
 * and 12B/16B PODs; read by `c::verify` and `c/mod.rs` in O(1).
 *
 * # Diagnostic & DAR Codes
 * Any non-`1` drift halts downstream compile-time assertions and
 * `[E-LANG-0104 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_SL    ||
pub const C_SCAN_SEALED: u32 = 1;                                                                                  // ==| || [PIN] SEALED=1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate | Z=0 COMMIT ]---------------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Releases `C_SCAN_BATON_BIT` (`0x02`) strictly when `card` clears Commit Law invariants.             | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses to release a baton when padding, leaf ordinal, or T4 state drifts (`-1`/`-2`).              | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_c_scan` pure predicate gating `commit_c_scan_baton`.                                    | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Release ([MIN/REQ]) ]------------------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: `can_commit_c_scan` & `commit_c_scan_baton` ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release baton `0x02`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`CScanFlightCard`].
 *
 * # Returns
 * `true` strictly when `baton_mask == 0x02`, `dar_code == 0`, `macro_cpi > 0`,
 * `micro_si >= 0`, `leaf_index == 2`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Pure `const fn` gating [`commit_c_scan_baton`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal maps to `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` in [`commit_c_scan_baton`].
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_c_scan(card: &CScanFlightCard) -> bool {                                                     // | || [C.4] FN_CAN    ||
    C_SCAN_SEALED == 1 && card.baton_mask == C_SCAN_BATON_BIT && card.dar_code == 0                                  // | || [C.4] CAN_1     ||
        && card.macro_cpi > 0 && card.micro_si >= 0 && card.leaf_index == 2 && card.reserved == 0                  // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_c_scan`] before releasing `C_SCAN_BATON_BIT` (`0x02`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`CScanFlightCard`] seeking leaf baton release.
 *
 * # Returns
 * `Ok(C_SCAN_BATON_BIT)` (`0x02`) when all Commit Law invariants pass cleanly.
 *
 * # Errors
 * Returns `Err("E-LANG-0104")` whenever [`can_commit_c_scan`] returns `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal emits `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` (`DIAG_LANG_C_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_c_scan_baton(card: &CScanFlightCard) -> Result<u32, &'static str> {                              // | || [C.4] FN_CMT    ||
    if can_commit_c_scan(card) { Ok(C_SCAN_BATON_BIT) } else { Err("E-LANG-0104") }                                // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes comment-safe C/C++ scanning so strings never trigger false bedrock errors.      : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Exposes `scan_c_source`, `extract_code_lines`, Option A doc scan & `0x02` baton. : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B C scan (`0x02`) leaf closing with 12B/16B PODs & V2 witness.    : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=operational | t4_state=+1:PROCEED | t4_positions=4       : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ double_rail=true | proof_bound=true | commit_mode=pass_on | witness_states=4 | no_leak=true: || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ audience=tri | schema_tier=standard | third_key=true | subsections=4 | groups=4            : || [C.5] CONTR_3   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Byte FSM, bedrock probes & subclass scans clear `0x02` baton cleanly.      : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Docstring drift advisory isolated cleanly at `0:AWAIT`.                    : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Scanner anomaly caught before `c::verify` emits report tickets.            : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Downward `C_TYPES_SEALED` or self-audit trip halts (`E-LANG-0104`).        : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Luke 19:10 (open:WEB) [C105.234[+++--]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "For the Son of Man came to seek and to save that which was lost.""                                         : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
