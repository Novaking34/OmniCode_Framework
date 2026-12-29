// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7B Go Auditor Scan Leaf            | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/languages/traditional/go/scan.rs                                | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.languages.traditional.go.scan                       | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.traditional.go                                     | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7B (`0x0004`) - Go Package, Import, CGO, GoDoc & `go.mod` Scanner (`0x02`)          | || [M.2] LAYER     ||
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
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck` Wing 7B Go Capsule)                           | || [M.4] SYSTEM    ||
// || | @role          Scan `.go` Sources & `go.mod` Files for Package Headers, Imports, CGO, GoDoc & `require` Blocks  | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7B Go Scan Leaf)                             | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) comment-safe line scanner over `.go` and `go.mod` inputs reusing Rung 6 opening helpers     | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x02 (scan) | IDEAL=O(N) Comment-Safe Pass | MAX=0-Dep Go 1.26 Modules      | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: go/mod.rs | below: go/types.rs + Rungs 1..6 (`0x007F`) | out: go/verify.rs               | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Isolates live `import` statements outside `//` & `/*...*/` comments before inspecting paths.  | || [M.6] INVAR 2   ||
// || |                3. Parses `go.mod` `module`, `go X.Y`, `require`, and `replace` directives without regex crates. | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Jeremiah 13:25                                                                                 : || [Z:-1] KJV (0)  ||
// ||   :   "This is thy lot, the portion of thy measures from me, saith the LORD; because thou hast forgotten me,      : || [Z:-1] KJV_TXT  ||
// ||   :    and trusted in falsehood."                                                                                 : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Ezekiel 40:20                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "The gate of the outer court whose prospect is toward the north, he measured the length of it and the       : || [Z:-1] WEB_TXT  ||
// ||   :    breadth of it."                                                                                            : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C79.94[0-000]] (Jeremiah 13:25) | [C88.113[00-0+]] (Ezekiel 40:20) dual-witness coordinates   : || [Z:-1] ANCHOR   ||
// ||   : @principle     Accurate Go import and manifest scanning measures real code without trusting comment shadows   : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:9ad92d72be9361fab2444f63:865f4e31d6b55651ed3b1eec5c82a627991754f4114e31ec      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Scans Go source and `go.mod` files line by line to check package headers, catch      : || [M.8] HUMAN     ||
// ||   :     accidental third-party imports or CGO hooks, and verify GoDoc presence cleanly.                           : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `scan_go_source()` and `scan_go_mod()` populating `GoScanOutcome`   : || [M.8] INTERMED  ||
// ||   :     and `GoModScanOutcome` using comment-safe Rung 6 opening helpers cleanly.                                 : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Wing-7B Go scan leaf (`0x02`) strictly downward over `go::types`      : || [M.8] ENGINE    ||
// ||   :     (`0x01`) and Rungs `1..6` (`0x007F`), feeding pure structural observations into `go::verify` (`0x04`).    : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, pure-Go scanner contract, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.   : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Go Comment-Safe Scanner Intake    | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Doc | O.2 Firewall | O.3 Pins | O.4 PODs | O.5 Model | O.6 Gate                 || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Go Scan Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-------------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Wing-7B Go scanner leaf (`0x02`) stripping comments & scanning `.go`/`go.mod`.    | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc      : Closed `/*! ... */` docs mapping comment-safe Go & `go.mod` scans.   | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Firewall   : Admits `go::types` (`0x01`), `common::lex`, `rules`.                 | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable Leaf Pins : Rev 5, leaf baton `0x02` & canonical `GO_SCAN_MODULE_ID`.            | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Leaf Flight & Proof : 12B `GoScanFlightCard` & 16B `GoScanProofSheet` PODs.                | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Multi-Line Rustdoc Header | Z=0 THRESHOLD ]-----------------------------------------------------+ || [O.1] CRATE_DOC ||
// || | DOC: WHAT - Documents Wing-7B Go scanner leaf (`0x02`), comment-safe imports, GoDoc & `go.mod` directive scans. | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps pure read-only scanning separate from `CheckReport` emission inside `go::verify`.             | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A `/*! ... */` header before `// | ||` rail (`<= 96` cols, zero rail pollution).      | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Tri-Audience Module Header & Go Scanner Scope ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Wing-7B (`0x0004`) comment-safe Go source, `go.mod` directive, and GoDoc scanner.
 *
 * # Diagnostic & DAR Codes
 * Produces pure [`GoScanOutcome`] and [`GoModScanOutcome`] observations mapped by `go::verify`:
 * - `[E-LANG-0301 | Tryte5 244/0xF4 Rollback]`: CGO `import "C"`, external dep, or `require`.
 * - `[E-LANG-0302 | Tryte5 244/0xF4 Rollback]`: Hard tabs, bad `go.mod` directives, or class.
 * - `[W-LANG-0303 | Tryte5 245/0xF5 Await]`: Missing explanatory GoDoc or `//` comments.
 * - `[E-LANG-0304 | Tryte5 243/0xF3 Halt]`: Scanner self-audit or Proof Sheet failure.
 *
 * # For Everyday Builders & Non-Programmers
 * Reads `.go` and `go.mod` files while skipping comments so docs mentioning forbidden imports
 * never trigger false alarms while real CGO or third-party dependencies are caught cleanly.
 *
 * # For Systems Programmers & Crate Architects
 * Leaf `0x02` strictly downward over `go::types` (`0x01`) and Rungs `1..6` (`0x007F`), reusing
 * `common::lex::{strip_c_comments_on_line, scan_go_import_line}` in a single O(N) pass.
 */                                                                                                                  // | || [O.1] DOC_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward-DAG Import Firewall | Z=0 FIREWALL ]----------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits `go::types` (`0x01`), `common::lex` scanners & `RuleSet`.                                    | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward leaf ordering (`types 0x01 -> scan 0x02 -> verify 0x04`).                  | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports; zero imports from `go::verify` or sibling languages.                        | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Sealed Downward Imports ([MIN/REQ]) ]-------------------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Rung 2..4 Helpers & `go::types` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use crate::common::lex::{scan_go_import_line, strip_c_comments_on_line};                                             // | || [O.2] USE_LEX   ||
