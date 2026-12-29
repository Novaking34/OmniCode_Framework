// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7B Makefile Auditor Types Leaf     | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/languages/traditional/makefile/types.rs                         | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.languages.traditional.makefile.types                | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.traditional.makefile                               | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7B (`0x0020`) - Makefile Auditor Types, Hub/Forwarder Classes & DAR Codes (`0x01`)  | || [M.2] LAYER     ||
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
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck` Wing 7B Makefile Capsule)                     | || [M.4] SYSTEM    ||
// || | @role          Define Makefile Auditor Identity, Hub vs Forwarder Classes, Scan PODs & `DIAG_LANG_MAKE_*`       | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7B Makefile Types Leaf)                      | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(1) stack POD contracts & `16B` Proof Sheet across root forwarder, hub & `*.mk` prefabs         | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x01 (types) | IDEAL=Hub + Forwarder | MAX=V2-Sealed GNU Makefiles          | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: makefile/mod.rs | below: Rungs 1..6 (`0x007F`) | out: makefile/scan.rs, verify.rs        | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Strict downward DAG over Rungs 1..6 (`0x007F`); zero sibling language imports.                | || [M.6] INVAR 2   ||
// || |                3. Pins `MAKEFILE_AUDITOR_ID`, `MakefileClass`, `MakefileScanOutcome`, and `DIAG_LANG_MAKE_*`.   | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Ezekiel 3:6                                                                                    : || [Z:-1] KJV (0)  ||
// ||   :   "Not to many people of a strange speech and of an hard language, whose words thou canst not understand.     : || [Z:-1] KJV_TXT  ||
// ||   :    Surely, had I sent thee to them, they would have hearkened unto thee."                                     : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web 1 Corinthians 14:18                                                                            : || [Z:-1] WEB (+1) ||
// ||   :   "I thank my God, I speak with other languages more than you all."                                           : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C84.96[0-0+-]] (Ezekiel 3:6) | [C118.22[--+00]] (1 Corinthians 14:18) dual-witness anchor     : || [Z:-1] ANCHOR   ||
// ||   : @principle     Plain Makefile class contracts make every workspace command verb unmistakable and tab-safe     : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:1e8d7554b42c952a2a30ef75:33cf8f35a71071c6aea877d559c658489210c8c74f43eba5      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Lists the clear shop standards for GNU Makefiles -- explicit recipe prefixes, zero   : || [M.8] HUMAN     ||
// ||   :     hidden tab bugs, zero Python commands, and clean separation between hub and root forwarder.               : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Centralizes `MAKEFILE_AUDITOR_ID`, `MakefileClass`, `MakefileScanOutcome`,     : || [M.8] INTERMED  ||
// ||   :     and forbidden-Python token tables shared cleanly between `makefile::scan` and `makefile::verify`.         : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Wing-7B Makefile types leaf (`0x01`) binding `DIAG_LANG_MAKE_*`       : || [M.8] ENGINE    ||
// ||   :     (`0601..0604`), 12B FlightCard & 16B ProofSheet PODs strictly downward over Rungs `1..6` (`0x007F`).      : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, GNU Makefile taxonomy, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Makefile Types & Lexical Guards   | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Doc | O.2 Firewall | O.3 Pins | O.4 PODs | O.5 Model | O.6 Gate                 || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Makefile Types Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Wing-7B Makefile types leaf (`0x01`) pinning scan outcomes, helpers & PODs.       | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc      : Closed inner module rustdoc mapping GNU Makefile types & DAR codes.  | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Firewall   : Admits `BTreeSet`, Rung 1 `error`, and Rung 6 `FRAMEWORK_SEALED`.    | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable Leaf Pins : Rev 5, leaf baton `0x01`, `MAKEFILE_AUDITOR_ID`, `MAKEFILE_TYPES*`.  | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Makefile & POD Types: `MakefileLeafStatus`, `MakefileScanOutcome`, 12B/16B PODs.           | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Multi-Line Rustdoc Header | Z=0 THRESHOLD ]-----------------------------------------------------+ || [O.1] CRATE_DOC ||
// || | DOC: WHAT - Documents Wing-7B Makefile types leaf (`0x01`), scan outcomes, lexical guards & DAR code bindings.  | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps GNU Make lexical helpers and scan carriers separate from report emission in `verify`.         | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A inner module rustdoc before `// | ||` rail (`<= 96` cols, zero rail pollution).     | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: `makefile::types` Crate Module Docstring ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Wing-7B Makefile types leaf (`0x01`) defining GNU Make scan outcomes, quote-safe Python
 * invocation guards, literal rule-target extractors, and zero-padding Flight/Proof PODs.
 *
 * # Architectural Role
 * Sits strictly beneath `makefile::scan` (`0x02`), `makefile::verify` (`0x04`), and
 * `makefile/mod.rs` (`0x0020`), grounding V2-sealed Makefile auditing on Rung 1 DAR codes.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0601 | Tryte5 244/0xF4 Rollback]`: `DIAG_LANG_MAKE_RECIPE_OR_TAB`
 * - `[E-LANG-0602 | Tryte5 244/0xF4 Rollback]`: `DIAG_LANG_MAKE_CLASS_OR_FORWARD`
 * - `[E-LANG-0603 | Tryte5 244/0xF4 Rollback]`: `DIAG_LANG_MAKE_PHONY_OR_SHELL`
 * - `[E-LANG-0604 | Tryte5 243/0xF3 Halt]`: `DIAG_LANG_MAKE_SELF_AUDIT_HALT`
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward Firewall Imports (Rungs 1..6 Only) | Z=0 FIREWALL ]-------------------------------------------+ || [O.2] IMPORTS   ||
// || | DOC: WHAT - Imports `BTreeSet`, `FRAMEWORK_SEALED`, and `DIAG_LANG_MAKE_*` diagnostic codes.                    | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Prevents upward or sibling cycles into `scan`, `verify`, `cmake`, or Rung 8 `track`.                | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Named imports strictly from `std::collections`, `crate::auditors::framework`, and `crate::error`.   | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Approved Downward Crate Imports ([MIN/REQ]) ]------------------------------------------------------ | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Rung 1..6 Types & `DIAG_LANG_MAKE_*` Imports ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::collections::BTreeSet;                                                                                      // | || [O.2] USE_SET   ||
use crate::auditors::framework::FRAMEWORK_SEALED;                                                                    // | || [O.2] USE_FW    ||
pub use crate::error::{                                                                                              // | || [O.2] USE_DIAG0 ||
    DIAG_LANG_MAKE_CLASS_OR_FORWARD, DIAG_LANG_MAKE_PHONY_OR_SHELL, DIAG_LANG_MAKE_RECIPE_OR_TAB,                    // | || [O.2] USE_DIAG1 ||
    DIAG_LANG_MAKE_SELF_AUDIT_HALT, OmniDiagCode, Tryte5Trunk,                                                       // | || [O.2] USE_DIAG2 ||
};                                                                                                                 // ==| || [O.2] USE_DIAGE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Leaf Revision, Baton Bit & Identity Pins | Z=0 PINS ]----------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x01`, `MAKEFILE_AUDITOR_ID`, and `MAKEFILE_TYPES_MODULE_ID`.              | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Preserves exact canonical `MAKEFILE_AUDITOR_ID` registered in `ACTIVE_AUDITORS` (`18`).             | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Compile-time constants pinned statically in Block 4 `A.1` calipers.                                 | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Immutable Revision, Leaf Baton & Module Identifiers ([MIN/REQ]) ]---------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Rev 5, Baton `0x01` & Module Identity Constants ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Interface revision pin locked to Rev 5 for Wing-7B `makefile::types`.
 *
 * # Value & Invariants
 * Fixed at `5`; mismatched revisions trigger `MakefileLeafStatus::Halt` in Block 3.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0604 | Tryte5 243/0xF3 Halt]`: Revision drift halts leaf commit gate.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const MAKEFILE_TYPES_INTERFACE_REV: u32 = 5;                                                                   // ==| || [PIN] REV=5     ||
/**
 * Intra-capsule baton bit earned by `makefile::types` (`0x01`) within `0x07` Makefile closure.
 *
 * # Value & Invariants
 * Bit `0x01` OR-combined with `makefile::scan` (`0x02`) and `makefile::verify` (`0x04`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0604 | Tryte5 243/0xF3 Halt]`: Withheld whenever Proof Sheet validity drops.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const MAKEFILE_TYPES_BATON_BIT: u32 = 0x01;                                                                    // ==| || [PIN] BIT=0x01  ||
