// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7B Rust Auditor Types Leaf         | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/languages/traditional/rust/types.rs                             | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.languages.traditional.rust.types                    | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.traditional.rust                                   | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7B (`0x0002`) - Rust Auditor Types, Option A Profile & DAR Constants (`0x01`)       | || [M.2] LAYER     ||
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
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck` Wing 7B Rust Capsule)                         | || [M.4] SYSTEM    ||
// || | @role          Define Rust Auditor Identity, Option A Subclass Contracts, Scan PODs & `DIAG_LANG_RUST_*` Codes  | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7B Rust Types Leaf)                          | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(1) stack POD contracts & `16B` Proof Sheet across lib, mod_hub, bin, build & unit_test `.rs`   | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x01 (types) | IDEAL=Rust 2024 Option A | MAX=All Track 0..7 Rust Modules   | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: rust/mod.rs | below: Rungs 1..6 (`0x007F`) | out: rust/scan.rs, rust/verify.rs           | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Strict downward DAG over Rungs 1..6 (`0x007F`); zero sibling language imports.                | || [M.6] INVAR 2   ||
// || |                3. Pins `RUST_AUDITOR_ID`, `RustScanOutcome`, and `DIAG_LANG_RUST_0201..0204` bindings cleanly.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Ezekiel 40:48                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "And he brought me to the porch of the house, and measured each post of the porch, five cubits on this      : || [Z:-1] KJV_TXT  ||
// ||   :    side, and five cubits on that side: and the breadth of the gate was three cubits on this side..."          : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Ezekiel 42:19                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "He turned about to the west side, and measured five hundred reeds with the measuring reed."                : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C88.141[0+-+-]] (Ezekiel 40:48) | [C88.187[+-++0]] (Ezekiel 42:19) dual-witness coordinates   : || [Z:-1] ANCHOR   ||
// ||   : @principle     Every Rust module post and porch is measured cleanly before joining the self-auditing house    : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:fb5d3ea6635bce66226f44d0:8fd7371f098857475dbdc050c2da54aaab201a202feacee3      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Names the clear checklist used to audit Rust files -- plain text, balanced blocks,   : || [M.8] HUMAN     ||
// ||   :     safe memory discipline, and readable multi-line documentation comments.                                   : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Centralizes `RUST_AUDITOR_ID`, `RustFileFlavor`, and `RustScanOutcome` PODs    : || [M.8] INTERMED  ||
// ||   :     shared cleanly between `rust::scan` and `rust::verify` across whole-file and block-unit audits.           : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Wing-7B Rust types leaf (`0x01`) binding `DIAG_LANG_RUST_*`           : || [M.8] ENGINE    ||
// ||   :     (`0201..0204`), 12B FlightCard & 16B ProofSheet PODs strictly downward over Rungs `1..6` (`0x007F`).      : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Rust auditor taxonomy, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Rust Auditor Types & PODs         | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Doc | O.2 Firewall | O.3 Pins | O.4 Types & PODs | O.5 Model | O.6 Gate         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Rust Types Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Wing-7B Rust types leaf (`0x01`) pinning constants, PODs & `DIAG_LANG_RUST_*`.    | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc      : Closed `/*! ... */` docs mapping `DIAG_LANG_RUST_0201..0204`.        | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Firewall   : Admits Rung 1..6 seals & `DIAG_LANG_RUST_*` (`0x007F`).              | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable Leaf Pins : Rev 5, leaf baton `0x01`, auditor ID & Rust class coherence roots.   | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Rust Scan & PODs    : `RustLeafStatus`, `RustScanOutcome`, 12B Card & 16B ProofSheet.      | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Multi-Line Rustdoc Header | Z=0 THRESHOLD ]-----------------------------------------------------+ || [O.1] CRATE_DOC ||
// || | DOC: WHAT - Documents Wing-7B Rust types leaf (`0x01`), scan outcomes & `DIAG_LANG_RUST_0201..0204` codes.      | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Isolates shared Rust enums, PODs, and constants so `rust::scan` and `rust::verify` stay acyclic.    | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A `/*! ... */` header before `// | ||` rail (`<= 96` cols, zero rail pollution).      | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Tri-Audience Module Header & Rust DAR Codes ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Wing-7B (`0x0002`) Rust source auditor types, scan outcome records, and DAR constants.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0201 | Tryte5 244/0xF4 Rollback]`: Bedrock `std::`/`alloc::` import or heap alloc.
 * - `[E-LANG-0202 | Tryte5 244/0xF4 Rollback]`: Cross-block Rust dotted subclass mismatch.
 * - `[W-LANG-0203 | Tryte5 245/0xF5 Await]`: Missing doc comments or framed `///`/`//!` drift.
 * - `[E-LANG-0204 | Tryte5 243/0xF3 Halt]`: Rust self-audit or capsule Proof Sheet failure.
 *
 * # For Everyday Builders & Non-Programmers
 * Sets down the clear data cards used when inspecting `.rs` source files across OmniCode
 * (including `omnicheck` checking its own modules cleanly).
 *
 * # For Systems Programmers & Crate Architects
 * Leaf `0x01` inside `auditors::languages::traditional::rust` strictly downward over Rungs
 * `1..6` (`0x007F`), locking 12-byte Flight Card and 16-byte Proof Sheet `#[repr(C)]` layouts.
 */                                                                                                                  // | || [O.1] DOC_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward-DAG Import Firewall | Z=0 FIREWALL ]----------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits Rung 6 framework seal (`0x007F`) and `DIAG_LANG_RUST_*` error constants cleanly.             | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves strict downward DAG order with zero sibling-language or upward-rung dependencies.         | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports from `crate::error` and `crate::auditors::framework`.                        | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Sealed Downward Imports ([MIN/REQ]) ]-------------------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Framework Seal & Wing-7B Rust Diagnostic Codes ] - - - - - - - - - - - - - - - - - - - - - | || [GRP] O.2.1.a   ||