use crate::rules::RuleSet;                                                                                           // | || [O.2] USE_RULE  ||
use super::types::{                                                                                                  // | || [O.2] USE_TY0   ||
    GO_COHERENCE_CLASS_ROOTS, GO_TYPES_SEALED, GoLeafStatus, GoModScanOutcome, GoScanOutcome,                        // | || [O.2] USE_TY1   ||
    Tryte5Trunk,                                                                                                     // | || [O.2] USE_TY2   ||
};                                                                                                                 // ==| || [O.2] USE_TYE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Leaf Revision, Baton Bit & Identity Pins | Z=0 PINS ]----------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x02`, and canonical `GO_SCAN_MODULE_ID`.                                  | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Certifies scanner leaf identity and baton bit for `go/mod.rs` 3-leaf rollup (`0x07`).               | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Pinned statically in Block 4 `A.1` calipers alongside `GO_TYPES_SEALED == 1`.                       | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Immutable Revision, Leaf Baton & Module Identity ([MIN/REQ]) ]------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Rev 5, Leaf Baton 0x02 & Canonical Scan Module ID ] - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Go scanner leaf ABI revision pin (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed to `5u32`; verified statically in Block 4 `A.1` calipers.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Revision drift halts scan leaf.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const GO_SCAN_INTERFACE_REV: u32 = 5;                                                                          // ==| || [PIN] REV=5     ||
/**
 * Earned intra-capsule baton bit for `traditional::go::scan` (`0x02`).
 *
 * # Value & Invariants
 * Disjoint bit `0x02` rolled by `go/mod.rs` into capsule mask `0x07`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Missing bit blocks capsule baton.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const GO_SCAN_BATON_BIT: u32 = 0x02;                                                                           // ==| || [PIN] BIT=0x02  ||
/**
 * Canonical dot-separated module identity constant for `go::scan` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Published to `go/mod.rs` submodule roster and verified non-empty in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Empty ID fails leaf commit gate.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const GO_SCAN_MODULE_ID: &str =                                                                                  // | || [O.3] MID_DEF   ||
    "omnicode.track7.validator.omnicheck.auditors.languages.traditional.go.scan";                                  // ==| || [PIN] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Go Scanner Flight Card & Proof Sheet POD Ontology | Z=0 ONTOLOGY ]-------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines fixed 12B `GoScanFlightCard` and 16B `GoScanProofSheet` `#[repr(C)]` PODs.                  | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Provides O(1) zero-heap proof telemetry consumed 1x by `go/mod.rs` capsule rollup.                  | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` layouts pinned strictly to `12` and `16` bytes in Block 4 `A.1`.                       | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Scanner Leaf 12B Flight Card & 16B Proof Sheet Records ([STD]) ]----------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: `GoScanFlightCard` (12B) & `GoScanProofSheet` (16B) ] - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `go::scan` leaf readiness.
 *
 * # Fields
 * - `baton_mask`: Earned leaf baton (`0x02` when ready, else `0x00`).
 * - `dar_code`: Escalation subcode (`0` clean, `304` halt).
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
 * - `[E-LANG-0304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Emitted on halt card projection.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct GoScanFlightCard {                                                                                        // | || [O.4] FC_DEF    ||
    /**
     * Earned intra-capsule baton bitmask (`0x02` when ready, else `0x00`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub baton_mask: u32,                                                                                             // | || [POD] BATON     ||
    /**
     * DAR diagnostic subcode (`0` when clean, `304` on self-audit halt).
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
     * Leaf ordinal inside the Go capsule (`2` for `scan`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub leaf_index: u8,                                                                                              // | || [POD] LEAF      ||
    /**
     * Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized in `go::scan` Block 4.
 *
 * # Fields
 * - `earned_baton`: Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
 * - `criteria_mask`: 4-bit section pass mask (`0x000F` full pass).
 * - `escalation_code`: Zero when clean, else `304` (`E-LANG-0304`).
 * - `sec1_verify..sec4_emerge`: Section 1..4 verdicts (`+1/0/-1/-2`).
 * - `validity` / `soundness` / `t4_verdict` / `reserved`: Formal proof summary and zero pad.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `16` bytes, alignment `4`, zero hidden padding.
 *
 * # Invariants
 * Synthesized once (`1x`) in Block 4 `A.5` and rolled by `go/mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Non-zero `escalation_code = 304`.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct GoScanProofSheet {                                                                                        // | || [O.4] PS_DEF    ||
    /**
     * Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Section 1..Section 4 (`0x000F` full pass).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else DAR escalation subcode `304` (`E-LANG-0304`).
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
// ||   : For Everyday Builders: Prepares the comment-safe Go & `go.mod` reader so prose never trips false alarms.      : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Wires `go::types` (`0x01`), `common::lex`, and `RuleSet` strictly downward so    : || [O.5] INTERMED  ||
// ||   :   `scan_go_source()` and `scan_go_mod()` stay pure and reusable across unit and integration tests.            : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B Go scan leaf (`0x02`) locking 12B/16B `#[repr(C)]` PODs and     : || [O.5] ENGINE    ||
// ||   :   downward `GO_TYPES_SEALED == 1` interlock inside Static Hemisphere X ahead of Block 3 scanners.             : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Go Source, GoDoc & `go.mod` Scanner       | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Comment & GoDoc | [B.2] Subclass Coherence | [B.3] Scan Drivers | [B.4] Gate  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION ]---------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] GoDoc & Comment Util: `is_go_scaffold_comment`, `has_go_doc_comment`, strip `//`.  | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Subclass Coherence  : `scan_go_cross_block_subclass_mismatch` across Blocks 1..5.  | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Primary Scan Drivers: `scan_go_source`, `scan_go_mod`, and `eval_go_scan_status`.  | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate    : Pure read-only Go scanning boundary + `@body_contract`.      | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] GoDoc Explanatory Comment & Line-Comment Helpers | Z=0 LEXER ]--------------------------------+ || [B.1] LEXER     ||
// || | DOC: WHAT - Distinguishes structural 5-Block scaffolding from real GoDoc prose and strips inline `//` comments. | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures Go files carry human documentation beyond bare block banners while parsing `go.mod` cleanly.| || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Zero-allocation slice prefix checks over configured `RuleSet::go_doc_prefixes`.                     | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: GoDoc Scaffold Filter, Doc Detector & Line Stripper ([MIN/REQ]) ]---------------------------------- | || [B.1.1] DOC_FNS ||
// || | - - [ Group B.1.1.a: `is_go_scaffold_comment`, `has_go_doc_comment` & `strip_line_comment` ] - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Returns `true` when `trimmed` is purely structural 5-Block scaffolding rather than GoDoc prose.
 *
 * # Arguments
 * - `trimmed`: Whitespace-trimmed comment line beginning with `//`.
 *
 * # Returns
 * `true` when the stripped comment body is empty or matches structural divider/tag prefixes.
 *
 * # Panics & Invariants
 * Pure slice inspection with zero heap allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[W-LANG-0303 | Tryte5 245/0xF5 Await]`: Prevents bare dividers from masking missing GoDoc.
 */                                                                                                                  // | || [B.1] DOC_SCF   ||