/**
 * Canonical module identifier for the Wing-7B Makefile types leaf.
 *
 * # Value & Invariants
 * Matches Block 1 `@id`; verified non-empty in Block 4 static calipers.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0604 | Tryte5 243/0xF3 Halt]`: Empty identifier fails hub roster audit.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const MAKEFILE_TYPES_MODULE_ID: &str =                                                                           // | || [O.3] MID_0     ||
    "omnicode.track7.validator.omnicheck.auditors.makefile.types";                                                 // ==| || [PIN] MOD_ID    ||
/**
 * Canonical auditor identifier registered in `ACTIVE_AUDITORS` for GNU Makefile auditing.
 *
 * # Value & Invariants
 * Fixed backward-compatible identity string re-exported verbatim by `makefile/mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0604 | Tryte5 243/0xF3 Halt]`: Identity mismatch breaks Track 7 registry parity.
 */                                                                                                                  // | || [O.3] DOC_AID   ||
pub const MAKEFILE_AUDITOR_ID: &str = "omnicode.track7.validator.omnicheck.auditors.makefile";                     // ==| || [PIN] AUD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Makefile Leaf Status, Scan Outcome & 12B/16B PODs | Z=0 ONTOLOGY ]-------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `MakefileLeafStatus`, `MakefileScanOutcome`, 12B Flight & 16B Proof PODs.                   | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Gives `makefile::scan` a pure read-only carrier decoupled from `CheckReport` emission.              | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` PODs locked strictly to `12` and `16` bytes in Block 4 `A.1` calipers.                 | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: T4 Enum, Scan Carrier & POD Records ([STD]) ]------------------------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Status Enum, Scan Outcome & 12B/16B POD Records ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 status enum for Wing-7B `makefile` leaf verification (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: All Makefile leaf checks passed cleanly.
 * - `Await (0)`: Standby or partial state resting calmly.
 * - `Rollback (-1)`: Recoverable Makefile tab, Python, or class violation isolated.
 * - `Halt (-2)`: Revision, framework seal, or self-audit tripwire failed closed.
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` single-byte signed discriminant (`1`, `0`, `-1`, `-2`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0604 | Tryte5 243/0xF3 Halt]`: Maps directly to `Halt (-2)`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum MakefileLeafStatus {                                                                                        // | || [O.4] ST_DEF    ||
    /**
     * Positive `+1:PROCEED` leaf verdict: all checks passed cleanly.
     */                                                                                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Balanced `0:AWAIT` leaf verdict: standby posture resting cleanly.
     */                                                                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Reject `-1:ROLLBACK` leaf verdict: recoverable Makefile rule fault isolated.
     */                                                                                                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Fail-closed `NULL:HALT` leaf verdict (`-2`): hard invariant tripwire tripped.
     */                                                                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Complete read-only observation carrier returned by `makefile::scan::scan_makefile_source`.
 *
 * # Fields
 * - `is_forwarder`: `true` when path or posture designates a Class B root forwarder.
 * - `has_shebang`: `true` when line 1 begins with forbidden `#!`.
 * - `tab_lines` / `backslash_lines`: 1-based lines with literal TABs or `\` continuations.
 * - `python_lines` / `track_colon_lines`: 1-based lines calling Python or colon `<TRACK N>`.
 * - `saw_recipeprefix` / `saw_oneshell`: Block 2 `.RECIPEPREFIX` and `.ONESHELL` flags.
 * - `saw_forwarder_delegation`: `true` when active code runs `$(MAKE) ... -C ...`.
 * - `saw_makefile_audit` / `saw_makefile_ready`: Observed `makefile-audit` / `makefile-ready`.
 * - `phony_targets` / `defined_targets` / `block3_literal_targets`: Parsed GNU Make targets.
 *
 * # Invariants
 * Pure read-only carrier with zero side effects on `CheckReport`.
 *
 * # Diagnostic & DAR Codes
 * Graded by `makefile::verify` into `DIAG_LANG_MAKE_RECIPE_OR_TAB`,
 * `DIAG_LANG_MAKE_CLASS_OR_FORWARD`, and `DIAG_LANG_MAKE_PHONY_OR_SHELL`.
 */                                                                                                                  // | || [O.4] DOC_SCO   ||
#[derive(Clone, Debug, Default, PartialEq, Eq)]                                                                      // | || [O.4] SCO_DRV   ||
pub struct MakefileScanOutcome {                                                                                     // | || [O.4] SCO_DEF   ||
    /**
     * `true` when the Makefile is classified as a Class B root forwarder.
     */                                                                                                              // | || [O.4] SCO_F1    ||
    pub is_forwarder: bool,                                                                                          // | || [O.4] SCO_FWD   ||
    /**
     * `true` when line 1 starts with a forbidden executable `#!` shebang.
     */                                                                                                              // | || [O.4] SCO_F2    ||
    pub has_shebang: bool,                                                                                           // | || [O.4] SCO_SHB   ||
    /**
     * 1-based line numbers containing forbidden literal TAB (`0x09`) bytes.
     */                                                                                                              // | || [O.4] SCO_F3    ||
    pub tab_lines: Vec<usize>,                                                                                       // | || [O.4] SCO_TAB   ||
    /**
     * 1-based line numbers with active trailing `\` line continuations inside Option A frames.
     */                                                                                                              // | || [O.4] SCO_F4    ||
    pub backslash_lines: Vec<usize>,                                                                                 // | || [O.4] SCO_BS    ||
    /**
     * 1-based line numbers invoking forbidden `python` or `python3` commands.
     */                                                                                                              // | || [O.4] SCO_F5    ||
    pub python_lines: Vec<usize>,                                                                                    // | || [O.4] SCO_PY    ||
    /**
     * 1-based line numbers referencing colon-bearing `<TRACK N>` paths outside assignments.
     */                                                                                                              // | || [O.4] SCO_F6    ||
    pub track_colon_lines: Vec<usize>,                                                                               // | || [O.4] SCO_TRK   ||
    /**
     * `true` when Block 2 declared `.RECIPEPREFIX`.
     */                                                                                                              // | || [O.4] SCO_F7    ||
    pub saw_recipeprefix: bool,                                                                                      // | || [O.4] SCO_RP    ||
    /**
     * `true` when Block 2 declared `.ONESHELL:`.
     */                                                                                                              // | || [O.4] SCO_F8    ||
    pub saw_oneshell: bool,                                                                                          // | || [O.4] SCO_OS    ||
    /**
     * `true` when active recipes invoke `$(MAKE)` with `-C` delegation.
     */                                                                                                              // | || [O.4] SCO_F9    ||
    pub saw_forwarder_delegation: bool,                                                                              // | || [O.4] SCO_DEL   ||
    /**
     * `true` when a literal `makefile-audit` rule target was defined.
     */                                                                                                              // | || [O.4] SCO_F10   ||
    pub saw_makefile_audit: bool,                                                                                    // | || [O.4] SCO_AUD   ||
    /**
     * `true` when a literal `makefile-ready` rule target was defined.
     */                                                                                                              // | || [O.4] SCO_F11   ||
    pub saw_makefile_ready: bool,                                                                                    // | || [O.4] SCO_RDY   ||
    /**
     * Literal target names declared under `.PHONY:`.
     */                                                                                                              // | || [O.4] SCO_F12   ||
    pub phony_targets: BTreeSet<String>,                                                                             // | || [O.4] SCO_PHN   ||
    /**
     * All literal GNU Make rule targets defined across the file.
     */                                                                                                              // | || [O.4] SCO_F13   ||
    pub defined_targets: BTreeSet<String>,                                                                           // | || [O.4] SCO_TGT   ||
    /**
     * Literal GNU Make rule targets defined strictly inside Block 3.
     */                                                                                                              // | || [O.4] SCO_F14   ||
    pub block3_literal_targets: BTreeSet<String>,                                                                    // | || [O.4] SCO_B3T   ||
}                                                                                                                    // | || [O.4] SCO_END   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `makefile::types` readiness.
 *
 * # Fields
 * - `baton_mask`: Earned leaf baton (`0x01` when ready, else `0x00`).
 * - `dar_code`: Escalation subcode (`0` clean, `604` halt).
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `leaf_index` / `reserved`: Leaf ordinal (`1`) and zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0604 | Tryte5 243/0xF3 Halt]`: Emitted on halt card projection.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct MakefileTypesFlightCard {                                                                                 // | || [O.4] FC_DEF    ||
    /**
     * Earned intra-capsule baton bitmask (`0x01` when ready, else `0x00`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub baton_mask: u32,                                                                                             // | || [POD] BATON     ||
    /**
     * DAR diagnostic subcode (`0` when clean, `604` on self-audit halt).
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
     * Leaf ordinal inside the Makefile capsule (`1` for `types`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub leaf_index: u8,                                                                                              // | || [POD] LEAF      ||
    /**
     * Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized in `makefile::types`.
 *
 * # Fields
 * - `earned_baton`: Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
 * - `criteria_mask`: 4-bit section pass mask (`0x000F` full pass).
 * - `escalation_code`: Zero when clean, else `604` (`E-LANG-0604`).
 * - `sec1_verify..sec4_emerge`: Section 1..4 verdicts (`+1/0/-1/-2`).
 * - `validity` / `soundness` / `t4_verdict` / `reserved`: Formal proof summary and zero pad.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `16` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0604 | Tryte5 243/0xF3 Halt]`: Non-zero `escalation_code = 604`.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct MakefileTypesProofSheet {                                                                                 // | || [O.4] PS_DEF    ||
    /**
     * Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Section 1..Section 4 (`0x000F` full pass).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else DAR escalation subcode `604` (`E-LANG-0604`).
     */                                                                                                              // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /**
     * Section 1 (`Always Pass`) static pin verification verdict (`+1/-2`).
     */                                                                                                              // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /**
     * Section 2 (`Never Fail`) self-audit validation verdict (`+1/-2`).
     */                                                                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /**
     * Section 3 (`Invariants`) lexical helper verdict (`+1/0/-1/-2`).
     */                                                                                                              // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /**
     * Section 4 (`Emergence`) earned-seal emergence verdict (`+1/0/-1/-2`).
     */                                                                                                              // | || [O.4] PS_F7     ||
    pub sec4_emerge: i8,                                                                                             // | || [POD] PS_S4     ||
    /**
     * Formal validity bit (`+1` valid, `-2` halted).
     */                                                                                                              // | || [O.4] PS_F8     ||
    pub validity: i8,                                                                                                // | || [POD] PS_VAL    ||
    /**
     * Formal soundness bit (`+1` sound, `0` await, `-1` unsound).
     */                                                                                                              // | || [O.4] PS_F9     ||
    pub soundness: i8,                                                                                               // | || [POD] PS_SND    ||
    /**
     * Collapsed minimum quad-state T4 verdict across Sections 1..4.
     */                                                                                                              // | || [O.4] PS_F10    ||
    pub t4_verdict: i8,                                                                                              // | || [POD] PS_T4     ||
    /**
     * Explicit zero alignment tail locking exact 16-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] PS_F11    ||
    pub reserved: u8,                                                                                                // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model | O.6: Intake Posture Gate (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - + || [O.5..6] MODEL  ||
// ||   : For Everyday Builders: Names GNU Makefile checks clearly so tabs, Python, and target rules stay transparent.  : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Separates `MakefileScanOutcome`, quote-safe lexical guards & `DIAG_LANG_MAKE_*`  : || [O.5] INTERMED  ||
// ||   :   cleanly across `makefile/types`, `makefile/scan`, and `makefile/verify`.                                    : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B `rust_opening.lib` (`0x01`) pinning 12B/16B PODs & downward     : || [O.5] ENGINE    ||
// ||   :   `FRAMEWORK_SEALED == 1` interlock inside Static Hemisphere X ahead of Block 3 lexical helpers.              : || [O.5] ENGINE+   ||
// ||   : @intake_posture class=rust_opening.lib | domain=toolchain | role=types_leaf | zero_deps=true | no_leak=true   : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Makefile Lexical Helpers                 | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Chambers: [B.0] Index | [B.1] Quote & Python | [B.2] Rule Targets | [B.3] Status Gate | [B.4] Contract      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: BODY INDEX (class=rust_body.lib | B.1..B.4 | OPENING --> BODY --> AUDIT) | Z=0 INDEX ]-----------------+ || [REQ] B.0 INDEX ||
// || | - [B.1] [Square]   Quotes & Python : `strip_quoted_literals` & `has_active_python_call` lexical guards.         | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Rule Targets    : `extract_literal_make_target` literal target name extractor.               | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Leaf Status Gate: `eval_makefile_types_status` pure quad-state evaluator.                    | || [B.0] ITEM_3    ||
// || | - [B.4] [WHY]      Body Contract   : Tri-Audience WHY & `@body_contract` handoff to Block 4.                    | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Quote-Safe Literal Stripper & Active Python Invocation Guard | Z=0 LEX ]----------------------+ || [B.1] LEX       ||
// || | DOC: WHAT - Strips single/double-quoted string literals and detects active `python`/`python3` command tokens.   | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures `grep -q 'python3'` or `echo "python"` passes while live `python3 script.py` fails closed.  | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Byte-level quote state machine followed by shell delimiter tokenization and basename matching.      | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `strip_quoted_literals` & `has_active_python_call` ([MIN/REQ]) ]----------------------------------- | || [B.1.1] LEX_FNS ||
// || | - - [ Group B.1.1.a: `strip_quoted_literals` & `has_active_python_call` ] - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Replaces single- and double-quoted string literals with ASCII spaces so audit `grep`/`echo`
 * strings mentioning `"python3"` do not trip active Python command detection.
 *
 * # Arguments
 * - `s`: Comment-stripped active GNU Make recipe or directive slice.
 *
 * # Returns
 * Owned `String` of identical length with quoted bytes blanked to `' '`.
 *
 * # Panics & Invariants
 * Byte-safe ASCII scan respecting `\` escapes inside `"..."`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0603 | Tryte5 244/0xF4 Rollback]`: Protects Python call checks from quoted prose.
 */                                                                                                                  // | || [B.1] DOC_SQ    ||
#[must_use]                                                                                                          // | || [B.1] MU_SQ     ||
pub fn strip_quoted_literals(s: &str) -> String {                                                                    // | || [B.1] FN_SQ     ||
    let bytes = s.as_bytes();                                                                                        // | || [B.1] SQ_BY     ||
    let mut out = String::with_capacity(s.len());                                                                    // | || [B.1] SQ_OUT    ||
    let mut in_dquote = false;                                                                                       // | || [B.1] SQ_DQ     ||
    let mut in_squote = false;                                                                                       // | || [B.1] SQ_SQ     ||
    let mut escaped = false;                                                                                         // | || [B.1] SQ_ESC    ||
    for &b in bytes {                                                                                                // | || [B.1] SQ_FOR    ||
        if in_dquote {                                                                                               // | || [B.1] SQ_D0     ||
            if escaped { escaped = false; }                                                                          // | || [B.1] SQ_D1     ||
            else if b == b'\\' { escaped = true; }                                                                   // | || [B.1] SQ_D2     ||
            else if b == b'"' { in_dquote = false; }                                                                 // | || [B.1] SQ_D3     ||
            out.push(' ');                                                                                           // | || [B.1] SQ_D4     ||
        } else if in_squote {                                                                                        // | || [B.1] SQ_S0     ||
            if b == b'\'' { in_squote = false; }                                                                     // | || [B.1] SQ_S1     ||
            out.push(' ');                                                                                           // | || [B.1] SQ_S2     ||
        } else if b == b'"' { in_dquote = true; out.push(' '); }                                                     // | || [B.1] SQ_O1     ||
        else if b == b'\'' { in_squote = true; out.push(' '); }                                                      // | || [B.1] SQ_O2     ||
        else { out.push(b as char); }                                                                                // | || [B.1] SQ_CH     ||
    }                                                                                                                // | || [B.1] SQ_EFOR   ||
    out                                                                                                            // ==| || [B.1] SQ_RET    ||
}                                                                                                                    // | || [B.1] FN_SQE    ||
/**
 * Returns `true` when an active Makefile line invokes `python`, `python3`, or `python3.<N>`
 * outside single- and double-quoted string literals.
 *
 * # Arguments
 * - `active`: Comment-stripped active GNU Make line slice.
 *
 * # Returns
 * `true` if any unquoted command token resolves to Python, else `false`.
 *
 * # Panics & Invariants
 * Splits on whitespace and shell command separators (`; | & ( ) > @ $`); never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0603 | Tryte5 244/0xF4 Rollback]`: Enforces the Four-Language Line in the Sand.
 */                                                                                                                  // | || [B.1] DOC_PY    ||
#[must_use]                                                                                                          // | || [B.1] MU_PY     ||
pub fn has_active_python_call(active: &str) -> bool {                                                                // | || [B.1] FN_PY     ||
    let unquoted = strip_quoted_literals(active);                                                                    // | || [B.1] PY_UQ     ||
    for raw_tok in unquoted.split(|c: char| {                                                                        // | || [B.1] PY_FOR0   ||
        c.is_whitespace() || matches!(c, ';' | '|' | '&' | '(' | ')' | '>' | '@' | '$')                              // | || [B.1] PY_FOR1   ||
    }) {                                                                                                             // | || [B.1] PY_FOR2   ||
        let tok = raw_tok.trim();                                                                                    // | || [B.1] PY_TOK    ||
        let base = tok.rsplit('/').next().unwrap_or(tok);                                                            // | || [B.1] PY_BASE   ||
        let is_py3_minor = base.starts_with("python3.")                                                              // | || [B.1] PY_M0     ||
            && base["python3.".len()..].bytes().all(|b| b.is_ascii_digit());                                         // | || [B.1] PY_M1     ||
        if base == "python" || base == "python3" || is_py3_minor { return true; }                                    // | || [B.1] PY_HIT    ||
    }                                                                                                                // | || [B.1] PY_EFOR   ||
    false                                                                                                          // ==| || [B.1] PY_RET    ||
}                                                                                                                    // | || [B.1] FN_PYE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Literal GNU Make Rule Target Extractor | Z=0 TARGETS ]--------------------------------------+ || [B.2] TARGETS   ||
// || | DOC: WHAT - Extracts literal non-special GNU Make rule target names (`^([a-zA-Z0-9_.-]+):`).                    | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Distinguishes real recipe targets from `:=` assignments, `>` recipes, `.PHONY`, and `$(VAR)` rules. | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Pure ASCII slice validation returning `Option<&str>` with zero heap allocation.                     | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `extract_literal_make_target` Extractor ([MIN/REQ]) ]---------------------------------------------- | || [B.2.1] TGT_FN  ||
// || | - - [ Group B.2.1.a: `extract_literal_make_target` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Extracts a literal GNU Make rule target name (`[a-zA-Z0-9_.-]+`) when `active` defines a
 * non-special target rather than a recipe line, special dot target, or variable assignment.
 *
 * # Arguments
 * - `active`: Comment-stripped active GNU Make line slice.
 *
 * # Returns
 * `Some(target_name)` for valid literal targets (e.g., `"status"`, `"makefile-audit"`),
 * else `None`.
 *
 * # Panics & Invariants
 * Pure slice inspection with zero heap allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0602 | Tryte5 244/0xF4 Rollback]`: Detects duplicated Hub targets in Forwarders.
 * - `[E-LANG-0603 | Tryte5 244/0xF4 Rollback]`: Matches `.PHONY` declarations against rules.
 */                                                                                                                  // | || [B.2] DOC_ET    ||
#[must_use]                                                                                                          // | || [B.2] MU_ET     ||
pub fn extract_literal_make_target(active: &str) -> Option<&str> {                                                   // | || [B.2] FN_ET     ||
    if active.starts_with('>') || active.starts_with('.') || active.starts_with('$') {                               // | || [B.2] ET_SKP0   ||
        return None;                                                                                                 // | || [B.2] ET_SKP1   ||
    }                                                                                                                // | || [B.2] ET_SKPE   ||
    let colon = active.find(':')?;                                                                                   // | || [B.2] ET_COL    ||
    let after = active.as_bytes().get(colon + 1).copied();                                                           // | || [B.2] ET_AFT    ||
    if matches!(after, Some(b'=')) { return None; }                                                                  // | || [B.2] ET_ASN    ||
    let lhs = active[..colon].trim();                                                                                // | || [B.2] ET_LHS    ||
    if lhs.is_empty() || lhs.contains('=') || lhs.contains(' ') || lhs.contains('$')                                 // | || [B.2] ET_BAD0   ||
        || lhs.starts_with("define") || lhs.starts_with("export")                                                    // | || [B.2] ET_BAD1   ||
    { return None; }                                                                                                 // | || [B.2] ET_BADE   ||
    let valid = lhs.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'));                   // | || [B.2] ET_VAL    ||
    valid.then_some(lhs)                                                                                           // ==| || [B.2] ET_RET    ||
}                                                                                                                    // | || [B.2] FN_ETE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Leaf Status Evaluator | Z=0 GATE ]--------------------------------------------+ || [B.3] GATE      ||
// || | DOC: WHAT - Exposes `eval_makefile_types_status` evaluating Rev 5 and readiness into `MakefileLeafStatus`.      | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 Section 3 assertions and 16B Proof Sheet synthesis on one pure `const fn`.          | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Checks `FRAMEWORK_SEALED == 1`, `rev == 5`, and `ready` with zero heap allocation.                  | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Pure `const fn` Quad-State Status Evaluator ([MIN/REQ]) ]------------------------------------------ | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_makefile_types_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Evaluates [`MakefileLeafStatus`] for `makefile::types` from ABI revision and readiness flag.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 * - `ready`: `true` when quote/Python/target lexical guards passed self-check.
 *
 * # Returns
 * - [`MakefileLeafStatus::Halt`] (`-2`) if `FRAMEWORK_SEALED != 1` or `rev != 5`.
 * - [`MakefileLeafStatus::Rollback`] (`-1`) if `ready` is `false`.
 * - [`MakefileLeafStatus::Proceed`] (`+1`) otherwise.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0604 | Tryte5 243/0xF3 Halt]`: Maps directly to `Halt (-2)`.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_makefile_types_status(rev: u32, ready: bool) -> MakefileLeafStatus {                               // | || [B.3] FN_EV     ||
    if FRAMEWORK_SEALED != 1 || rev != MAKEFILE_TYPES_INTERFACE_REV { MakefileLeafStatus::Halt }                     // | || [B.3] EV_H      ||
    else if !ready { MakefileLeafStatus::Rollback }                                                                  // | || [B.3] EV_R      ||
    else { MakefileLeafStatus::Proceed }                                                                           // ==| || [B.3] EV_P      ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: [WHY] Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [B.4] WHY       ||
// ||   : For Everyday Builders: Keeps Python and target detection accurate so quoted `grep` text never false-alarms.   : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Centralizes `strip_quoted_literals`, `has_active_python_call`, and               : || [B.4] INTERMED  ||
// ||   :   `extract_literal_make_target` with full docstrings and `DIAG_LANG_MAKE_*` mappings.                         : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dependency Wing-7B `rust_body.lib` (`0x01`) handing pure helpers   : || [B.4] ENGINE    ||
// ||   :   to `makefile::scan` and `makefile::verify` with zero report mutation (`no_leak=true`).                      : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | domain=toolchain | pure=true | no_leak=true | audience=tri               : || [B.4] CONTRACT  ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT BLOCK | [Y-SPACE] VERIFY->VALIDATE->TRIAD->UNIT->PROOF | BODY --> AUDIT --> CLOSING | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Chambers: [A.0] Index | [A.1] Static | [A.2] Self-Audit | [A.3] DAR | [A.4] Tests | [A.5] Proof | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: AUDIT INDEX (class=rust_audit.lib | A.1..A.6 | BODY --> AUDIT --> CLOSING) | Z=0 INDEX ]---------------+ || [REQ] A.0 INDEX ||
// || | - [A.1]   [VERIFY]   Always Pass : 7 compile-time calipers locking Rung 6, Rev 5, DAR codes & 12B/16B PODs.     | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `makefile_types_self_audit()` verifying quotes, Python & target extraction.  | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    DAR Matrix  : `makefile_types_triad_gate(rev)` + 4-row Tryte5 DAR escalation ledger.       | || [A.0] ITEM_3    ||
// || | - [A.4]   [UNIT]     Tests (1..4): Inline `#[cfg(test)]` suite proving lexical guards, PODs & `0x01` commit.    | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable 16B `makefile_types_proof_sheet()` (1x eval -> `0x01` baton).     | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` handoff to Block 5 Closing.             | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 STATIC ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks `FRAMEWORK_SEALED == 1`, Rev 5, baton `0x01`, DAR subcodes `601..604` & 12B/16B PODs.         | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops compilation immediately if any ABI pin, DAR code, or POD size drifts.                         | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Seven zero-cost `const _: () = assert!(...)` assertions verified before any test executes.          | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Interlock, DAR Code & C-ABI Layout Assertions ([MIN/REQ]) ]--------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Seven Zero-Cost Compile-Time Makefile Types Calipers ] - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(FRAMEWORK_SEALED == 1);                                                                      // ==| || [A.1] FW_PIN    ||
const _: () = assert!(MAKEFILE_TYPES_INTERFACE_REV == 5 && MAKEFILE_TYPES_BATON_BIT == 0x01);                      // ==| || [A.1] REV_PIN   ||
const _: () = assert!(!MAKEFILE_TYPES_MODULE_ID.is_empty() && !MAKEFILE_AUDITOR_ID.is_empty());                    // ==| || [A.1] ID_PIN    ||
const _: () = assert!(DIAG_LANG_MAKE_RECIPE_OR_TAB.subcode == 601);                                                // ==| || [A.1] D601_PIN  ||
const _: () = assert!(                                                                                               // | || [A.1] D602_0    ||
    DIAG_LANG_MAKE_CLASS_OR_FORWARD.subcode == 602                                                                   // | || [A.1] D602_1    ||
        && DIAG_LANG_MAKE_PHONY_OR_SHELL.subcode == 603                                                              // | || [A.1] D603_1    ||
        && DIAG_LANG_MAKE_SELF_AUDIT_HALT.subcode == 604,                                                            // | || [A.1] D604_1    ||
);                                                                                                                 // ==| || [A.1] D604_E    ||
const _: () = assert!(core::mem::size_of::<MakefileTypesFlightCard>() == 12);                                      // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<MakefileTypesProofSheet>() == 16);                                      // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (In-Memory Self-Audit Probe) | Z=0 VALIDATE ]------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies `strip_quoted_literals`, `has_active_python_call` & `extract_literal_make_target`.         | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Certifies Makefile lexical primitives stay sound before `makefile::scan` reads recipes.             | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive `makefile_types_self_audit()` returning static `E-LANG-0604` messages on drift.     | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive `makefile_types_self_audit` Probe ([MIN/REQ]) ]------------------------------------ | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `makefile_types_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Runs a non-destructive in-memory self-audit over `makefile::types` lexical guards and extractors.
 *
 * # Arguments
 * None (validates compiled helper behavior strictly in memory).
 *
 * # Returns
 * `Ok(())` when quote blanking, Python detection, and literal target extraction pass cleanly.
 *
 * # Errors
 * Returns a static `[E-LANG-0604]` reason if any helper drifts.
 *
 * # Panics & Invariants
 * Never panics and never touches disk.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0604 | Tryte5 243/0xF3 Halt]`: Emitted on any leaf invariant drift.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn makefile_types_self_audit() -> Result<(), &'static str> {                                                     // | || [A.2] FN_SA     ||
    if has_active_python_call("> grep -q 'python3' /dev/null") {                                                     // | || [A.2] SA_Q1     ||
        return Err("[E-LANG-0604] makefile::types self-audit failed: quoted python triggered");                      // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_Q1E    ||
    if !has_active_python_call("> /usr/bin/python3.12 run.py") {                                                     // | || [A.2] SA_Q2     ||
        return Err("[E-LANG-0604] makefile::types self-audit failed: live python3.12 missed");                       // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_Q2E    ||
    if extract_literal_make_target("makefile-audit:") != Some("makefile-audit")                                      // | || [A.2] SA_T1     ||
        || extract_literal_make_target("VAR := val").is_some()                                                       // | || [A.2] SA_T2     ||
    {                                                                                                                // | || [A.2] SA_TK     ||
        return Err("[E-LANG-0604] makefile::types self-audit failed: target extractor drifted");                     // | || [A.2] SA_E3     ||
    }                                                                                                                // | || [A.2] SA_TE     ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate & Tryte5 DAR Ledger | Z=0 TRIAD ]----------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `makefile_types_triad_gate(rev)` and documents the 4-state `DIAG_LANG_MAKE_*` DAR ledger.      | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) on revision drift or self-audit fault before releasing baton `0x01`.          | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `makefile_types_self_audit()` then `eval_makefile_types_status(rev, true)`.                   | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `makefile_types_triad_gate` & O(1) DAR Fault Map ([STD]) ]----------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `makefile_types_triad_gate` & O(1) `DAR_MAP` ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
/**
 * Runs the Wing-7B `makefile::types` Signal Triad gate for revision `rev`.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 *
 * # Returns
 * [`MakefileLeafStatus::Proceed`] when self-audit passes at Rev 5, else `Halt`.
 *
 * # Panics & Invariants
 * Fails closed on any self-audit failure or revision mismatch; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0604 | Tryte5 243/0xF3 Halt]`: Returned whenever self-audit or revision fails.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn makefile_types_triad_gate(rev: u32) -> MakefileLeafStatus {                                                   // | || [A.3] FN_TG     ||
    if makefile_types_self_audit().is_err() { return MakefileLeafStatus::Halt; }                                     // | || [A.3] TG_SA     ||
    eval_makefile_types_status(rev, true)                                                                          // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | DAR_LEDGER : E-LANG-0601 (244/0xF4 Recipe/Tab) | E-LANG-0602 (244/0xF4 Class/Forward)                           | || [A.3] DAR_1     ||
// || | DAR_LEDGER+: E-LANG-0603 (244/0xF4 Phony/Py)   | E-LANG-0604 (243/0xF3 Halt)                                    | || [A.3] DAR_2     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [UNIT] Section 4 - Four-Section Inline Unit Tests | Z=0 UNIT_TESTS ]-----------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Verifies quote blanking, active Python guard, target extraction & 16B Proof Sheet `0x01` commit.    | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Wing-7B `makefile::types` foundation stays green under `cargo test --lib`.                 | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]` with zero test leakage outside Block 4.                      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section `makefile::types` Unit Suite ([STD]) ]------------------------------------------------ | || [A.4.1] SUITE   ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    /**
     * Section 1 (`Always Pass`) inline test verifying quote-safe stripping and literal targets.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when quoted literals blank safely and literal rules extract cleanly.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on lexical helper drift.
     *
     * # Diagnostic & DAR Codes
     * Confirms clean `+1:PROCEED` lexical behavior without `[E-LANG-0603]`.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_makefile_types_sec1_always_pass_quotes_and_targets() {                                                   // | || [A.4] T1_FN     ||
        let blanked = strip_quoted_literals("echo \"python3\" && grep 'python'");                                    // | || [A.4] T1_BL     ||
        assert!(!blanked.contains("python"));                                                                        // | || [A.4] T1_A1     ||
        assert_eq!(extract_literal_make_target("status: deps"), Some("status"));                                     // | || [A.4] T1_A2     ||
        assert_eq!(extract_literal_make_target(".PHONY: status"), None);                                             // | || [A.4] T1_A3     ||
        assert_eq!(extract_literal_make_target("$(OMNI_TARGETS):"), None);                                           // | || [A.4] T1_A4     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test verifying fail-closed status and Python detection.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when wrong rev halts, unready rolls back, and unquoted Python commands are caught.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` if fail-closed guards leak.
     *
     * # Diagnostic & DAR Codes
     * Verifies `[E-LANG-0603]` and `[E-LANG-0604]` guard paths.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_makefile_types_sec2_never_fail_status_and_python_calls() {                                               // | || [A.4] T2_FN     ||
        assert_eq!(eval_makefile_types_status(4, true), MakefileLeafStatus::Halt);                                   // | || [A.4] T2_A1     ||
        assert_eq!(eval_makefile_types_status(5, false), MakefileLeafStatus::Rollback);                              // | || [A.4] T2_A2     ||
        assert!(has_active_python_call("> python script.py"));                                                       // | || [A.4] T2_A3     ||
        assert!(has_active_python_call("> @env python3 -c pass"));                                                   // | || [A.4] T2_A4     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test verifying DAR tags and `makefile_types_self_audit`.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `E-LANG-0601..0604` tags and triad gate pass cleanly.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on tag or self-audit drift.
     *
     * # Diagnostic & DAR Codes
     * Verifies `E-LANG-0601..E-LANG-0604` formatting cleanly.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_makefile_types_sec3_invariants_dar_codes_and_self_audit() {                                              // | || [A.4] T3_FN     ||
        assert_eq!(DIAG_LANG_MAKE_RECIPE_OR_TAB.format_tag(), "E-LANG-0601");                                        // | || [A.4] T3_A1     ||
        assert_eq!(DIAG_LANG_MAKE_CLASS_OR_FORWARD.format_tag(), "E-LANG-0602");                                     // | || [A.4] T3_A2     ||
        assert_eq!(DIAG_LANG_MAKE_PHONY_OR_SHELL.format_tag(), "E-LANG-0603");                                       // | || [A.4] T3_A3     ||
        assert_eq!(DIAG_LANG_MAKE_SELF_AUDIT_HALT.format_tag(), "E-LANG-0604");                                      // | || [A.4] T3_A4     ||
        assert!(makefile_types_self_audit().is_ok());                                                                // | || [A.4] T3_A5     ||
        assert_eq!(makefile_types_triad_gate(5), MakefileLeafStatus::Proceed);                                       // | || [A.4] T3_A6     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying 16B Proof Sheet, Flight Card & `0x01` commit.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `makefile_types_proof_sheet` packs `0x01` and `commit_makefile_types_baton` works.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on proof or commit law regression.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x01` release without `[E-LANG-0604 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_makefile_types_sec4_emergence_proof_sheet_and_commit() {                                                 // | || [A.4] T4_FN     ||
        let ps = makefile_types_proof_sheet();                                                                       // | || [A.4] T4_PS     ||
        let card = makefile_types_flight_card();                                                                     // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_makefile_types_ready());                                                                          // | || [A.4] T4_RD     ||
        assert_eq!(commit_makefile_types_baton(&card), Ok(MAKEFILE_TYPES_BATON_BIT));                                // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `MakefileTypesProofSheet` evaluating Sec 1..Sec 4 once (`1x`) & releasing `0x01`.   | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `makefile/mod.rs` verify `makefile::types` in O(1) without cascading re-evaluations.           | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `makefile_types_flight_card` and `is_makefile_types_ready`.                  | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `makefile_types_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `makefile::types` criteria once (`1x`) and synthesizes a 16-byte
 * [`MakefileTypesProofSheet`].
 *
 * # Arguments
 * None (evaluates compiled static pins and [`makefile_types_self_audit`] in a single pass).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`MakefileTypesProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x01` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 604` (`[E-LANG-0604 | Tryte5 243/0xF3 Halt]`) on failure.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn makefile_types_proof_sheet() -> MakefileTypesProofSheet {                                                     // | || [A.5] FN_PS     ||
    let s1: i8 = if FRAMEWORK_SEALED == 1 && MAKEFILE_TYPES_INTERFACE_REV == 5 { 1 } else { -2 };                    // | || [A.5] PS_S1     ||
    let s2: i8 = if makefile_types_self_audit().is_ok() { 1 } else { -2 };                                           // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 {                                                                                        // | || [A.5] PS_S3A    ||
        eval_makefile_types_status(MAKEFILE_TYPES_INTERFACE_REV, true) as i8                                         // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3E    ||
    let s4: i8 = if s1 == 1 && s2 == 1 && MAKEFILE_TYPES_SEALED == 1 { s3 } else { -2 };                             // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let validity: i8 = if s1 == 1 && s2 == 1 { 1 } else { -2 };                                                      // | || [A.5] PS_VAL    ||
    let soundness: i8 = if t4 >= 1 { 1 } else if t4 == 0 { 0 } else { -1 };                                          // | || [A.5] PS_SND    ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if s1 >= 0 { mask |= 0x0001; }                                                                                   // | || [A.5] PS_M1     ||
    if s2 >= 0 { mask |= 0x0002; }                                                                                   // | || [A.5] PS_M2     ||
    if s3 >= 0 { mask |= 0x0004; }                                                                                   // | || [A.5] PS_M3     ||
    if s4 >= 0 { mask |= 0x0008; }                                                                                   // | || [A.5] PS_M4     ||
    let esc: u16 = if t4 < 0 { 604 } else { 0 };                                                                     // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_E0     ||
        (MAKEFILE_TYPES_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                         // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    MakefileTypesProofSheet {                                                                                        // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RETE   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms Makefile quote, Python & target checks stay accurate before scanning starts.  : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks 7 compile-time calipers, self-audit, 4 unit tests & 16B Proof Sheet.       : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B Makefile types leaf (`0x01`) `rust_audit.lib` bench releasing   : || [A.6] ENGINE    ||
// ||   :   `0x01` strictly when all helpers & 4 `DIAG_LANG_MAKE_*` codes hold (`no_leak=true`).                        : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    Readiness & Card : `makefile_types_flight_card` & `is_makefile_types_ready`.                  | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] Double-Rail/T5   : `project_makefile_types_rail` & `project_makefile_types_tryte5`.           | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  Earned Baton     : `MAKEFILE_TYPES_SEALED = 1` & Proof Card reconciliation (`0x01`).          | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  Commit Gate      : `can_commit_makefile_types` & `commit_makefile_types_baton`.               | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] 4 States & 3rd   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live Readiness & 12B Flight Card Synthesizer | Z=0 PLAY ]--------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12B `MakefileTypesFlightCard` via 1x `makefile_types_proof_sheet` & exposes readiness.  | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero double-eval: Flight Card reads `ProofSheet` once (`1x`) and maps its verdict onto both rails.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only constructors returning exact 12B POD and boolean readiness predicate.                    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `makefile_types_flight_card` & `is_makefile_types_ready` ([MIN/REQ]) ]----------------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: 1x Flight Card & Readiness Predicate ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes the 12-byte [`MakefileTypesFlightCard`] by evaluating [`makefile_types_proof_sheet`]
 * once (`1x`).
 *
 * # Arguments
 * None (evaluates Block 4 `makefile_types_proof_sheet()` once cleanly).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`MakefileTypesFlightCard`] carrying `baton_mask`, `dar_code`,
 * CPI-/SI rails, `leaf_index = 1`, and zero `reserved`.
 *
 * # Panics & Invariants
 * Single-pass zero-heap synthesis avoiding double evaluation of Block 4 checks; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Valid proof -> `baton_mask = 0x01`, `dar_code = 0`, `macro_cpi = +1`, `micro_si = +1`
 * - Self-audit halt -> `dar_code = 604` (`[E-LANG-0604 | Tryte5 243/0xF3 Halt]`)
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn makefile_types_flight_card() -> MakefileTypesFlightCard {                                                     // | || [C.1] FN_FC     ||
    let ps = makefile_types_proof_sheet();                                                                           // | || [C.1] FC_PS     ||
    MakefileTypesFlightCard {                                                                                        // | || [C.1] FC_0      ||
        baton_mask: if ps.earned_baton != 0 { MAKEFILE_TYPES_BATON_BIT } else { 0 },                                 // | || [C.1] FC_1      ||
        dar_code: u32::from(ps.escalation_code),                                                                     // | || [C.1] FC_2      ||
        macro_cpi: if ps.validity > 0 { 1 } else { -2 },                                                             // | || [C.1] FC_3      ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_4      ||
        leaf_index: 1,                                                                                               // | || [C.1] FC_5      ||
        reserved: 0,                                                                                                 // | || [C.1] FC_6      ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `makefile::types` earns its `0x01` leaf baton cleanly.
 *
 * # Arguments
 * None (evaluates `makefile_types_proof_sheet()` once).
 *
 * # Returns
 * `true` when `earned_baton != 0`, else `false`.
 *
 * # Panics & Invariants
 * Non-destructive readiness check; never panics or writes disk.
 *
 * # Diagnostic & DAR Codes
 * Returns `false` whenever `[E-LANG-0604 | Tryte5 243/0xF3 Halt]` trips in Block 4.
 */                                                                                                                  // | || [C.1] DOC_RD    ||
#[must_use]                                                                                                          // | || [C.1] MU_RD     ||
pub fn is_makefile_types_ready() -> bool { makefile_types_proof_sheet().earned_baton != 0 }                        // ==| || [C.1] FN_RD     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail Label & Tryte5 Sentinel Projectors | Z=0 PROJECT ]-------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `MakefileTypesFlightCard` onto CPI-/SI Double-Rail labels & Tryte5 sentinel bytes.         | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Wing-7B Makefile telemetry aligned with Track 0 Tryte5 (`243..246`) & Double-Rail labels.     | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` matchers reverse-walking `Closing <-- Audit` over `(macro_cpi, micro_si)`.          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail & Tryte5 Projection Functions ([STD]) ]------------------------------------------------ | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: `project_makefile_types_rail` & `project_makefile_types_tryte5` ] - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects [`MakefileTypesFlightCard`] onto its CPI-/SI Double-Rail status label.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`MakefileTypesFlightCard`].
 *
 * # Returns
 * `"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"THROW:ROLLBACK"`, or `"TRIPWIRE:HALT"`.
 *
 * # Panics & Invariants
 * Pure `const fn` matching `(card.macro_cpi, card.micro_si)`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps `-2` -> `[E-LANG-0604 | Tryte5 243/0xF3 Halt]`, `-1` ->
 * `[E-LANG-0601 | Tryte5 244/0xF4 Rollback]`, `0` -> `0:AWAIT`.
 */                                                                                                                  // | || [C.2] DOC_RL    ||
#[must_use]                                                                                                          // | || [C.2] MU_RL     ||
pub const fn project_makefile_types_rail(card: &MakefileTypesFlightCard) -> &'static str {                           // | || [C.2] FN_RL     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] RL_MT     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] RL_1      ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] RL_2      ||
        (_, -1) => "THROW:ROLLBACK",                                                                                 // | || [C.2] RL_3      ||
        _ => "TRIPWIRE:HALT",                                                                                        // | || [C.2] RL_4      ||
    }                                                                                                                // | || [C.2] RL_MTE    ||
}                                                                                                                    // | || [C.2] FN_RLE    ||
/**
 * Projects [`MakefileTypesFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`MakefileTypesFlightCard`].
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
pub const fn project_makefile_types_tryte5(card: &MakefileTypesFlightCard) -> u8 {                                   // | || [C.2] FN_T5     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { Tryte5Trunk::Halt.as_u8() }                                      // | || [C.2] T5_H      ||
    else if card.micro_si == -1 { Tryte5Trunk::Rollback.as_u8() }                                                    // | || [C.2] T5_R      ||
    else if card.micro_si == 0 { Tryte5Trunk::Await.as_u8() }                                                        // | || [C.2] T5_A      ||
    else { Tryte5Trunk::Proceed.as_u8() }                                                                          // ==| || [C.2] T5_P      ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Earned Leaf Baton Seal (`0x01`) | Z=0 RECORD ]------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes compile-time sealed baton `MAKEFILE_TYPES_SEALED = 1` consumed by `scan`, `verify` & hub. | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Enables O(1) earned-baton interlocking across Wing-7B `makefile/` without recursive runtime audits. | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Single `pub const u32` locked by Block 4 `A.5` and verified by `makefile::scan` `A.1`.              | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Compile-Time Earned Baton Lock ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] BATON   ||
// || | - - [ Group C.3.1.a: `MAKEFILE_TYPES_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/**
 * Compile-time earned baton seal confirming Wing-7B `makefile::types` (`0x01`) stands sealed.
 *
 * # Value & Invariants
 * Fixed at `1` after Block 4 static calipers verify quote/Python/target lexical guards and
 * 12B/16B PODs; read by `makefile::scan`, `makefile::verify`, and `makefile/mod.rs` in O(1).
 *
 * # Diagnostic & DAR Codes
 * Any non-`1` drift halts downstream compile-time assertions and
 * `[E-LANG-0604 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_SL    ||
pub const MAKEFILE_TYPES_SEALED: u32 = 1;                                                                          // ==| || [PIN] SEALED=1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate | Z=0 COMMIT ]---------------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Releases `MAKEFILE_TYPES_BATON_BIT` (`0x01`) strictly when `card` clears Commit Law invariants.     | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses to release a baton when padding, leaf ordinal, or T4 state drifts (`-1`/`-2`).              | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_makefile_types` pure predicate gating `commit_makefile_types_baton`.                    | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Release ([MIN/REQ]) ]------------------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: `can_commit_makefile_types` & `commit_makefile_types_baton` ] - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release baton `0x01`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`MakefileTypesFlightCard`].
 *
 * # Returns
 * `true` strictly when `baton_mask == 0x01`, `dar_code == 0`, `macro_cpi > 0`,
 * `micro_si >= 0`, `leaf_index == 1`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Pure `const fn` gating [`commit_makefile_types_baton`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal maps to `[E-LANG-0604 | Tryte5 243/0xF3 Halt]` in [`commit_makefile_types_baton`].
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_makefile_types(card: &MakefileTypesFlightCard) -> bool {                                     // | || [C.4] FN_CAN    ||
    MAKEFILE_TYPES_SEALED == 1 && card.baton_mask == MAKEFILE_TYPES_BATON_BIT && card.dar_code == 0                  // | || [C.4] CAN_1     ||
        && card.macro_cpi > 0 && card.micro_si >= 0 && card.leaf_index == 1 && card.reserved == 0                  // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_makefile_types`] before releasing `MAKEFILE_TYPES_BATON_BIT`
 * (`0x01`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`MakefileTypesFlightCard`] seeking leaf baton release.
 *
 * # Returns
 * `Ok(MAKEFILE_TYPES_BATON_BIT)` (`0x01`) when all Commit Law invariants pass cleanly.
 *
 * # Errors
 * Returns `Err("E-LANG-0604")` whenever [`can_commit_makefile_types`] returns `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal emits `[E-LANG-0604 | Tryte5 243/0xF3 Halt]` (`DIAG_LANG_MAKE_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_makefile_types_baton(                                                                            // | || [C.4] FN_CMT0   ||
    card: &MakefileTypesFlightCard,                                                                                  // | || [C.4] FN_CMT1   ||
) -> Result<u32, &'static str> {                                                                                     // | || [C.4] FN_CMT    ||
    if can_commit_makefile_types(card) { Ok(MAKEFILE_TYPES_BATON_BIT) } else { Err("E-LANG-0604") }                // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes Makefile lexical guards cleanly so targets and commands parse accurately.       : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Exposes `MakefileScanOutcome`, Python/target guards, 4 DAR codes & `0x01` seal.  : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B Makefile types (`0x01`) leaf closing with 12B/16B PODs.         : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=operational | t4_state=+1:PROCEED | t4_positions=4       : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ double_rail=true | proof_bound=true | commit_mode=pass_on | witness_states=4 | no_leak=true: || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ audience=tri | schema_tier=standard | third_key=true | subsections=4 | groups=4            : || [C.5] CONTR_3   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Lexical guards, outcome types & 4 DAR codes clear `0x01` baton cleanly.    : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Standby Makefile types posture resting calmly at `0:AWAIT`.                : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Helper or target invariant mismatch isolated before scanning runs.         : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Rung-6 interlock or self-audit trip stops fail-closed (`E-LANG-0604`).     : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Psalms 65:9 (open:WEB) [C61.50[-0+0+]]                                                   : || [C.5] 3RD_KEY   ||
// ||   :   "You visit the earth, and water it. You greatly enrich it. The river of God is full of water. You provide   : || [C.5] 3RD_TXT   ||
// ||   :    them grain, for so you have ordained it."                                                                  : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