use crate::auditors::framework::FRAMEWORK_SEALED;                                                                    // | || [O.2] USE_FW    ||
pub use crate::error::{                                                                                              // | || [O.2] USE_DIAG0 ||
    DIAG_LANG_RUST_DOCSTRING_WARN, DIAG_LANG_RUST_GEOMETRY_OR_LEAK, DIAG_LANG_RUST_SELF_AUDIT_HALT,                  // | || [O.2] USE_DIAG1 ||
    DIAG_LANG_RUST_UNSAFE_OR_DEP, OmniDiagCode, Tryte5Trunk,                                                         // | || [O.2] USE_DIAG2 ||
};                                                                                                                 // ==| || [O.2] USE_DIAGE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Leaf Revision, Baton Bit & Identity Pins | Z=0 PINS ]----------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x01`, `RUST_AUDITOR_ID`, and Rust Option A class roots.                   | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives `rust::scan`, `rust::verify`, and `rust::mod` one single source of truth for ABI constants.   | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified statically in Block 4 `A.1` calipers before any scan or audit executes.                    | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Immutable Revision, Leaf Baton & Canonical Identifiers ([MIN/REQ]) ]------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Rev 5, Leaf Baton 0x01, Auditor ID & Class Prefixes ] - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Rust types leaf ABI revision pin (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed to `5u32`; verified statically in Block 4 `A.1` calipers.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Revision drift halts capsule commit.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const RUST_TYPES_INTERFACE_REV: u32 = 5;                                                                       // ==| || [PIN] REV=5     ||
/**
 * Earned intra-capsule baton bit for `traditional::rust::types` (`0x01`).
 *
 * # Value & Invariants
 * Disjoint bit `0x01` rolled by `rust/mod.rs` into capsule mask `0x07`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Missing bit blocks capsule baton.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const RUST_TYPES_BATON_BIT: u32 = 0x01;                                                                        // ==| || [PIN] BIT=0x01  ||
/**
 * Canonical dot-separated identifier for the Rust source structural auditor.
 *
 * # Value & Invariants
 * Stable across `rust/mod.rs`, `lib.rs`, and `tests/`; guaranteed non-empty ASCII.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Empty identifier fails commit law.
 */                                                                                                                  // | || [O.3] DOC_AID   ||
pub const RUST_AUDITOR_ID: &str = "omnicode.track7.validator.omnicheck.auditors.rust_src";                         // ==| || [PIN] AUD_ID    ||
/**
 * Canonical dot-separated module identity constant for `rust::types` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Published to `rust/mod.rs` submodule roster and verified non-empty in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Empty ID fails leaf commit gate.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const RUST_TYPES_MODULE_ID: &str =                                                                               // | || [O.3] MID_DEF   ||
    "omnicode.track7.validator.omnicheck.auditors.languages.traditional.rust.types";                               // ==| || [PIN] MOD_ID    ||
/**
 * Bounded list of valid Rust Option A class roots verified for cross-block subclass coherence.
 *
 * # Value & Invariants
 * Covers all 5 universal blocks (`rust_metadata`..`rust_closing`, `5` roots).
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0202 | Tryte5 244/0xF4 Rollback]`: Cross-block dotted subclass mismatch.
 */                                                                                                                  // | || [O.3] DOC_CLS   ||
pub const RUST_COHERENCE_CLASS_ROOTS: [&str; 5] = [                                                                  // | || [O.3] CLS_DEF   ||
    "rust_metadata", "rust_opening", "rust_body", "rust_audit", "rust_closing",                                      // | || [O.3] CLS_R1    ||
];                                                                                                                 // ==| || [O.3] CLS_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Rust Scan Outcome & C-ABI POD Ontology | Z=0 ONTOLOGY ]------------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `RustLeafStatus`, `RustScanOutcome`, 12B `RustTypesFlightCard` & 16B `RustTypesProofSheet`. | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Decouples pure observation in `rust::scan` from policy emission in `rust::verify` cleanly.          | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(i8)]` status + `#[repr(C)]` 12B/16B PODs pinned in Block 4 `A.1` static assertions.         | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Rust Scan Findings, 12B Flight Card & 16B Proof Sheet Records ([STD]) ]---------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Status Enum, Scan Outcome, 12B Flight Card & 16B Proof Sheet ] - - - - - - - - - - - - - - | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 outcome for `traditional::rust` leaf self-audits and proof sheets (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: All leaf invariants verified cleanly.
 * - `Await (0)`: Standby or partial observation awaiting completion.
 * - `Rollback (-1)`: Recoverable Rust policy or bounds failure.
 * - `Halt (-2)`: Hard ABI caliper or self-audit invariant tripwire.
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` (`1` byte, alignment `1`), pinned statically in Block 4 `A.1`.
 *
 * # Invariants
 * Monotone meet ordering `Halt (-2) < Rollback (-1) < Await (0) < Proceed (+1)`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Hard tripwire status `-2`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum RustLeafStatus {                                                                                            // | || [O.4] ST_DEF    ||
    /**
     * Nominal `+1:PROCEED` leaf verdict: all checks passed cleanly.
     */                                                                                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Balanced `0:AWAIT` leaf verdict: standby or partial state resting cleanly.
     */                                                                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Reject `-1:ROLLBACK` leaf verdict: recoverable Rust rule fault isolated.
     */                                                                                                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Fail-closed `NULL:HALT` leaf verdict (`-2`): hard invariant tripwire tripped.
     */                                                                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Complete comment-safe scan findings produced by `rust::scan` for `rust::verify`.
 *
 * # Fields
 * - `has_docs`: `true` when any configured line or block rustdoc marker appears.
 * - `has_vault_hull`: `true` when Option A `143`-col Sovereign Vault hull beams appear.
 * - `framed_line_doc_lines`: 1-based line numbers where Option A framed `///`/`//!` appears.
 * - `is_bedrock`: `true` when path enters a zero-heap layer outside test-exempt directories.
 * - `bedrock_std_lines`: 1-based non-test line numbers with forbidden `std::`/`alloc::` imports.
 * - `bedrock_heap_lines`: 1-based non-test line numbers with forbidden heap allocations.
 * - `subclass_mismatch`: Optional `(first_blk, first_sub, blk, sub)` cross-block mismatch.
 *
 * # Invariants
 * Pure read-only observation carrier with zero side effects on `CheckReport`.
 *
 * # Diagnostic & DAR Codes
 * Mapped by `rust::verify` onto `DIAG_LANG_RUST_UNSAFE_OR_DEP`,
 * `DIAG_LANG_RUST_GEOMETRY_OR_LEAK`, and `DIAG_LANG_RUST_DOCSTRING_WARN`.
 */                                                                                                                  // | || [O.4] DOC_SCO   ||