#[must_use]                                                                                                          // | || [B.1] SCF_MU    ||
pub fn is_go_scaffold_comment(trimmed: &str) -> bool {                                                               // | || [B.1] FN_SCF    ||
    let body = trimmed.trim_start_matches('/').trim();                                                               // | || [B.1] SCF_BD    ||
    body.is_empty()                                                                                                  // | || [B.1] SCF_C1    ||
        || body.starts_with("====") || body.starts_with("----")                                                      // | || [B.1] SCF_C2    ||
        || body.starts_with("BLOCK ") || body.starts_with("Sub-Assembly ")                                           // | || [B.1] SCF_C3    ||
        || body.starts_with('@') || body.starts_with('|')                                                            // | || [B.1] SCF_C4    ||
        || (body.starts_with('(') && body.ends_with(')'))                                                          // ==| || [B.1] SCF_RET   ||
}                                                                                                                    // | || [B.1] FN_SCFE   ||
/**
 * Returns `true` when Go source or `go.mod` contains explanatory prose beyond 5-Block dividers.
 *
 * # Arguments
 * - `text`: Full UTF-8 Go source or `go.mod` buffer.
 * - `prefixes`: Configured Go documentation comment prefixes (e.g. `["//"]`).
 *
 * # Returns
 * `true` iff at least one line matches `prefixes` and is not purely structural scaffolding.
 *
 * # Panics & Invariants
 * Pure read-only scan with zero heap allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[W-LANG-0303 | Tryte5 245/0xF5 Await]`: Missing explanatory GoDoc emits warning in verify.
 */                                                                                                                  // | || [B.1] DOC_HGD   ||
#[must_use]                                                                                                          // | || [B.1] HGD_MU    ||
pub fn has_go_doc_comment(text: &str, prefixes: &[String]) -> bool {                                                 // | || [B.1] FN_HGD    ||
    for line in text.lines() {                                                                                       // | || [B.1] HGD_FOR   ||
        let trimmed = line.trim();                                                                                   // | || [B.1] HGD_TRM   ||
        if !prefixes.iter().any(|p| trimmed.starts_with(p.as_str())) { continue; }                                   // | || [B.1] HGD_PFX   ||
        if !is_go_scaffold_comment(trimmed) { return true; }                                                         // | || [B.1] HGD_HIT   ||
    }                                                                                                                // | || [B.1] HGD_EFOR  ||
    false                                                                                                          // ==| || [B.1] HGD_RET   ||
}                                                                                                                    // | || [B.1] FN_HGDE   ||
/**
 * Strips any inline `//` comment tail from a single `go.mod` line.
 *
 * # Arguments
 * - `line`: Single raw line from a `go.mod` manifest.
 *
 * # Returns
 * Subslice preceding the first `//`, or the full `line` when no inline comment appears.
 *
 * # Panics & Invariants
 * Pure zero-copy slice operation; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0301 | Tryte5 244/0xF4 Rollback]`: Keeps `require` in comments from false positives.
 */                                                                                                                  // | || [B.1] DOC_SLC   ||
#[must_use]                                                                                                          // | || [B.1] SLC_MU    ||
pub fn strip_line_comment(line: &str) -> &str {                                                                      // | || [B.1] FN_SLC    ||
    match line.find("//") { Some(idx) => &line[..idx], None => line }                                              // ==| || [B.1] SLC_RET   ||
}                                                                                                                    // | || [B.1] FN_SLCE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Cross-Block Go Subclass Coherence Scanner | Z=0 COHERENCE ]---------------------------------+ || [B.2] COHERENCE ||
// || | DOC: WHAT - Checks that dotted Go subclasses (`.pkg`, `.gomod`, `.cmd`) agree across Blocks `1..5`.             | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Prevents hybrid Go modules from mixing `go_metadata.pkg` with `go_opening.cmd` silently.            | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Pure read-only line scanner checking roots against `GO_COHERENCE_CLASS_ROOTS`.                      | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Cross-Block Dotted Subclass Scanner ([MIN/REQ]) ]-------------------------------------------------- | || [B.2.1] SUB_FN  ||
// || | - - [ Group B.2.1.a: `scan_go_cross_block_subclass_mismatch` ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Detects cross-block Go dotted subclass mismatches across Blocks `1..5` contract lines.
 *
 * # Arguments
 * - `text`: Full UTF-8 `.go` or `go.mod` buffer.
 *
 * # Returns
 * `Some((first_blk, first_sub, blk, sub))` on the first mismatching block subclass, else `None`.
 *
 * # Panics & Invariants
 * Checks roots strictly against [`GO_COHERENCE_CLASS_ROOTS`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0302 | Tryte5 244/0xF4 Rollback]`: Emitted by `go::verify` when `Some(...)`.
 */                                                                                                                  // | || [B.2] DOC_SUB   ||
#[must_use]                                                                                                          // | || [B.2] SUB_MU    ||
pub fn scan_go_cross_block_subclass_mismatch(text: &str) -> Option<(u8, String, u8, String)> {                       // | || [B.2] FN_SUB    ||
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
            if GO_COHERENCE_CLASS_ROOTS.contains(&root) && !sub.is_empty() {                                         // | || [B.2] SUB_CHK   ||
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
// || +---[ B.3: {Circle} Primary Go & `go.mod` Scanners & Status Gate | Z=0 DRIVERS ]----------------------------------+ || [B.3] DRIVERS   ||
// || | DOC: WHAT - Runs pure `.go` and `go.mod` observations into `GoScanOutcome` and `GoModScanOutcome`.              | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Concentrates observation inside `go::scan` so `go::verify` remains a pure DAR policy mapper.        | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Single-pass comment-safe lexers over `common::lex` helpers with zero `CheckReport` mutation.        | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `scan_go_source`, `scan_go_mod` & Pure Status Gate ([STD]) ]--------------------------------------- | || [B.3.1] DRV_FNS ||
// || | - - [ Group B.3.1.a: `scan_go_source`, `scan_go_mod` & `eval_go_scan_status` ] - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Performs a complete comment-safe read-only scan of `.go` source text into [`GoScanOutcome`].
 *
 * # Arguments
 * - `text`: Full UTF-8 `.go` source buffer.
 * - `rules`: Active [`RuleSet`] supplying `go_doc_prefixes`.
 *
 * # Returns
 * Populated [`GoScanOutcome`] capturing hard tabs, CGO imports, external imports, GoDoc, and
 * cross-block subclass drift.
 *
 * # Panics & Invariants
 * Pure read-only pass with zero side effects; reuses `strip_c_comments_on_line` and
 * `scan_go_import_line` so comment prose never triggers false CGO/external alarms.
 *
 * # Diagnostic & DAR Codes
 * Findings map to `[E-LANG-0301]`, `[E-LANG-0302]`, and `[W-LANG-0303]` in `go::verify`.
 */                                                                                                                  // | || [B.3] DOC_SGS   ||
#[must_use]                                                                                                          // | || [B.3] SGS_MU    ||
pub fn scan_go_source(text: &str, rules: &RuleSet) -> GoScanOutcome {                                                // | || [B.3] FN_SGS    ||
    let mut tab_lines = Vec::new();                                                                                  // | || [B.3] SGS_TAB   ||
    let mut cgo_lines = Vec::new();                                                                                  // | || [B.3] SGS_CGO   ||
    let mut ext_import_lines = Vec::new();                                                                           // | || [B.3] SGS_EXT   ||
    let mut in_block_comment = false;                                                                                // | || [B.3] SGS_BC    ||
    let mut in_import_block = false;                                                                                 // | || [B.3] SGS_IB    ||
    for (idx, line) in text.lines().enumerate() {                                                                    // | || [B.3] SGS_FOR   ||
        let line_no = idx + 1;                                                                                       // | || [B.3] SGS_LNO   ||
        if line.contains('\t') { tab_lines.push(line_no); }                                                          // | || [B.3] SGS_TB    ||
        let active = strip_c_comments_on_line(line, &mut in_block_comment);                                          // | || [B.3] SGS_ACT   ||
        let (saw_cgo, saw_ext) = scan_go_import_line(&active, &mut in_import_block);                                 // | || [B.3] SGS_IMP   ||
        if saw_cgo { cgo_lines.push(line_no); }                                                                      // | || [B.3] SGS_CG    ||
        if saw_ext { ext_import_lines.push(line_no); }                                                               // | || [B.3] SGS_EX    ||
    }                                                                                                                // | || [B.3] SGS_EFOR  ||
    let has_docs = has_go_doc_comment(text, &rules.go_doc_prefixes);                                                 // | || [B.3] SGS_DOC   ||
    let subclass_mismatch = scan_go_cross_block_subclass_mismatch(text);                                             // | || [B.3] SGS_SUB   ||
    GoScanOutcome { tab_lines, cgo_lines, ext_import_lines, has_docs, subclass_mismatch }                          // ==| || [B.3] SGS_RET   ||
}                                                                                                                    // | || [B.3] FN_SGSE   ||
/**
 * Performs a complete comment-safe read-only scan of `go.mod` text into [`GoModScanOutcome`].
 *
 * # Arguments
 * - `text`: Full UTF-8 `go.mod` (or `*_gomod.go` template) buffer.
 * - `rules`: Active [`RuleSet`] supplying `go_doc_prefixes`.
 *
 * # Returns
 * Populated [`GoModScanOutcome`] capturing hard tabs, `module` presence, `go <ver>`, external
 * `require`/`replace` directives, explanatory comment presence, and subclass drift.
 *
 * # Panics & Invariants
 * Pure read-only pass with zero side effects; strips inline `//` comments before tokenization.
 *
 * # Diagnostic & DAR Codes
 * Findings map to `[E-LANG-0301]`, `[E-LANG-0302]`, and `[W-LANG-0303]` in `go::verify`.
 */                                                                                                                  // | || [B.3] DOC_SGM   ||