#[derive(Clone, Debug, PartialEq, Eq)]                                                                               // | || [O.4] SCO_DRV   ||
pub struct RustScanOutcome {                                                                                         // | || [O.4] SCO_DEF   ||
    /**
     * `true` when at least one configured line or block rustdoc marker appears.
     */                                                                                                              // | || [O.4] SCO_F1    ||
    pub has_docs: bool,                                                                                              // | || [O.4] SCO_DOC   ||
    /**
     * `true` when Option A `143`-col Sovereign Vault hull borders appear.
     */                                                                                                              // | || [O.4] SCO_F2    ||
    pub has_vault_hull: bool,                                                                                        // | || [O.4] SCO_HUL   ||
    /**
     * 1-based lines where framed `///` or `//!` line docstrings ingest trailing rails.
     */                                                                                                              // | || [O.4] SCO_F3    ||
    pub framed_line_doc_lines: Vec<usize>,                                                                           // | || [O.4] SCO_FDOC  ||
    /**
     * `true` when path enters a freestanding zero-heap layer outside test-exempt directories.
     */                                                                                                              // | || [O.4] SCO_F4    ||
    pub is_bedrock: bool,                                                                                            // | || [O.4] SCO_BED   ||
    /**
     * 1-based non-test lines under `bedrock/` importing `std::` or `alloc::`.
     */                                                                                                              // | || [O.4] SCO_F5    ||
    pub bedrock_std_lines: Vec<usize>,                                                                               // | || [O.4] SCO_STD   ||
    /**
     * 1-based non-test lines under `bedrock/` violating `ALLOC_ZERO_HEAP`.
     */                                                                                                              // | || [O.4] SCO_F6    ||
    pub bedrock_heap_lines: Vec<usize>,                                                                              // | || [O.4] SCO_HEAP  ||
    /**
     * First cross-block dotted subclass mismatch as `(first_blk, first_sub, blk, sub)`.
     */                                                                                                              // | || [O.4] SCO_F7    ||
    pub subclass_mismatch: Option<(u8, String, u8, String)>,                                                         // | || [O.4] SCO_SUBM  ||
}                                                                                                                    // | || [O.4] SCO_END   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `rust::types` leaf readiness.
 *
 * # Fields
 * - `baton_mask`: Earned leaf baton (`0x01` when ready, else `0x00`).
 * - `dar_code`: Escalation subcode (`0` clean, `204` halt).
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `leaf_index` / `reserved`: Leaf ordinal (`1`) and zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Invariants
 * `reserved == 0` enforced by Block 5 Commit Law.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Emitted on halt card projection.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct RustTypesFlightCard {                                                                                     // | || [O.4] FC_DEF    ||
    /**
     * Earned intra-capsule baton bitmask (`0x01` when ready, else `0x00`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub baton_mask: u32,                                                                                             // | || [POD] BATON     ||
    /**
     * DAR diagnostic subcode (`0` when clean, `204` on self-audit halt).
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
     * Leaf ordinal inside the Rust capsule (`1` for `types`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub leaf_index: u8,                                                                                              // | || [POD] LEAF      ||
    /**
     * Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized in `rust::types` Block 4.
 *
 * # Fields
 * - `earned_baton`: Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
 * - `criteria_mask`: 4-bit section pass mask (`0x000F` full pass).
 * - `escalation_code`: Zero when clean, else `204` (`E-LANG-0204`).
 * - `sec1_verify..sec4_emerge`: Section 1..4 verdicts (`+1/0/-1/-2`).
 * - `validity` / `soundness` / `t4_verdict` / `reserved`: Formal proof summary and zero pad.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `16` bytes, alignment `4`, zero hidden padding.
 *
 * # Invariants
 * Synthesized once (`1x`) in Block 4 `A.5` and rolled by `rust/mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Non-zero `escalation_code = 204`.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct RustTypesProofSheet {                                                                                     // | || [O.4] PS_DEF    ||
    /**
     * Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Section 1..Section 4 (`0x000F` full pass).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else DAR escalation subcode `204` (`E-LANG-0204`).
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
     * Section 3 class/code invariant verdict (`+1`, `0`, `-1`, or `-2`).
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
// ||   : For Everyday Builders: Names the data cards used when checking Rust `.rs` files cleanly and consistently.     : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Centralizes `RUST_AUDITOR_ID`, `RustScanOutcome`, `RUST_COHERENCE_CLASS_ROOTS`,  : || [O.5] INTERMED  ||
// ||   :   and `DIAG_LANG_RUST_0201..0204` cleanly in one leaf shared by `rust::scan`, `rust::verify`, and `rust::mod`.: || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B Rust types leaf (`0x01`) strictly downward over Rungs `1..6`    : || [O.5] ENGINE    ||
// ||   :   (`0x007F`), locking 12B/16B `#[repr(C)]` POD layouts inside Static Hemisphere X before Block 3 executes.    : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Rust Class Coherence & Status Helpers     | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Class Roots | [B.2] Outcome Helpers | [B.3] Status Gate | [B.4] Contract      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION ]---------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Class Root Lookup   : `is_rust_coherence_class_root` checks 5 Rust Option A roots. | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Outcome Predicates  : `rust_outcome_has_bedrock_fault` summarizes `RustScanOut`.   | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Leaf Status Gate    : `eval_rust_types_status` pure T4 selector (`+1/0/-1/-2`).    | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate    : Operational Rust types boundary + `@body_contract`.          | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Option A Rust Class Coherence Root Lookup | Z=0 COHERENCE ]-----------------------------------+ || [B.1] COHERENCE ||
// || | DOC: WHAT - Validates whether a contract class root belongs to `RUST_COHERENCE_CLASS_ROOTS`.                    | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Anchors cross-block dotted subclass checks across Rust Blocks `1..5` to one canonical list.         | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Zero-allocation lookup across the 5-element `RUST_COHERENCE_CLASS_ROOTS` table.                     | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Rust Dotted Class Root Predicate ([MIN/REQ]) ]----------------------------------------------------- | || [B.1.1] ROOT_FN ||
// || | - - [ Group B.1.1.a: `is_rust_coherence_class_root` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [GRP] B.1.1.a   ||
/**
 * Returns `true` when `root` is one of the 5 canonical Rust Option A block class roots.
 *
 * # Arguments
 * - `root`: Left-hand segment before `.` in a `class=<root>.<sub` or `archetype=<root>.<sub` tag.
 *
 * # Returns
 * `true` if `root` appears in [`RUST_COHERENCE_CLASS_ROOTS`], else `false`.
 *
 * # Panics & Invariants
 * Pure read-only lookup over a fixed 5-entry static slice; never panics or allocates.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0202 | Tryte5 244/0xF4 Rollback]`: Drives cross-block subclass mismatch checks.
 */                                                                                                                  // | || [B.1] DOC_RCR   ||
#[must_use]                                                                                                          // | || [B.1] RCR_MU    ||
pub fn is_rust_coherence_class_root(root: &str) -> bool {                                                            // | || [B.1] FN_RCR    ||
    RUST_COHERENCE_CLASS_ROOTS.contains(&root)                                                                     // ==| || [B.1] RET_RCR   ||
}                                                                                                                    // | || [B.1] FN_RCRE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Rust Scan Outcome Inspection Helpers | Z=0 HELPERS ]----------------------------------------+ || [B.2] HELPERS   ||
// || | DOC: WHAT - Provides pure summary predicates over `RustScanOutcome` without mutating reports.                   | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Gives `rust::verify` and unit tests a single truth for bedrock fault detection.                     | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Inspects `bedrock_std_lines` and `bedrock_heap_lines` in O(1) without cloning.                      | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Bedrock Fault Summary Predicate ([MIN/REQ]) ]------------------------------------------------------ | || [B.2.1] HLP_FNS ||
// || | - - [ Group B.2.1.a: `rust_outcome_has_bedrock_fault` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [GRP] B.2.1.a   ||
/**
 * Returns `true` when `outcome` recorded any bedrock `std::`/`alloc::` import or heap allocation.
 *
 * # Arguments
 * - `outcome`: Borrowed [`RustScanOutcome`] produced by `rust::scan::scan_rust_source`.
 *
 * # Returns
 * `true` if either `bedrock_std_lines` or `bedrock_heap_lines` is non-empty, else `false`.
 *
 * # Panics & Invariants
 * Pure O(1) slice emptiness check; never panics or allocates.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0201 | Tryte5 244/0xF4 Rollback]`: Indicates bedrock `no_std` or heap violations.
 */                                                                                                                  // | || [B.2] DOC_BF    ||
#[must_use]                                                                                                          // | || [B.2] BF_MU     ||
pub fn rust_outcome_has_bedrock_fault(outcome: &RustScanOutcome) -> bool {                                           // | || [B.2] FN_BF     ||
    !outcome.bedrock_std_lines.is_empty() || !outcome.bedrock_heap_lines.is_empty()                                // ==| || [B.2] RET_BF    ||
}                                                                                                                    // | || [B.2] FN_BFE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Leaf Readiness Status Selector | Z=0 SELECTOR ]-----------------------------------------------+ || [B.3] SELECTOR  ||
// || | DOC: WHAT - Translates revision caliper and runtime check flags into `RustLeafStatus`.                          | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `rust::types` proof-sheet evaluation deterministic and fail-closed on revision drift.         | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` returning `Halt` on bad rev, `Proceed` when ready, else `Rollback`.                 | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Pure Types-Leaf Status Evaluator ([STD]) ]--------------------------------------------------------- | || [B.3.1] EVAL_FN ||
// || | - - [ Group B.3.1.a: `eval_rust_types_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [GRP] B.3.1.a   ||
/**
 * Evaluates [`RustLeafStatus`] for `rust::types` from ABI revision and self-check status.
 *
 * # Arguments
 * - `rev`: Observed leaf interface revision (expected `RUST_TYPES_INTERFACE_REV == 5`).
 * - `ready`: `true` when all static tables and helper probes hold cleanly.
 *
 * # Returns
 * [`RustLeafStatus::Halt`] when `rev != RUST_TYPES_INTERFACE_REV`, [`RustLeafStatus::Proceed`]
 * when `ready` holds, else [`RustLeafStatus::Rollback`].
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics and performs zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Returned on revision mismatch.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] EV_MU     ||
pub const fn eval_rust_types_status(rev: u32, ready: bool) -> RustLeafStatus {                                       // | || [B.3] FN_EV     ||
    if rev != RUST_TYPES_INTERFACE_REV { return RustLeafStatus::Halt; }                                              // | || [B.3] EV_HALT   ||
    if ready { RustLeafStatus::Proceed } else { RustLeafStatus::Rollback }                                         // ==| || [B.3] EV_RET    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Keeps Rust checking rules consistent across source, hub, binary, and test files.       : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Exposes `is_rust_coherence_class_root`, `rust_outcome_has_bedrock_fault`, and    : || [B.4] INTERMED  ||
// ||   :   `eval_rust_types_status` with zero heap allocation across the Rust capsule.                                 : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B Rust types leaf (`0x01`) providing pure O(1) taxonomy helpers   : || [B.4] ENGINE    ||
// ||   :   consumed strictly downward by `rust::scan` (`0x02`) and `rust::verify` (`0x04`).                            : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true | zero_unsafe=true : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Rust Types 4x4 Bench    | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Rust Types 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]------------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.lib : Wing-7B Rust types leaf (`0x01`) 4x4 proof bench, ABI calipers & DAR map.            | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 compile-time calipers locking Rung 6, Rev 5, `0x01`, roots & 12B/16B PODs. | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `rust_types_self_audit` verifying class roots and `DIAG_LANG_RUST_*` codes.  | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `rust_types_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP`.            | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section inline `#[cfg(test)]` suite verifying roots, outcomes & `0x01`.    | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `rust_types_proof_sheet` (16B POD, 1x eval -> `0x01`).            | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`AUDIT --> CLOSING`).                  | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED (0x01) | 0:AWAIT (Standby) | -1:ROLLBACK (Bad root) | NULL:HALT (E-LANG-0204).         | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (6 Compile-Time ABI Calipers) | Z=0 CALIBERS ]------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks `FRAMEWORK_SEALED == 1`, Rev 5, baton `0x01`, 5 roots, and exact 12B/16B POD layouts.         | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero-cost compile-time calipers catch Rust leaf ABI drift before runtime.                           | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Six `const _: () = assert!(...)` assertions verified on every build.                                | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Interlock, Baton Bit & C-ABI Layout Assertions ([MIN/REQ]) ]-------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Zero-Cost Compile-Time Rust Types Calipers ] - - - - - - - - - - - - - - - - - - - - - | || [GRP] A.1.1.a   ||
const _: () = assert!(FRAMEWORK_SEALED == 1);                                                                      // ==| || [A.1] FW_PIN    ||
const _: () = assert!(RUST_TYPES_INTERFACE_REV == 5 && RUST_TYPES_BATON_BIT == 0x01);                              // ==| || [A.1] REV_PIN   ||
const _: () = assert!(RUST_COHERENCE_CLASS_ROOTS.len() == 5 && !RUST_AUDITOR_ID.is_empty());                       // ==| || [A.1] TBL_PIN   ||
const _: () = assert!(core::mem::size_of::<RustLeafStatus>() == 1);                                                // ==| || [A.1] ENM_PIN   ||
const _: () = assert!(core::mem::size_of::<RustTypesFlightCard>() == 12);                                          // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<RustTypesProofSheet>() == 16);                                          // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (In-Memory Root & Code Self-Audit) | Z=0 RUNTIME PROBE ]-------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Validates Rust Option A class roots, bedrock outcome helper, and `DIAG_LANG_RUST_*` subcodes.       | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures `rust::scan` and `rust::verify` share verified taxonomy tables at startup.                  | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure read-only in-memory probes returning `Err("[E-LANG-0204] ...")` on any predicate drift.        | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive Rust Types Self-Audit ([MIN/REQ]) ]------------------------------------------------ | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: `rust_types_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Executes a non-destructive self-audit verifying Rust class roots and DAR diagnostic codes.
 *
 * # Arguments
 * None (runs pure in-memory root lookup and subcode assertions).
 *
 * # Returns
 * `Ok(())` when all 5 Rust class roots and `DIAG_LANG_RUST_0201..0204` codes hold.
 *
 * # Errors
 * Returns `Err("[E-LANG-0204] ...")` if any class root or diagnostic subcode drifts.
 *
 * # Panics & Invariants
 * Pure in-memory probe with zero filesystem writes; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]` (`DIAG_LANG_RUST_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn rust_types_self_audit() -> Result<(), &'static str> {                                                         // | || [A.2] FN_SA     ||
    if !is_rust_coherence_class_root("rust_metadata")                                                                // | || [A.2] SA_C1     ||
        || !is_rust_coherence_class_root("rust_closing")                                                             // | || [A.2] SA_C2     ||
        || is_rust_coherence_class_root("c_metadata")                                                                // | || [A.2] SA_C3     ||
        || DIAG_LANG_RUST_UNSAFE_OR_DEP.subcode != 201                                                               // | || [A.2] SA_C4     ||
        || DIAG_LANG_RUST_GEOMETRY_OR_LEAK.subcode != 202                                                            // | || [A.2] SA_C5     ||
        || DIAG_LANG_RUST_DOCSTRING_WARN.subcode != 203                                                              // | || [A.2] SA_C6     ||
        || DIAG_LANG_RUST_SELF_AUDIT_HALT.subcode != 204                                                             // | || [A.2] SA_C7     ||
    {                                                                                                                // | || [A.2] SA_ERR0   ||
        return Err("[E-LANG-0204] rust::types self-audit failed: class root or DAR table drifted");                  // | || [A.2] SA_ERR1   ||
    }                                                                                                                // | || [A.2] SA_ERRE   ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Signal Triad Gate & DAR Map | AUDIT --> CLOSING ]-----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `rust_types_triad_gate` over revision caliper and publishes 4-Signal Quad + O(1) `DAR_MAP`.    | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) whenever self-audit breaks before releasing `rust::types` baton `0x01`.       | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `rust_types_self_audit()` and `eval_rust_types_status(rev, ok)` cleanly.                   | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `rust_types_triad_gate` & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the live Signal Triad gate for `rust::types` against ABI revision `rev`.
 *
 * # Arguments
 * - `rev`: Observed leaf ABI revision (expected `RUST_TYPES_INTERFACE_REV == 5`).
 *
 * # Returns
 * [`RustLeafStatus::Halt`] when self-audit fails or `rev != 5`, else [`RustLeafStatus::Proceed`].
 *
 * # Panics & Invariants
 * Fails closed before classifying `rev` if [`rust_types_self_audit`] fails; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]` on self-audit or revision failure.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn rust_types_triad_gate(rev: u32) -> RustLeafStatus {                                                           // | || [A.3] FN_TG     ||
    if rust_types_self_audit().is_err() { return RustLeafStatus::Halt; }                                             // | || [A.3] TG_HL     ||
    eval_rust_types_status(rev, true)                                                                              // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Rust Types Signal Semantics                         | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_pins_12B@R20 | A.2=types_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5             | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Ontological Unit Suite | Z=0 UNIT_TESTS ]----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline `#[cfg(test)]` tests verifying roots, outcome helpers, Proof Sheet & `0x01` commit.   | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Rust taxonomy verified independently of comment scanner and policy verifier leaves.           | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test symbols leak into Blocks 2, 3, or 5.              | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline Rust Types Unit Tests ([STD]) ]------------------------------------------------ | || [A.4.1] UNIT    ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW_IT  ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUP   ||
    /**
     * Section 1 (`Always Pass`) inline test verifying all 5 Rust class coherence roots.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when all 5 Option A Rust block class roots match accurately.
     *
     * # Panics & Invariants
     * Panics via `assert!` if any Rust class root mapping regresses.
     *
     * # Diagnostic & DAR Codes
     * Confirms baseline `+1:PROCEED` class root taxonomy.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_rust_types_sec1_always_pass_class_roots() {                                                              // | || [A.4] T1_FN     ||
        assert!(RUST_COHERENCE_CLASS_ROOTS.iter().all(|r| is_rust_coherence_class_root(r)));                         // | || [A.4] T1_1      ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test verifying fail-closed revision and unknown roots.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when bad revisions halt and non-Rust roots return `false`.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on revision guard bypass.
     *
     * # Diagnostic & DAR Codes
     * Verifies `[E-LANG-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]` fail-closed enforcement.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_rust_types_sec2_never_fail_bad_rev_and_root() {                                                          // | || [A.4] T2_FN     ||
        assert_eq!(rust_types_triad_gate(0), RustLeafStatus::Halt);                                                  // | || [A.4] T2_1      ||
        let rb = eval_rust_types_status(RUST_TYPES_INTERFACE_REV, false);                                            // | || [A.4] T2_2A     ||
        assert_eq!(rb, RustLeafStatus::Rollback);                                                                    // | || [A.4] T2_2B     ||
        assert!(!is_rust_coherence_class_root("go_opening"));                                                        // | || [A.4] T2_3      ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test checking bedrock fault helper and DAR subcodes.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `rust_outcome_has_bedrock_fault` reacts to std/heap lines and subcodes match.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` if outcome summary or DAR subcode drifts.
     *
     * # Diagnostic & DAR Codes
     * Locks `[E-LANG-0201..0204]` diagnostic subcode invariants.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_rust_types_sec3_invariants_outcome_and_codes() {                                                         // | || [A.4] T3_FN     ||
        let clean = RustScanOutcome {                                                                                // | || [A.4] T3_CL0    ||
            has_docs: true, has_vault_hull: false, framed_line_doc_lines: vec![], is_bedrock: true,                  // | || [A.4] T3_CL1    ||
            bedrock_std_lines: vec![], bedrock_heap_lines: vec![], subclass_mismatch: None,                          // | || [A.4] T3_CL2    ||
        };                                                                                                           // | || [A.4] T3_CLE    ||
        let mut dirty = clean.clone();                                                                               // | || [A.4] T3_DR0    ||
        dirty.bedrock_heap_lines.push(12);                                                                           // | || [A.4] T3_DR1    ||
        assert!(!rust_outcome_has_bedrock_fault(&clean));                                                            // | || [A.4] T3_1      ||
        assert!(rust_outcome_has_bedrock_fault(&dirty));                                                             // | || [A.4] T3_2      ||
        assert_eq!(DIAG_LANG_RUST_UNSAFE_OR_DEP.subcode, 201);                                                       // | || [A.4] T3_3      ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying 16B Proof Sheet and `0x01` commit gate.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `rust_types_proof_sheet` sets `0x000F`, readiness holds, and commit clears.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` if Proof Sheet baton or Commit Law fails.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x01` release without `[E-LANG-0204 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_rust_types_sec4_emergence_proof_sheet_and_commit() {                                                     // | || [A.4] T4_FN     ||
        let ps = rust_types_proof_sheet();                                                                           // | || [A.4] T4_PS     ||
        let card = rust_types_flight_card();                                                                         // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_rust_types_ready());                                                                              // | || [A.4] T4_RD     ||
        assert_eq!(commit_rust_types_baton(&card), Ok(RUST_TYPES_BATON_BIT));                                        // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `RustTypesProofSheet` evaluating Sec 1..Sec 4 once (`1x`) & releasing `0x01`.       | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `rust/mod.rs` verify `rust::types` in O(1) without cascading re-evaluations.                   | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `rust_types_flight_card` and `is_rust_types_ready`.                          | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `rust_types_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - - - - - | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `rust::types` criteria once (`1x`) and synthesizes a 16-byte [`RustTypesProofSheet`].
 *
 * # Arguments
 * None (evaluates compiled static pins and [`rust_types_self_audit`] in a single pass).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`RustTypesProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x01` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 204` (`[E-LANG-0204 | Tryte5 243/0xF3 Halt]`) on failure.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn rust_types_proof_sheet() -> RustTypesProofSheet {                                                             // | || [A.5] FN_PS     ||
    let s1: i8 = if FRAMEWORK_SEALED == 1 && RUST_TYPES_INTERFACE_REV == 5 { 1 } else { -2 };                        // | || [A.5] PS_S1     ||
    let s2: i8 = if rust_types_self_audit().is_ok() { 1 } else { -2 };                                               // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 {                                                                                        // | || [A.5] PS_S3A    ||
        eval_rust_types_status(RUST_TYPES_INTERFACE_REV, true) as i8                                                 // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3E    ||
    let s4: i8 = if s1 == 1 && s2 == 1 && RUST_TYPES_SEALED == 1 { s3 } else { -2 };                                 // | || [A.5] PS_S4     ||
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
        (RUST_TYPES_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                             // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    RustTypesProofSheet {                                                                                            // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RETE   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms Rust check labels and error codes stay true before scanning starts.           : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks 6 compile-time calipers, self-audit, 4 unit tests & 16B Proof Sheet.       : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B Rust types leaf (`0x01`) `rust_audit.lib` bench releasing       : || [A.6] ENGINE    ||
// ||   :   `0x01` strictly when all 5 class roots & 4 `DIAG_LANG_RUST_*` codes hold (`no_leak=true`).                  : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    Readiness & Card : `rust_types_flight_card` & `is_rust_types_ready`.                          | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] Double-Rail/T5   : `project_rust_types_rail` & `project_rust_types_tryte5`.                   | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  Earned Baton     : `RUST_TYPES_SEALED = 1` & Proof Card reconciliation (`0x01`).              | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  Commit Gate      : `can_commit_rust_types` & `commit_rust_types_baton`.                       | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] 4 States & 3rd   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live Readiness & 12B Flight Card Synthesizer | Z=0 PLAY ]--------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12B `RustTypesFlightCard` via 1x `rust_types_proof_sheet` & exposes leaf readiness.     | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero double-eval: Flight Card reads `ProofSheet` once (`1x`) and maps its verdict onto both rails.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only constructors returning exact 12B POD and boolean readiness predicate.                    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `rust_types_flight_card` & `is_rust_types_ready` ([MIN/REQ]) ]------------------------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: 1x Flight Card & Readiness Predicate ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes the 12-byte [`RustTypesFlightCard`] by evaluating [`rust_types_proof_sheet`]
 * once (`1x`).
 *
 * # Arguments
 * None (evaluates Block 4 `rust_types_proof_sheet()` once cleanly).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`RustTypesFlightCard`] carrying `baton_mask`, `dar_code`,
 * CPI-/SI rails, `leaf_index = 1`, and zero `reserved`.
 *
 * # Panics & Invariants
 * Single-pass zero-heap synthesis avoiding double evaluation of Block 4 checks; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Valid proof -> `baton_mask = 0x01`, `dar_code = 0`, `macro_cpi = +1`, `micro_si = +1`
 * - Self-audit halt -> `dar_code = 204` (`[E-LANG-0204 | Tryte5 243/0xF3 Halt]`)
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn rust_types_flight_card() -> RustTypesFlightCard {                                                             // | || [C.1] FN_FC     ||
    let ps = rust_types_proof_sheet();                                                                               // | || [C.1] FC_PS     ||
    RustTypesFlightCard {                                                                                            // | || [C.1] FC_0      ||
        baton_mask: if ps.earned_baton != 0 { RUST_TYPES_BATON_BIT } else { 0 },                                     // | || [C.1] FC_1      ||
        dar_code: u32::from(ps.escalation_code),                                                                     // | || [C.1] FC_2      ||
        macro_cpi: if ps.validity > 0 { 1 } else { -2 },                                                             // | || [C.1] FC_3      ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_4      ||
        leaf_index: 1,                                                                                               // | || [C.1] FC_5      ||
        reserved: 0,                                                                                                 // | || [C.1] FC_6      ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `rust::types` earns its `0x01` leaf baton cleanly.
 *
 * # Arguments
 * None (evaluates `rust_types_proof_sheet()` once).
 *
 * # Returns
 * `true` when `earned_baton != 0`, else `false`.
 *
 * # Panics & Invariants
 * Non-destructive readiness check; never panics or writes disk.
 *
 * # Diagnostic & DAR Codes
 * Returns `false` whenever `[E-LANG-0204 | Tryte5 243/0xF3 Halt]` trips in Block 4.
 */                                                                                                                  // | || [C.1] DOC_RD    ||
#[must_use]                                                                                                          // | || [C.1] MU_RD     ||
pub fn is_rust_types_ready() -> bool { rust_types_proof_sheet().earned_baton != 0 }                                // ==| || [C.1] FN_RD     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail Label & Tryte5 Sentinel Projectors | Z=0 PROJECT ]-------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `RustTypesFlightCard` onto CPI-/SI Double-Rail labels & Tryte5 sentinel bytes.             | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Wing-7B Rust telemetry aligned with Track 0 Tryte5 (`243..246`) & CPI-SI Double-Rail labels.  | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` matchers reverse-walking `Closing <-- Audit` over `(macro_cpi, micro_si)`.          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail & Tryte5 Projection Functions ([STD]) ]------------------------------------------------ | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: `project_rust_types_rail` & `project_rust_types_tryte5` ] - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects [`RustTypesFlightCard`] onto its CPI-/SI Double-Rail status label.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`RustTypesFlightCard`].
 *
 * # Returns
 * `"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"THROW:ROLLBACK"`, or `"TRIPWIRE:HALT"`.
 *
 * # Panics & Invariants
 * Pure `const fn` matching `(card.macro_cpi, card.micro_si)`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps `-2` -> `[E-LANG-0204 | Tryte5 243/0xF3 Halt]`, `-1` ->
 * `[E-LANG-0201 | Tryte5 244/0xF4 Rollback]`, `0` -> `[W-LANG-0203 | Tryte5 245/0xF5 Await]`.
 */                                                                                                                  // | || [C.2] DOC_RL    ||
#[must_use]                                                                                                          // | || [C.2] MU_RL     ||
pub const fn project_rust_types_rail(card: &RustTypesFlightCard) -> &'static str {                                   // | || [C.2] FN_RL     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] RL_MT     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] RL_1      ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] RL_2      ||
        (_, -1) => "THROW:ROLLBACK",                                                                                 // | || [C.2] RL_3      ||
        _ => "TRIPWIRE:HALT",                                                                                        // | || [C.2] RL_4      ||
    }                                                                                                                // | || [C.2] RL_MTE    ||
}                                                                                                                    // | || [C.2] FN_RLE    ||
/**
 * Projects [`RustTypesFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`RustTypesFlightCard`].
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
pub const fn project_rust_types_tryte5(card: &RustTypesFlightCard) -> u8 {                                           // | || [C.2] FN_T5     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { Tryte5Trunk::Halt.as_u8() }                                      // | || [C.2] T5_H      ||
    else if card.micro_si == -1 { Tryte5Trunk::Rollback.as_u8() }                                                    // | || [C.2] T5_R      ||
    else if card.micro_si == 0 { Tryte5Trunk::Await.as_u8() }                                                        // | || [C.2] T5_A      ||
    else { Tryte5Trunk::Proceed.as_u8() }                                                                          // ==| || [C.2] T5_P      ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Earned Leaf Baton Seal (`0x01`) | Z=0 RECORD ]------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes compile-time sealed baton `RUST_TYPES_SEALED = 1` consumed by `scan.rs`, `verify` & hub.  | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Enables O(1) earned-baton interlocking across Wing-7B `rust/` without recursive runtime audits.     | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Single `pub const u32` locked by Block 4 `A.5` and verified by `rust::scan` `A.1`.                  | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Compile-Time Earned Baton Lock ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] BATON   ||
// || | - - [ Group C.3.1.a: `RUST_TYPES_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/**
 * Compile-time earned baton seal confirming Wing-7B `rust::types` (`0x01`) stands sealed.
 *
 * # Value & Invariants
 * Fixed at `1` after Block 4 static calipers verify all 10 class roots, 4 DAR codes, and
 * 12B/16B PODs; read by `rust::scan`, `rust::verify`, and `rust/mod.rs` in O(1).
 *
 * # Diagnostic & DAR Codes
 * Any non-`1` drift halts downstream compile-time assertions and
 * `[E-LANG-0204 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_SL    ||
pub const RUST_TYPES_SEALED: u32 = 1;                                                                              // ==| || [PIN] SEALED=1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate | Z=0 COMMIT ]---------------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Releases `RUST_TYPES_BATON_BIT` (`0x01`) strictly when `card` clears Commit Law invariants.         | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses to release a baton when padding, leaf ordinal, or T4 state drifts (`-1`/`-2`).              | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_rust_types` pure predicate gating `commit_rust_types_baton`.                            | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Release ([MIN/REQ]) ]------------------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: `can_commit_rust_types` & `commit_rust_types_baton` ] - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release baton `0x01`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`RustTypesFlightCard`].
 *
 * # Returns
 * `true` strictly when `baton_mask == 0x01`, `dar_code == 0`, `macro_cpi > 0`,
 * `micro_si >= 0`, `leaf_index == 1`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Pure `const fn` gating [`commit_rust_types_baton`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal maps to `[E-LANG-0204 | Tryte5 243/0xF3 Halt]` in [`commit_rust_types_baton`].
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_rust_types(card: &RustTypesFlightCard) -> bool {                                             // | || [C.4] FN_CAN    ||
    RUST_TYPES_SEALED == 1 && card.baton_mask == RUST_TYPES_BATON_BIT && card.dar_code == 0                          // | || [C.4] CAN_1     ||
        && card.macro_cpi > 0 && card.micro_si >= 0 && card.leaf_index == 1 && card.reserved == 0                  // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_rust_types`] before releasing `RUST_TYPES_BATON_BIT` (`0x01`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`RustTypesFlightCard`] seeking leaf baton release.
 *
 * # Returns
 * `Ok(RUST_TYPES_BATON_BIT)` (`0x01`) when all Commit Law invariants pass cleanly.
 *
 * # Errors
 * Returns `Err("E-LANG-0204")` whenever [`can_commit_rust_types`] returns `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal emits `[E-LANG-0204 | Tryte5 243/0xF3 Halt]` (`DIAG_LANG_RUST_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_rust_types_baton(card: &RustTypesFlightCard) -> Result<u32, &'static str> {                      // | || [C.4] FN_CMT    ||
    if can_commit_rust_types(card) { Ok(RUST_TYPES_BATON_BIT) } else { Err("E-LANG-0204") }                        // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes Rust auditor types cleanly so every crate file starts on consistent ground.     : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Exposes 10 Rust class roots, 4 `DIAG_LANG_RUST_*` codes & `0x01` baton.          : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B Rust types (`0x01`) leaf closing with 12B/16B PODs & witness.   : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=operational | t4_state=+1:PROCEED | t4_positions=4       : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ double_rail=true | proof_bound=true | commit_mode=pass_on | witness_states=4 | no_leak=true: || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ audience=tri | schema_tier=standard | third_key=true | subsections=4 | groups=4            : || [C.5] CONTR_3   ||
// ||   : - witness_proceed  (+1:PROCEED)  : All 10 class roots & 4 DAR codes clear `0x01` baton cleanly.               : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Advisory Rust docstring posture resting calmly at `0:AWAIT`.               : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Class root anomaly isolated before downstream scanning runs.               : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Rung-6 interlock or self-audit trip stops fail-closed (`E-LANG-0204`).     : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Mark 14:31 (open:WEB) [C102.7[---+0]]                                                    : || [C.5] 3RD_KEY   ||
// ||   :   "But he spoke all the more, "If I must die with you, I will not deny you." They all said the same thing."   : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