#[must_use]                                                                                                          // | || [B.3] SGM_MU    ||
pub fn scan_go_mod(text: &str, rules: &RuleSet) -> GoModScanOutcome {                                                // | || [B.3] FN_SGM    ||
    let mut tab_lines = Vec::new();                                                                                  // | || [B.3] SGM_TAB   ||
    let mut saw_module = false;                                                                                      // | || [B.3] SGM_MOD   ||
    let mut go_version = None;                                                                                       // | || [B.3] SGM_VER   ||
    let mut dep_directives = Vec::new();                                                                             // | || [B.3] SGM_DEP   ||
    for (idx, line) in text.lines().enumerate() {                                                                    // | || [B.3] SGM_FOR   ||
        let line_no = idx + 1;                                                                                       // | || [B.3] SGM_LNO   ||
        if line.contains('\t') { tab_lines.push(line_no); }                                                          // | || [B.3] SGM_TB    ||
        let active = strip_line_comment(line).trim();                                                                // | || [B.3] SGM_ACT   ||
        if active.is_empty() { continue; }                                                                           // | || [B.3] SGM_EMP   ||
        let mut tokens = active.split_whitespace();                                                                  // | || [B.3] SGM_TK    ||
        let Some(head) = tokens.next() else { continue; };                                                           // | || [B.3] SGM_HD    ||
        if head == "module" && tokens.next().is_some() { saw_module = true; }                                        // | || [B.3] SGM_MD    ||
        else if head == "go" {                                                                                       // | || [B.3] SGM_GO0   ||
            if let Some(ver) = tokens.next() { go_version = Some(ver.to_string()); }                                 // | || [B.3] SGM_GO1   ||
        } else if head == "require" || head.starts_with("require(")                                                  // | || [B.3] SGM_RQ0   ||
            || head == "replace" || head.starts_with("replace(")                                                     // | || [B.3] SGM_RQ1   ||
        {                                                                                                            // | || [B.3] SGM_RQ2   ||
            dep_directives.push((line_no, head.to_string()));                                                        // | || [B.3] SGM_RQ3   ||
        }                                                                                                            // | || [B.3] SGM_RQE   ||
    }                                                                                                                // | || [B.3] SGM_EFOR  ||
    let has_docs = has_go_doc_comment(text, &rules.go_doc_prefixes);                                                 // | || [B.3] SGM_DOC   ||
    let subclass_mismatch = scan_go_cross_block_subclass_mismatch(text);                                             // | || [B.3] SGM_SUB   ||
    GoModScanOutcome {                                                                                               // | || [B.3] SGM_RET0  ||
        tab_lines, saw_module, go_version, dep_directives, has_docs, subclass_mismatch,                              // | || [B.3] SGM_RET1  ||
    }                                                                                                              // ==| || [B.3] SGM_RETE  ||
}                                                                                                                    // | || [B.3] FN_SGME   ||
/**
 * Evaluates [`GoLeafStatus`] for `go::scan` from ABI revision and scanner self-check state.
 *
 * # Arguments
 * - `rev`: Observed leaf interface revision (expected `GO_SCAN_INTERFACE_REV == 5`).
 * - `ready`: `true` when downward `GO_TYPES_SEALED` and scanner probes hold cleanly.
 *
 * # Returns
 * [`GoLeafStatus::Halt`] on revision mismatch, [`GoLeafStatus::Proceed`] when ready, else
 * [`GoLeafStatus::Rollback`].
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics and performs zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Returned on revision drift.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] EV_MU     ||
pub const fn eval_go_scan_status(rev: u32, ready: bool) -> GoLeafStatus {                                            // | || [B.3] FN_EV     ||
    if rev != GO_SCAN_INTERFACE_REV { return GoLeafStatus::Halt; }                                                   // | || [B.3] EV_HALT   ||
    if ready { GoLeafStatus::Proceed } else { GoLeafStatus::Rollback }                                             // ==| || [B.3] EV_RET    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Reads `.go` and `go.mod` files accurately without misreading GoDoc comments.           : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Exposes `scan_go_source`, `scan_go_mod`, `has_go_doc_comment`, and               : || [B.4] INTERMED  ||
// ||   :   `scan_go_cross_block_subclass_mismatch` with zero `CheckReport` side effects.                               : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B Go scan leaf (`0x02`) strictly downward over `go::types`        : || [B.4] ENGINE    ||
// ||   :   (`0x01`) and Rungs `1..6` (`0x007F`), delivering typed scan outcomes into `go::verify` (`0x04`).            : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true | zero_unsafe=true : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Go Scan 4x4 Bench       | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Go Scan 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]---------------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.lib : Wing-7B Go scan leaf (`0x02`) 4x4 proof bench, ABI calipers & DAR map.               | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 compile-time calipers locking `GO_TYPES_SEALED`, Rev 5, `0x02` & PODs.     | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `go_scan_self_audit` probing CGO, external imports, GoDoc & `go.mod`.        | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `go_scan_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP`.               | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section inline `#[cfg(test)]` suite verifying scanners & Proof Sheet.      | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `go_scan_proof_sheet` (16B POD, 1x eval -> `0x02`).               | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`AUDIT --> CLOSING`).                  | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED (0x02) | 0:AWAIT (Standby) | -1:ROLLBACK (Scan fault) | NULL:HALT (E-LANG-0304).       | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (6 Compile-Time ABI Calipers) | Z=0 CALIBERS ]------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks `GO_TYPES_SEALED == 1`, Rev 5, baton `0x02`, non-empty module ID & exact 12B/16B PODs.        | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero-cost compile-time calipers interlock `go::scan` downward on `go::types` (`0x01`).              | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Six `const _: () = assert!(...)` assertions verified on every build.                                | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Interlock, Baton Bit & C-ABI Layout Assertions ([MIN/REQ]) ]-------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Zero-Cost Compile-Time Go Scan Calipers ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(GO_TYPES_SEALED == 1);                                                                       // ==| || [A.1] TY_PIN    ||
const _: () = assert!(GO_SCAN_INTERFACE_REV == 5 && GO_SCAN_BATON_BIT == 0x02);                                    // ==| || [A.1] REV_PIN   ||
const _: () = assert!(!GO_SCAN_MODULE_ID.is_empty());                                                              // ==| || [A.1] MID_PIN   ||
const _: () = assert!(GO_COHERENCE_CLASS_ROOTS.len() == 5);                                                        // ==| || [A.1] CLS_PIN   ||
const _: () = assert!(core::mem::size_of::<GoScanFlightCard>() == 12);                                             // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<GoScanProofSheet>() == 16);                                             // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Comment-Safe Go Scanner Self-Audit) | Z=0 RUNTIME PROBE ]-----------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Probes `.go` comment immunity, CGO/external import detection, and `go.mod` directive parsing.       | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees comment prose stays immune while live `import "C"` and `require` blocks get caught.      | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure in-memory fixture probes returning `Err("[E-LANG-0304] ...")` on any scanner drift.            | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive Go Scan Self-Audit ([MIN/REQ]) ]--------------------------------------------------- | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: `go_scan_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [GRP] A.2.1.a   ||
/**
 * Executes a non-destructive self-audit verifying Go source and `go.mod` comment-safe scanning.
 *
 * # Arguments
 * None (runs pure in-memory `.go` and `go.mod` scanning probes).
 *
 * # Returns
 * `Ok(())` when comment prose stays immune while live CGO, external imports & `require` hit.
 *
 * # Errors
 * Returns `Err("[E-LANG-0304] ...")` if Go or `go.mod` scanning regresses.
 *
 * # Panics & Invariants
 * Pure in-memory probe with zero filesystem access; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0304 | Tryte5 243/0xF3 Halt | NULL:HALT]` (`DIAG_LANG_GO_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn go_scan_self_audit() -> Result<(), &'static str> {                                                            // | || [A.2] FN_SA     ||
    let rules = RuleSet::builtin_rev5();                                                                             // | || [A.2] SA_RL     ||
    let clean_go = "// Package p is pure (no import \"C\").\npackage p\nimport \"fmt\"\n";                           // | || [A.2] SA_CG     ||
    let o_ok = scan_go_source(clean_go, &rules);                                                                     // | || [A.2] SA_O1     ||
    let bad_go = "package p\nimport \"C\"\nimport \"github.com/pkg/errors\"\n";                                      // | || [A.2] SA_BG     ||
    let o_bad = scan_go_source(bad_go, &rules);                                                                      // | || [A.2] SA_O2     ||
    let mod_s = "// Doc.\nmodule x\ngo 1.26.0\nrequire github.com/a/b v1.0.0\n";                                     // | || [A.2] SA_MS     ||
    let o_mod = scan_go_mod(mod_s, &rules);                                                                          // | || [A.2] SA_OM     ||
    if !o_ok.has_docs || !o_ok.cgo_lines.is_empty() || !o_ok.ext_import_lines.is_empty()                             // | || [A.2] SA_C1     ||
        || o_bad.cgo_lines != vec![2] || o_bad.ext_import_lines != vec![3]                                           // | || [A.2] SA_C2     ||
        || !o_mod.saw_module || o_mod.go_version.as_deref() != Some("1.26.0")                                        // | || [A.2] SA_C3A    ||
        || o_mod.dep_directives.len() != 1                                                                           // | || [A.2] SA_C3B    ||
    {                                                                                                                // | || [A.2] SA_ERR0   ||
        return Err("[E-LANG-0304] go::scan self-audit failed: Go or go.mod scanner drifted");                        // | || [A.2] SA_ERR1   ||
    }                                                                                                                // | || [A.2] SA_ERRE   ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Signal Triad Gate & DAR Map | AUDIT --> CLOSING ]-----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `go_scan_triad_gate` over revision caliper and publishes 4-Signal Quad + O(1) `DAR_MAP`.       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) whenever scanner self-audit breaks before releasing `go::scan` `0x02`.        | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `go_scan_self_audit()` and `eval_go_scan_status(rev, ok)` cleanly.                         | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `go_scan_triad_gate` & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - | || [GRP] A.3.1.a   ||
/**
 * Runs the live Signal Triad gate for `go::scan` against ABI revision `rev`.
 *
 * # Arguments
 * - `rev`: Observed leaf ABI revision (expected `GO_SCAN_INTERFACE_REV == 5`).
 *
 * # Returns
 * [`GoLeafStatus::Halt`] when self-audit fails or `rev != 5`, else [`GoLeafStatus::Proceed`].
 *
 * # Panics & Invariants
 * Fails closed before classifying `rev` if [`go_scan_self_audit`] fails; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0304 | Tryte5 243/0xF3 Halt | NULL:HALT]` on self-audit or revision failure.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn go_scan_triad_gate(rev: u32) -> GoLeafStatus {                                                                // | || [A.3] FN_TG     ||
    if go_scan_self_audit().is_err() { return GoLeafStatus::Halt; }                                                  // | || [A.3] TG_HL     ||
    eval_go_scan_status(rev, true)                                                                                 // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Go Scan Signal Semantics                            | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_pins_12B@R20 | A.2=scan_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5              | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Ontological Unit Suite | Z=0 UNIT_TESTS ]----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline `#[cfg(test)]` tests verifying GoDoc filter, tabs, subclass & Proof Sheet `0x02`.     | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Validates pure Go & `go.mod` scanning directly without coupling to `CheckReport` mutation.          | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test symbols leak into Blocks 2, 3, or 5.              | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline Go Scan Unit Tests ([STD]) ]--------------------------------------------------- | || [A.4.1] UNIT    ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW_IT  ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUP   ||
    /**
     * Section 1 (`Always Pass`) inline test verifying pure-Go multi-import block scan.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when stdlib imports pass with GoDoc detected and zero tab/CGO/ext findings.
     *
     * # Panics & Invariants
     * Panics via `assert!` if multi-line import scanning drifts.
     *
     * # Diagnostic & DAR Codes
     * Confirms clean `+1:PROCEED` observation for pure stdlib Go sources.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_go_scan_sec1_always_pass_pure_stdlib() {                                                                 // | || [A.4] T1_FN     ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T1_RL     ||
        let src = concat!(                                                                                           // | || [A.4] T1_SRC0   ||
            "// Package main runs cleanly.\npackage main\n",                                                         // | || [A.4] T1_SRC1   ||
            "import (\n    \"fmt\"\n    \"os\"\n)\n",                                                                // | || [A.4] T1_SRC2   ||
        );                                                                                                           // | || [A.4] T1_SRCE   ||
        let out = scan_go_source(src, &rules);                                                                       // | || [A.4] T1_OUT    ||
        assert!(out.has_docs && out.tab_lines.is_empty() && out.cgo_lines.is_empty());                               // | || [A.4] T1_1      ||
        assert!(out.ext_import_lines.is_empty() && out.subclass_mismatch.is_none());                                 // | || [A.4] T1_2      ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test verifying hard tab detection and triad halt.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when hard tabs appear in `tab_lines` and bad rev returns `Halt`.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if tab detection or triad halt weakens.
     *
     * # Diagnostic & DAR Codes
     * Covers `[E-LANG-0302]` and `[E-LANG-0304]` fail-closed checks.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_go_scan_sec2_never_fail_tabs_and_triad() {                                                               // | || [A.4] T2_FN     ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T2_RL     ||
        let out = scan_go_source("package p\n\tfunc f() {}\n", &rules);                                              // | || [A.4] T2_OUT    ||
        assert_eq!(out.tab_lines, vec![2]);                                                                          // | || [A.4] T2_1      ||
        assert_eq!(go_scan_triad_gate(0), GoLeafStatus::Halt);                                                       // | || [A.4] T2_2      ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test checking scaffold filter and subclass mismatch.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when bare divider comments count as scaffolding and mixed subclasses surface.
     *
     * # Panics & Invariants
     * Panics via `assert!` if scaffold filtering or subclass matching regresses.
     *
     * # Diagnostic & DAR Codes
     * Guards `[E-LANG-0302]` subclass coherence and `[W-LANG-0303]` GoDoc filtering.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_go_scan_sec3_invariants_scaffold_and_subclass() {                                                        // | || [A.4] T3_FN     ||
        assert!(is_go_scaffold_comment("// BLOCK 1:"));                                                              // | || [A.4] T3_1      ||
        assert!(!is_go_scaffold_comment("// Package main runs tools."));                                             // | || [A.4] T3_2      ||
        let mix = concat!(                                                                                           // | || [A.4] T3_MIX0   ||
            "@metadata_contract archetype=go_metadata.pkg\n",                                                        // | || [A.4] T3_MIX1   ||
            "@intake_posture class=go_opening.cmd\n",                                                                // | || [A.4] T3_MIX2   ||
        );                                                                                                           // | || [A.4] T3_MIXE   ||
        assert!(scan_go_cross_block_subclass_mismatch(mix).is_some());                                               // | || [A.4] T3_3      ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying 16B Proof Sheet and `0x02` commit gate.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `go_scan_proof_sheet` sets `0x000F`, readiness holds, and commit clears.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` if Proof Sheet baton or Commit Law fails.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x02` release without `[E-LANG-0304 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_go_scan_sec4_emergence_proof_sheet_and_commit() {                                                        // | || [A.4] T4_FN     ||
        let ps = go_scan_proof_sheet();                                                                              // | || [A.4] T4_PS     ||
        let card = go_scan_flight_card();                                                                            // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_go_scan_ready());                                                                                 // | || [A.4] T4_RD     ||
        assert_eq!(commit_go_scan_baton(&card), Ok(GO_SCAN_BATON_BIT));                                              // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `GoScanProofSheet` evaluating Sec 1..Sec 4 once (`1x`) & releasing `0x02`.          | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `go/mod.rs` verify `go::scan` in O(1) without cascading re-evaluations.                        | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `go_scan_flight_card` and `is_go_scan_ready`.                                | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `go_scan_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `go::scan` criteria once (`1x`) and synthesizes a 16-byte [`GoScanProofSheet`].
 *
 * # Arguments
 * None (evaluates downward `GO_TYPES_SEALED` and [`go_scan_self_audit`] in a single pass).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`GoScanProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x02` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 304` (`[E-LANG-0304 | Tryte5 243/0xF3 Halt]`) on failure.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn go_scan_proof_sheet() -> GoScanProofSheet {                                                                   // | || [A.5] FN_PS     ||
    let s1: i8 = if GO_TYPES_SEALED == 1 && GO_SCAN_INTERFACE_REV == 5 { 1 } else { -2 };                            // | || [A.5] PS_S1     ||
    let s2: i8 = if go_scan_self_audit().is_ok() { 1 } else { -2 };                                                  // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 { eval_go_scan_status(GO_SCAN_INTERFACE_REV, true) as i8 } else { -2 };                  // | || [A.5] PS_S3     ||
    let s4: i8 = if s1 == 1 && s2 == 1 && GO_SCAN_SEALED == 1 { s3 } else { -2 };                                    // | || [A.5] PS_S4     ||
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
        (GO_SCAN_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                                // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    GoScanProofSheet {                                                                                               // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RETE   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms Go comment and import scanning stays accurate before verdicts ever run.       : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks 6 compile-time calipers, self-audit, 4 unit tests & 16B Proof Sheet.       : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B Go scan leaf (`0x02`) `rust_audit.lib` bench releasing `0x02`   : || [A.6] ENGINE    ||
// ||   :   strictly when downward `GO_TYPES_SEALED == 1` and scanner checks hold (`no_leak=true`).                     : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    Readiness & Card : `go_scan_flight_card` & `is_go_scan_ready`.                                | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] Double-Rail/T5   : `project_go_scan_rail` & `project_go_scan_tryte5`.                         | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  Earned Baton     : `GO_SCAN_SEALED = 1` & Proof Card reconciliation (`0x02`).                 | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  Commit Gate      : `can_commit_go_scan` & `commit_go_scan_baton`.                             | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] 4 States & 3rd   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live Readiness & 12B Flight Card Synthesizer | Z=0 PLAY ]--------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12B `GoScanFlightCard` via 1x `go_scan_proof_sheet` & exposes leaf readiness.           | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero double-eval: Flight Card reads `ProofSheet` once (`1x`) and maps its verdict onto both rails.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only constructors returning exact 12B POD and boolean readiness predicate.                    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `go_scan_flight_card` & `is_go_scan_ready` ([MIN/REQ]) ]------------------------------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: 1x Flight Card & Readiness Predicate ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes the 12-byte [`GoScanFlightCard`] by evaluating [`go_scan_proof_sheet`] once (`1x`).
 *
 * # Arguments
 * None (evaluates Block 4 `go_scan_proof_sheet()` once cleanly).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`GoScanFlightCard`] carrying `baton_mask`, `dar_code`,
 * CPI-/SI rails, `leaf_index = 2`, and zero `reserved`.
 *
 * # Panics & Invariants
 * Single-pass zero-heap synthesis avoiding double evaluation of Block 4 checks; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Valid proof -> `baton_mask = 0x02`, `dar_code = 0`, `macro_cpi = +1`, `micro_si = +1`
 * - Self-audit halt -> `dar_code = 304` (`[E-LANG-0304 | Tryte5 243/0xF3 Halt]`)
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn go_scan_flight_card() -> GoScanFlightCard {                                                                   // | || [C.1] FN_FC     ||
    let ps = go_scan_proof_sheet();                                                                                  // | || [C.1] FC_PS     ||
    GoScanFlightCard {                                                                                               // | || [C.1] FC_0      ||
        baton_mask: if ps.earned_baton != 0 { GO_SCAN_BATON_BIT } else { 0 },                                        // | || [C.1] FC_1      ||
        dar_code: u32::from(ps.escalation_code),                                                                     // | || [C.1] FC_2      ||
        macro_cpi: if ps.validity > 0 { 1 } else { -2 },                                                             // | || [C.1] FC_3      ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_4      ||
        leaf_index: 2,                                                                                               // | || [C.1] FC_5      ||
        reserved: 0,                                                                                                 // | || [C.1] FC_6      ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `go::scan` earns its `0x02` leaf baton cleanly.
 *
 * # Arguments
 * None (evaluates `go_scan_proof_sheet()` once).
 *
 * # Returns
 * `true` when `earned_baton != 0`, else `false`.
 *
 * # Panics & Invariants
 * Non-destructive readiness check; never panics or writes disk.
 *
 * # Diagnostic & DAR Codes
 * Returns `false` whenever `[E-LANG-0304 | Tryte5 243/0xF3 Halt]` trips in Block 4.
 */                                                                                                                  // | || [C.1] DOC_RD    ||
#[must_use]                                                                                                          // | || [C.1] MU_RD     ||
pub fn is_go_scan_ready() -> bool { go_scan_proof_sheet().earned_baton != 0 }                                      // ==| || [C.1] FN_RD     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail Label & Tryte5 Sentinel Projectors | Z=0 PROJECT ]-------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `GoScanFlightCard` onto CPI-/SI Double-Rail labels & Tryte5 sentinel bytes.                | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Wing-7B Go scanner telemetry aligned with Track 0 Tryte5 (`243..246`) & Double-Rail posture.  | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` matchers reverse-walking `Closing <-- Audit` over `(macro_cpi, micro_si)`.          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail & Tryte5 Projection Functions ([STD]) ]------------------------------------------------ | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: `project_go_scan_rail` & `project_go_scan_tryte5` ] - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects [`GoScanFlightCard`] onto its CPI-/SI Double-Rail status label.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`GoScanFlightCard`].
 *
 * # Returns
 * `"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"THROW:ROLLBACK"`, or `"TRIPWIRE:HALT"`.
 *
 * # Panics & Invariants
 * Pure `const fn` matching `(card.macro_cpi, card.micro_si)`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps `-2` -> `[E-LANG-0304 | Tryte5 243/0xF3 Halt]`, `-1` ->
 * `[E-LANG-0301 | Tryte5 244/0xF4 Rollback]`, `0` -> `[W-LANG-0303 | Tryte5 245/0xF5 Await]`.
 */                                                                                                                  // | || [C.2] DOC_RL    ||
#[must_use]                                                                                                          // | || [C.2] MU_RL     ||
pub const fn project_go_scan_rail(card: &GoScanFlightCard) -> &'static str {                                         // | || [C.2] FN_RL     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] RL_MT     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] RL_1      ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] RL_2      ||
        (_, -1) => "THROW:ROLLBACK",                                                                                 // | || [C.2] RL_3      ||
        _ => "TRIPWIRE:HALT",                                                                                        // | || [C.2] RL_4      ||
    }                                                                                                                // | || [C.2] RL_MTE    ||
}                                                                                                                    // | || [C.2] FN_RLE    ||
/**
 * Projects [`GoScanFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`GoScanFlightCard`].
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
pub const fn project_go_scan_tryte5(card: &GoScanFlightCard) -> u8 {                                                 // | || [C.2] FN_T5     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { Tryte5Trunk::Halt.as_u8() }                                      // | || [C.2] T5_H      ||
    else if card.micro_si == -1 { Tryte5Trunk::Rollback.as_u8() }                                                    // | || [C.2] T5_R      ||
    else if card.micro_si == 0 { Tryte5Trunk::Await.as_u8() }                                                        // | || [C.2] T5_A      ||
    else { Tryte5Trunk::Proceed.as_u8() }                                                                          // ==| || [C.2] T5_P      ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Earned Leaf Baton Seal (`0x02`) | Z=0 RECORD ]------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes compile-time sealed baton `GO_SCAN_SEALED = 1` consumed by `verify.rs` & `go/mod.rs`.     | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Enables O(1) earned-baton interlocking across Wing-7B `go/` without recursive runtime audits.       | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Single `pub const u32` locked by Block 4 `A.5` and verified by `go::verify` `A.1`.                  | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Compile-Time Earned Baton Lock ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] BATON   ||
// || | - - [ Group C.3.1.a: `GO_SCAN_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Compile-time earned baton seal confirming Wing-7B `go::scan` (`0x02`) stands sealed.
 *
 * # Value & Invariants
 * Fixed at `1` after Block 4 static calipers verify downward `GO_TYPES_SEALED == 1`, scanner
 * checks, and 12B/16B PODs; read by `go::verify` and `go/mod.rs` in O(1).
 *
 * # Diagnostic & DAR Codes
 * Any non-`1` drift halts downstream compile-time assertions and
 * `[E-LANG-0304 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_SL    ||
pub const GO_SCAN_SEALED: u32 = 1;                                                                                 // ==| || [PIN] SEALED=1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate | Z=0 COMMIT ]---------------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Releases `GO_SCAN_BATON_BIT` (`0x02`) strictly when `card` clears Commit Law invariants.            | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses to release a baton when padding, leaf ordinal, or T4 state drifts (`-1`/`-2`).              | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_go_scan` pure predicate gating `commit_go_scan_baton`.                                  | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Release ([MIN/REQ]) ]------------------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: `can_commit_go_scan` & `commit_go_scan_baton` ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release baton `0x02`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`GoScanFlightCard`].
 *
 * # Returns
 * `true` strictly when `baton_mask == 0x02`, `dar_code == 0`, `macro_cpi > 0`,
 * `micro_si >= 0`, `leaf_index == 2`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Pure `const fn` gating [`commit_go_scan_baton`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal maps to `[E-LANG-0304 | Tryte5 243/0xF3 Halt]` in [`commit_go_scan_baton`].
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_go_scan(card: &GoScanFlightCard) -> bool {                                                   // | || [C.4] FN_CAN    ||
    GO_SCAN_SEALED == 1 && card.baton_mask == GO_SCAN_BATON_BIT && card.dar_code == 0                                // | || [C.4] CAN_1     ||
        && card.macro_cpi > 0 && card.micro_si >= 0 && card.leaf_index == 2 && card.reserved == 0                  // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_go_scan`] before releasing `GO_SCAN_BATON_BIT` (`0x02`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`GoScanFlightCard`] seeking leaf baton release.
 *
 * # Returns
 * `Ok(GO_SCAN_BATON_BIT)` (`0x02`) when all Commit Law invariants pass cleanly.
 *
 * # Errors
 * Returns `Err("E-LANG-0304")` whenever [`can_commit_go_scan`] returns `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal emits `[E-LANG-0304 | Tryte5 243/0xF3 Halt]` (`DIAG_LANG_GO_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_go_scan_baton(card: &GoScanFlightCard) -> Result<u32, &'static str> {                            // | || [C.4] FN_CMT    ||
    if can_commit_go_scan(card) { Ok(GO_SCAN_BATON_BIT) } else { Err("E-LANG-0304") }                              // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes pure-Go scanning cleanly so comments never trigger false CGO or tab errors.     : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Exposes `scan_go_source`, `scan_go_mod`, import & tab scanners (`0x02`).         : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B Go scan (`0x02`) leaf closing with 12B/16B PODs & V2 witness.   : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=operational | t4_state=+1:PROCEED | t4_positions=4       : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ double_rail=true | proof_bound=true | commit_mode=pass_on | witness_states=4 | no_leak=true: || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ audience=tri | schema_tier=standard | third_key=true | subsections=4 | groups=4            : || [C.5] CONTR_3   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Pure-Go CGO, import, tab & `go.mod` scans clear `0x02` baton cleanly.      : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Docstring warning advisory holds cleanly at `0:AWAIT`.                     : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Scanner anomaly isolated before `go::verify` emits report tickets.         : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Downward `GO_TYPES_SEALED` or self-audit trip halts (`E-LANG-0304`).       : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Luke 8:44 (open:WEB) [C104.25[--++0]]                                                    : || [C.5] 3RD_KEY   ||
// ||   :   "came behind him, and touched the fringe of his cloak, and immediately the flow of her blood stopped."      : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
