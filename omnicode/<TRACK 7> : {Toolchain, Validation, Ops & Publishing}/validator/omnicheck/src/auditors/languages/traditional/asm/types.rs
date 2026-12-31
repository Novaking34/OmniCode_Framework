// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7B Assembly Auditor Types Leaf     | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/languages/traditional/asm/types.rs                              | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.languages.traditional.asm.types                     | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.traditional.asm                                    | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7B (`0x0100`) - NASM/GAS Assembly Auditor Types, Dialects & DAR Constants (`0x01`)  | || [M.2] LAYER     ||
// || | @archetype     rust_lib | rust_auditor | std_only | zero_deps | zero_unsafe | tier_1_working                    | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_module ] | Option A 143+1 LF = 144 B | Rust 2024                           | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-30                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-30                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Rust Seams ([MIN/REQ]) ]------------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck` Wing 7B Assembly Capsule)                     | || [M.4] SYSTEM    ||
// || | @role          Define Assembly Auditor Identity, NASM/GAS Dialect Modes, Scan PODs & `DIAG_LANG_ASM_*` Codes    | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7B Assembly Types Leaf)                      | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(1) stack POD contracts & `16B` Proof Sheet across NASM `.asm`/`.nasm`/`.inc` & GAS `.s`/`.S`   | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x01 (types) | IDEAL=NASM + GAS | MAX=All Track 0..7 Boot & Silicon Files   | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: asm/mod.rs | below: Rungs 1..6 (`0x007F`) | out: asm/scan.rs, asm/verify.rs              | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Strict downward DAG over Rungs 1..6 (`0x007F`); zero sibling language imports.                | || [M.6] INVAR 2   ||
// || |                3. Pins `ASM_AUDITOR_ID`, `AsmDialect`, `AsmTargetKind`, `AsmScanOutcome` & `1301..1304`.        | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Job 19:24                                                                                      : || [Z:-1] KJV (0)  ||
// ||   :   "That they were graven with an iron pen and lead in the rock for ever!"                                     : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Jeremiah 15:12                                                                                 : || [Z:-1] WEB (+1) ||
// ||   :   "Can one break iron, even iron from the north, and brass?"                                                  : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C54.199[+00-0]] (Job 19:24) | [C79.130[00+00]] (Jeremiah 15:12) dual-witness coordinates      : || [Z:-1] ANCHOR   ||
// ||   : @principle     Clear NASM and GAS dialect types engrave freestanding silicon rules with iron-clad precision   : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:29fffa1968d3d76c47181978:281426bd93f883afd0b5b9f0671c936dd0536eaab61e5cef      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Names the plain safety rules for low-level CPU assembly files -- clear architecture  : || [M.8] HUMAN     ||
// ||   :     mode, non-executable W^X stack seals, zero heap calls, and helpful comments above exported routines.      : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Centralizes `ASM_AUDITOR_ID`, `AsmDialect`, `AsmTargetKind`, `AsmScanOutcome`, : || [M.8] INTERMED  ||
// ||   :     and quote/comment-safe rail & heap-symbol helpers shared cleanly between `asm::scan` and `asm::verify`.   : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Wing-7B Assembly types leaf (`0x01`) binding `DIAG_LANG_ASM_*`        : || [M.8] ENGINE    ||
// ||   :     (`1301..1304`), 12B FlightCard & 16B ProofSheet PODs strictly downward over Rungs `1..6` (`0x007F`).      : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, NASM/GAS assembly taxonomy, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2. : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Assembly Types & PODs             | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Module Doc | [O.2] Imports | [O.3] Pins | [O.4] PODs | [O.5] Model | [O.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: OPENING INDEX (class=rust_opening.lib | O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------------------+ || [REQ] O.0 INDEX ||
// || | - [O.1] [MIN/REQ] Module Docstring : Closed `/*! ... */` multi-line crate header for `asm::types`.              | || [O.0] ITEM_1    ||
// || | - [O.2] [MIN/REQ] Downward Imports : Rung 1..6 sealed constants & `DIAG_LANG_ASM_*` presets.                    | || [O.0] ITEM_2    ||
// || | - [O.3] [MIN/REQ] Static Pins      : `ASM_TYPES_INTERFACE_REV`, `ASM_TYPES_BATON_BIT` (`0x01`) & IDs.           | || [O.0] ITEM_3    ||
// || | - [O.4] [STD]     Ontology & PODs  : `AsmLeafStatus`, `AsmDialect`, `AsmTargetKind`, `AsmScanOutcome` & PODs.   | || [O.0] ITEM_4    ||
// || | - [O.5] [STD]     Mental Model     : Tri-Audience summary explaining NASM & GAS assembly taxonomy.              | || [O.0] ITEM_5    ||
// || | - [O.6] [STD]     Intake Posture   : `@intake_posture` gate locking Hemisphere X before Block 3 executes.       | || [O.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation Standard | Z=0 DOCSTRING ]--------------------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Publishes closed multi-line `/*! ... */` rustdoc for `traditional::asm::types`.                     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps crate-level rustdoc clean under `RUSTDOCFLAGS="-D warnings"` with zero right-rail bleed.      | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed inner doc comment naming NASM/GAS dialects, DAR codes (`1301..1304`) & Option A bounds.      | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: `asm::types` Crate Module Docstring ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Taxonomy, NASM/GAS dialect classifier, lexical guards, scan outcome carrier, and C-ABI PODs
 * for the Wing-7B Assembly auditor capsule (`traditional::asm::types`, baton `0x01`).
 *
 * # Purpose
 * Isolates pure assembly auditing structures (`AsmLeafStatus`, `AsmDialect`, `AsmTargetKind`,
 * `AsmScanOutcome`), `ASM_AUDITOR_ID`, comment-safe rail & heap-symbol helpers, and fixed
 * 12B/16B POD records from scanning (`asm::scan`) and policy verification (`asm::verify`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1301 | Tryte5 244/0xF4 Rollback]`: Missing NASM/GAS mode/section or dry-run fault.
 * - `[E-LANG-1302 | Tryte5 244/0xF4 Rollback]`: Missing/exec `.note.GNU-stack` or heap symbol.
 * - `[W-LANG-1303 | Tryte5 245/0xF5 Await]`: Advisory exported symbol docblock warning.
 * - `[E-LANG-1304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Self-audit or Commit Law failure.
 */                                                                                                                  // | || [O.1] MOD_DOCE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Approved Downward Crate Imports | Z=0 IMPORTS ]--------------------------------------------------------+ || [O.2] IMPORTS   ||
// || | DOC: WHAT - Imports Rung-1 `Tryte5Trunk` + `DIAG_LANG_ASM_*` presets, `Path`, and Rung-6 `FRAMEWORK_SEALED`.    | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward DAG flow into Wing 7B with zero upward or lateral imports.                 | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports only (`zero_deps`, zero glob imports).                                       | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Approved Downward Crate Imports ([MIN/REQ]) ]------------------------------------------------------ | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Rung 1..6 Types & `DIAG_LANG_ASM_*` Imports ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PATH  ||
pub use crate::error::{                                                                                              // | || [O.2] USE_ER0   ||
    DIAG_LANG_ASM_DIRECTIVE_OR_BITS, DIAG_LANG_ASM_DOCBLOCK_WARN,                                                    // | || [O.2] USE_ER1   ||
    DIAG_LANG_ASM_SELF_AUDIT_HALT, DIAG_LANG_ASM_WX_STACK_OR_ALLOC, Tryte5Trunk,                                     // | || [O.2] USE_ER2   ||
};                                                                                                                   // | || [O.2] USE_ERE   ||
use crate::auditors::framework::FRAMEWORK_SEALED;                                                                    // | || [O.2] USE_FW    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Leaf Baton & Module Identity Pins | Z=0 CONSTANTS ]--------------------------------+ || [O.3] PINS      ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x01`, `ASM_AUDITOR_ID`, `ASM_TYPES_MODULE_ID` & forbidden heap symbols.   | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Wing-7B Assembly capsule identity and static ABI calipers in Block 4 `A.1`.                 | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Compile-time `pub const` pins verified by `const _: () = assert!(...)` in Block 4 `A.1`.            | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Immutable Revision, Leaf Baton & Module Identifiers ([MIN/REQ]) ]---------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Rev 5, Baton `0x01`, Module IDs & Forbidden Heap Table ] - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/**
 * Immutable interface revision pin for `traditional::asm::types` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed at `5`; mismatch halts [`eval_asm_types_status`] fail-closed.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Emitted on revision drift.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const ASM_TYPES_INTERFACE_REV: u32 = 5;                                                                        // ==| || [PIN] REV=5     ||
/**
 * Earned intra-capsule baton bit for `traditional::asm::types` (`0x01`).
 *
 * # Value & Invariants
 * Disjoint bit `0x01` rolled by `asm/mod.rs` into capsule mask `0x07`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Withheld if proof fails.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const ASM_TYPES_BATON_BIT: u32 = 0x01;                                                                         // ==| || [PIN] BIT=0x01  ||
/**
 * Canonical dot-separated identifier for the NASM/GAS assembly auditor.
 *
 * # Value & Invariants
 * Published to `traditional::TRADITIONAL_AUDITORS` and Track 7 CLI registry consumers.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Pinned non-empty in Block 4 `A.1`.
 */                                                                                                                  // | || [O.3] DOC_AID   ||
pub const ASM_AUDITOR_ID: &str = "omnicode.track7.validator.omnicheck.auditors.asm";                               // ==| || [PIN] AUD_ID    ||
/**
 * Canonical dot-separated module identity constant for `asm::types` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Published to `asm/mod.rs` submodule roster and verified non-empty in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Empty ID fails leaf commit gate.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const ASM_TYPES_MODULE_ID: &str =                                                                                // | || [O.3] MID_DEF   ||
    "omnicode.track7.validator.omnicheck.auditors.languages.traditional.asm.types";                                // ==| || [PIN] MOD_ID    ||
/**
 * Bounded list of forbidden dynamic heap allocator symbols under `ALLOC_ZERO_HEAP`.
 *
 * # Value & Invariants
 * Matches bare whole-word symbols (`malloc`, `calloc`, `realloc`, `free`) outside comments.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1302 | Tryte5 244/0xF4 Rollback]`: Any active hit rejects the assembly unit.
 */                                                                                                                  // | || [O.3] DOC_HP    ||
pub const FORBIDDEN_ASM_HEAP_SYMBOLS: [&str; 4] = ["malloc", "calloc", "realloc", "free"];                         // ==| || [PIN] HEAP_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Assembly Dialect, Target Kind, Scan Outcome & C-ABI PODs | Z=0 ONTOLOGY ]------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `AsmLeafStatus`, `AsmDialect`, `AsmTargetKind`, `AsmScanOutcome` & 12B/16B PODs.            | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps pure assembly lexical scanning cleanly decoupled from `CheckReport` mutation in `asm::verify`.| || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(i8)]`/`#[repr(u8)]` enums + `#[repr(C)]` 12B/16B PODs verified in Block 4 `A.1`.            | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: T4 Status, Dialect/Target Enums, Scan Outcome & POD Records ([STD]) ]------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Status, Dialect, Target, Scan Carrier & 12B/16B PODs ] - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 outcome for `traditional::asm` leaf self-audits and proof sheets (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: All leaf invariants verified cleanly.
 * - `Await (0)`: Standby or partial observation resting cleanly.
 * - `Rollback (-1)`: Recoverable assembly policy or syntax failure.
 * - `Halt (-2)`: Hard ABI caliper or self-audit invariant tripwire.
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` (`1` byte, alignment `1`), pinned statically in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Hard tripwire status `-2`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum AsmLeafStatus {                                                                                             // | || [O.4] ST_DEF    ||
    /** Nominal `+1:PROCEED` leaf verdict: all checks passed cleanly. */                                             // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Balanced `0:AWAIT` leaf verdict: standby or partial state resting cleanly. */                                // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** Reject `-1:ROLLBACK` leaf verdict: recoverable assembly rule fault isolated. */                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Fail-closed `NULL:HALT` leaf verdict (`-2`): hard invariant tripwire tripped. */                             // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Assembly syntax dialect distinguishing NASM (`.asm`/`.nasm`/`.inc`) from GNU GAS (`.s`/`.S`).
 *
 * # Variants
 * - `Nasm`: Netwide Assembler syntax using `;` line comments and semicolon Option A rails.
 * - `Gas`: GNU Assembler / C-preprocessed syntax using C-block comments and Option A rails.
 *
 * # ABI & Memory Layout
 * `#[repr(u8)]` (`1` byte, alignment `1`), pinned in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1301 | Tryte5 244/0xF4 Rollback]`: Governs directive and external assembler checks.
 */                                                                                                                  // | || [O.4] DOC_DIA   ||
#[repr(u8)]                                                                                                          // | || [O.4] DIA_REPR  ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] DIA_DRV   ||
pub enum AsmDialect {                                                                                                // | || [O.4] DIA_DEF   ||
    /** NASM assembly source or include fragment (`.asm`, `.nasm`, `.inc`). */                                       // | || [O.4] DIA_D1    ||
    Nasm = 0,                                                                                                        // | || [O.4] DIA_NASM  ||
    /** GNU GAS assembly source (`.s`, `.S`). */                                                                     // | || [O.4] DIA_D2    ||
    Gas = 1,                                                                                                         // | || [O.4] DIA_GAS   ||
}                                                                                                                    // | || [O.4] DIA_END   ||
/**
 * Execution target classification governing ELF W^X stack rules vs flat 16-bit MBR boot sectors.
 *
 * # Variants
 * - `ElfObject`: Standard ELF32/ELF64 relocatable object requiring `.note.GNU-stack` in Block 5.
 * - `BootSector16`: Real-mode 16-bit flat binary sector (`[BITS 16]`/`[ORG]`/`0xAA55`, no ELF).
 * - `IncludeFragment`: Shared `.inc` macro/equate header included by sibling assembly units.
 *
 * # ABI & Memory Layout
 * `#[repr(u8)]` (`1` byte, alignment `1`), pinned in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1302 | Tryte5 244/0xF4 Rollback]`: Exempts `BootSector16` & `IncludeFragment`.
 */                                                                                                                  // | || [O.4] DOC_TGT   ||
#[repr(u8)]                                                                                                          // | || [O.4] TGT_REPR  ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] TGT_DRV   ||
pub enum AsmTargetKind {                                                                                             // | || [O.4] TGT_DEF   ||
    /** Standard ELF relocatable assembly object requiring W^X `.note.GNU-stack`. */                                 // | || [O.4] TGT_D1    ||
    ElfObject = 0,                                                                                                   // | || [O.4] TGT_ELF   ||
    /** 16-bit real-mode MBR/boot sector flat binary (`bits 16`/`org`/`0xAA55`). */                                  // | || [O.4] TGT_D2    ||
    BootSector16 = 1,                                                                                                // | || [O.4] TGT_MBR   ||
    /** Shared `.inc` include fragment carrying equates or macros only. */                                           // | || [O.4] TGT_D3    ||
    IncludeFragment = 2,                                                                                             // | || [O.4] TGT_INC   ||
}                                                                                                                    // | || [O.4] TGT_END   ||
/**
 * Complete read-only assembly scan findings emitted by `asm::scan` for `asm::verify`.
 *
 * # Fields
 * - `dialect`: Detected [`AsmDialect`] (`Nasm` vs `Gas`).
 * - `target_kind`: Classified [`AsmTargetKind`] (`ElfObject`, `BootSector16`, `IncludeFragment`).
 * - `has_mode_or_section`: `true` when mode (`[BITS]`, `.code*`) or section directives appear.
 * - `has_gnu_stack_wx`: `true` when a non-executable `.note.GNU-stack` section is declared.
 * - `exec_stack_lines`: 1-based line numbers declaring an executable `.note.GNU-stack`.
 * - `heap_call_lines`: `(line_no, sym)` active heap allocator hits (`malloc`/`calloc`/`free`).
 * - `undoc_global_lines`: `(line_no, sym)` exported globals missing a preceding doc comment.
 *
 * # Invariants
 * Pure read-only observation carrier with zero side effects on `CheckReport`.
 *
 * # Diagnostic & DAR Codes
 * Mapped by `asm::verify` onto `DIAG_LANG_ASM_DIRECTIVE_OR_BITS` (`1301`),
 * `DIAG_LANG_ASM_WX_STACK_OR_ALLOC` (`1302`), and `DIAG_LANG_ASM_DOCBLOCK_WARN` (`1303`).
 */                                                                                                                  // | || [O.4] DOC_SCO   ||
#[derive(Clone, Debug, PartialEq, Eq)]                                                                               // | || [O.4] SCO_DRV   ||
pub struct AsmScanOutcome {                                                                                          // | || [O.4] SCO_DEF   ||
    /** Detected assembly syntax dialect (`Nasm` or `Gas`). */                                                       // | || [O.4] SCO_F1    ||
    pub dialect: AsmDialect,                                                                                         // | || [O.4] SCO_DIA   ||
    /** Classified output target (`ElfObject`, `BootSector16`, or `IncludeFragment`). */                             // | || [O.4] SCO_F2    ||
    pub target_kind: AsmTargetKind,                                                                                  // | || [O.4] SCO_TGT   ||
    /** `true` when active NASM/GAS mode, section, or symbol directives are present. */                              // | || [O.4] SCO_F3    ||
    pub has_mode_or_section: bool,                                                                                   // | || [O.4] SCO_MOD   ||
    /** `true` when a non-executable `.note.GNU-stack` W^X section is present. */                                    // | || [O.4] SCO_F4    ||
    pub has_gnu_stack_wx: bool,                                                                                      // | || [O.4] SCO_WX    ||
    /** 1-based lines declaring an executable `.note.GNU-stack` section. */                                          // | || [O.4] SCO_F5    ||
    pub exec_stack_lines: Vec<usize>,                                                                                // | || [O.4] SCO_EXS   ||
    /** 1-based lines invoking or referencing forbidden heap symbols (`ALLOC_ZERO_HEAP`). */                         // | || [O.4] SCO_F6    ||
    pub heap_call_lines: Vec<(usize, &'static str)>,                                                                 // | || [O.4] SCO_HP    ||
    /** Exported `global`/`.globl` symbols missing a preceding doc comment line. */                                  // | || [O.4] SCO_F7    ||
    pub undoc_global_lines: Vec<(usize, String)>,                                                                    // | || [O.4] SCO_DOC   ||
}                                                                                                                    // | || [O.4] SCO_END   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `asm::types` leaf readiness.
 *
 * # Fields
 * - `baton_mask`: Earned leaf baton (`0x01` when ready, else `0x00`).
 * - `dar_code`: Escalation subcode (`0` clean, `1304` halt).
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `leaf_index` / `reserved`: Leaf ordinal (`1`) and zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Emitted on halt card projection.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct AsmTypesFlightCard {                                                                                      // | || [O.4] FC_DEF    ||
    /** Earned intra-capsule baton bitmask (`0x01` when ready, else `0x00`). */                                      // | || [O.4] FC_F1     ||
    pub baton_mask: u32,                                                                                             // | || [POD] BATON     ||
    /** DAR diagnostic subcode (`0` when clean, `1304` on self-audit halt). */                                       // | || [O.4] FC_F2     ||
    pub dar_code: u32,                                                                                               // | || [POD] DAR       ||
    /** Macro CPI- rail ground clarity (`+1` clear, `-2` trip). */                                                   // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /** Micro -SI execution verdict (`+1`, `0`, `-1`, `-2`). */                                                      // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /** Leaf ordinal inside the Assembly capsule (`1` for `types`). */                                               // | || [O.4] FC_F5     ||
    pub leaf_index: u8,                                                                                              // | || [POD] LEAF      ||
    /** Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`). */                                      // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized in `asm::types` Block 4.
 *
 * # Fields
 * - `earned_baton`: Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
 * - `criteria_mask`: 4-bit section pass mask (`0x000F` full pass).
 * - `escalation_code`: Zero when clean, else `1304` (`E-LANG-1304`).
 * - `sec1_verify..sec4_emerge`: Section 1..4 verdicts (`+1/0/-1/-2`).
 * - `validity` / `soundness` / `t4_verdict` / `reserved`: Formal proof summary and zero pad.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `16` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Non-zero `escalation_code = 1304`.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct AsmTypesProofSheet {                                                                                      // | || [O.4] PS_DEF    ||
    /** Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`). */                                     // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across Section 1..Section 4 (`0x000F` full pass). */                                      // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else DAR escalation subcode `1304` (`E-LANG-1304`). */                                      // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 static ABI caliper verdict (`+1` or `-2`). */                                                      // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 runtime self-audit verdict (`+1` or `-2`). */                                                      // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 triad gate verdict (`+1`, `0`, `-1`, or `-2`). */                                                  // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /** Section 4 emergent leaf readiness verdict (`+1`, `0`, `-1`, or `-2`). */                                     // | || [O.4] PS_F7     ||
    pub sec4_emerge: i8,                                                                                             // | || [POD] PS_S4     ||
    /** Formal validity (`+1` VALID, `-1` INVALID, `-2` CONFUSED). */                                                // | || [O.4] PS_F8     ||
    pub validity: i8,                                                                                                // | || [POD] PS_VAL    ||
    /** Live soundness (`+1` SOUND, `0` AWAIT, `-1` UNSOUND). */                                                     // | || [O.4] PS_F9     ||
    pub soundness: i8,                                                                                               // | || [POD] PS_SND    ||
    /** Monotone meet (`min`) across `sec1_verify..sec4_emerge`. */                                                  // | || [O.4] PS_F10    ||
    pub t4_verdict: i8,                                                                                              // | || [POD] PS_T4     ||
    /** Explicit zero alignment tail locking exact 16-byte C-ABI size (`0`). */                                      // | || [O.4] PS_F11    ||
    pub reserved: u8,                                                                                                // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Keeps assembly code safe, freestanding, W^X stack-protected, and clearly documented.   : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Centralizes `AsmDialect`, `AsmTargetKind`, `AsmScanOutcome`, heap symbol bans,   : || [O.5] INTERMED  ||
// ||   :   and `DIAG_LANG_ASM_1301..1304` cleanly for `asm::scan` and `asm::verify`.                                   : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B Assembly types leaf (`0x01`) downward over Rungs `1..6`         : || [O.5] ENGINE    ||
// ||   :   (`0x007F`), locking 12B/16B `#[repr(C)]` POD layouts inside Static Hemisphere X before Block 3 executes.    : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Assembly Lexical Guards & Status Gate     | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Dialect & Rail | [B.2] Heap & Global Guard | [B.3] Status Gate | [B.4] WHY    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION ]---------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Dialect & Rail     : `classify_asm_dialect` & `strip_asm_option_a_rail`.           | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Heap & Global      : `has_forbidden_asm_heap_symbol` & `extract_asm_global_symbol`.| || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [MIN/REQ] Leaf Status Gate   : `eval_asm_types_status` pure T4 selector (`+1/0/-1/-2`).      | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate   : Operational Assembly types boundary + `@body_contract`.       | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Assembly Dialect Classifier & Option A Right-Rail Stripper | Z=0 LEXICAL ]--------------------+ || [B.1] LEXICAL   ||
// || | DOC: WHAT - Classifies NASM vs GAS extensions and strips Option A right comment rails cleanly.                  | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps active instruction extraction clean across bare and Option A 143-col framed `.asm`/`.S` code. | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Extension match plus right-hand `; | ||` and C-block rail token stripping.                          | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Dialect Classifier & Option A Rail Stripper ([MIN/REQ]) ]------------------------------------------ | || [B.1.1] DIA_FNS ||
// || | - - [ Group B.1.1.a: `classify_asm_dialect` & `strip_asm_option_a_rail` ] - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Classifies an assembly source path into [`AsmDialect::Nasm`] or [`AsmDialect::Gas`].
 *
 * # Arguments
 * - `path`: Candidate assembly source or include file path.
 *
 * # Returns
 * [`AsmDialect::Gas`] for `.s` and `.S` extensions; [`AsmDialect::Nasm`] for `.asm`, `.nasm`,
 * `.inc`, and any default fallback.
 *
 * # Panics & Invariants
 * Pure path-extension classifier; never panics and performs zero disk I/O.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1301 | Tryte5 244/0xF4 Rollback]`: Drives dialect-aware directive scanning.
 */                                                                                                                  // | || [B.1] DOC_DIA   ||
#[must_use]                                                                                                          // | || [B.1] MU_DIA    ||
pub fn classify_asm_dialect(path: &Path) -> AsmDialect {                                                             // | || [B.1] FN_DIA    ||
    match path.extension().and_then(|e| e.to_str()) {                                                                // | || [B.1] DIA_M     ||
        Some("s" | "S") => AsmDialect::Gas,                                                                          // | || [B.1] DIA_G     ||
        _ => AsmDialect::Nasm,                                                                                       // | || [B.1] DIA_N     ||
    }                                                                                                                // | || [B.1] DIA_ME    ||
}                                                                                                                    // | || [B.1] FN_DIAE   ||
/**
 * Strips a semicolon or C-block Option A right-hand hotlink rail from `line`.
 *
 * # Arguments
 * - `line`: Single trimmed-LF line of NASM or GAS assembly source.
 * - `dialect`: Active [`AsmDialect`] selecting `;` vs C-block rail delimiters.
 *
 * # Returns
 * Active left-hand slice with any trailing Option A right-gutter rail and padding removed.
 *
 * # Panics & Invariants
 * Pure borrowed slice helper with zero allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Prevents `[E-LANG-1302]` / `[W-LANG-1303]` from inspecting right-gutter hotlink tags.
 */                                                                                                                  // | || [B.1] DOC_STR   ||
#[must_use]                                                                                                          // | || [B.1] MU_STR    ||
pub fn strip_asm_option_a_rail(line: &str, dialect: AsmDialect) -> &str {                                            // | || [B.1] FN_STR    ||
    let markers: &[&str] = match dialect {                                                                           // | || [B.1] STR_M0    ||
        AsmDialect::Nasm => &["; ==| ||", "; =| ||", "; | ||"],                                                      // | || [B.1] STR_MN    ||
        AsmDialect::Gas => &["/* ==| ||", "/* =| ||", "/* | ||"],                                                    // | || [B.1] STR_MG    ||
    };                                                                                                               // | || [B.1] STR_ME    ||
    for &tok in markers {                                                                                            // | || [B.1] STR_LP    ||
        if let Some(pos) = line.rfind(tok) {                                                                         // | || [B.1] STR_IF    ||
            return line[..pos].trim_end();                                                                           // | || [B.1] STR_RET   ||
        }                                                                                                            // | || [B.1] STR_IFE   ||
    }                                                                                                                // | || [B.1] STR_LPE   ||
    line.trim_end()                                                                                                // ==| || [B.1] STR_DEF   ||
}                                                                                                                    // | || [B.1] FN_STRE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Comment-Safe Heap Symbol Guard & Global Symbol Extractor | Z=0 GUARDS ]---------------------+ || [B.2] GUARDS    ||
// || | DOC: WHAT - Strips comments/strings to catch `ALLOC_ZERO_HEAP` violations & extracts `global`/`.globl` names.   | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates false positives in docstrings or banner strings while catching real allocator calls.     | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Byte-level quote/comment stripper + whole-word token scanner inside `B.2.1`.                        | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Comment/String Stripper, Heap Guard & Global Extractor ([MIN/REQ]) ]------------------------------- | || [B.2.1] GRD_FNS ||
// || | - - [ Group B.2.1.a: `strip_asm_comment_and_strings`, `has_forbidden_asm_heap_symbol` & `extract_asm_global` ] -| || [GRP] B.2.1.a   ||
/**
 * Strips string literals and inline comments from an active assembly line (`;`, `//`, C-block).
 *
 * # Arguments
 * - `active`: Active assembly line already stripped of any Option A right-gutter rail.
 * - `dialect`: Active [`AsmDialect`] selecting comment tokens (`;` vs C-block / `//`).
 *
 * # Returns
 * Owned `String` holding active assembly tokens with quoted strings and inline comments blanked.
 *
 * # Panics & Invariants
 * Pure byte scanner handling escape backslashes cleanly; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Supports `[E-LANG-1302 | Tryte5 244/0xF4 Rollback]` zero-heap symbol detection.
 */                                                                                                                  // | || [B.2] DOC_CS    ||
#[must_use]                                                                                                          // | || [B.2] MU_CS     ||
pub fn strip_asm_comment_and_strings(active: &str, dialect: AsmDialect) -> String {                                  // | || [B.2] FN_CS     ||
    let bytes = active.as_bytes();                                                                                   // | || [B.2] CS_B      ||
    let mut out = String::with_capacity(bytes.len());                                                                // | || [B.2] CS_O      ||
    let mut i = 0usize;                                                                                              // | || [B.2] CS_I      ||
    let mut quote: u8 = 0;                                                                                           // | || [B.2] CS_Q      ||
    let mut in_cblock = false;                                                                                       // | || [B.2] CS_CB     ||
    while i < bytes.len() {                                                                                          // | || [B.2] CS_LP     ||
        let b = bytes[i];                                                                                            // | || [B.2] CS_CUR    ||
        if in_cblock {                                                                                               // | || [B.2] CS_C0     ||
            if b == b'*' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {                                            // | || [B.2] CS_C1     ||
                in_cblock = false;                                                                                   // | || [B.2] CS_C2     ||
                i += 2;                                                                                              // | || [B.2] CS_C3     ||
            } else {                                                                                                 // | || [B.2] CS_C4     ||
                i += 1;                                                                                              // | || [B.2] CS_C5     ||
            }                                                                                                        // | || [B.2] CS_C6     ||
            continue;                                                                                                // | || [B.2] CS_C7     ||
        }                                                                                                            // | || [B.2] CS_CE     ||
        if quote != 0 {                                                                                              // | || [B.2] CS_Q0     ||
            if b == b'\\' && i + 1 < bytes.len() { i += 2; continue; }                                               // | || [B.2] CS_Q1     ||
            if b == quote { quote = 0; }                                                                             // | || [B.2] CS_Q2     ||
            out.push(' ');                                                                                           // | || [B.2] CS_Q3     ||
            i += 1;                                                                                                  // | || [B.2] CS_Q4     ||
            continue;                                                                                                // | || [B.2] CS_Q5     ||
        }                                                                                                            // | || [B.2] CS_QE     ||
        if b == b'"' || b == b'\'' { quote = b; out.push(' '); i += 1; continue; }                                   // | || [B.2] CS_QO     ||
        if dialect == AsmDialect::Nasm && b == b';' { break; }                                                       // | || [B.2] CS_NS     ||
        if dialect == AsmDialect::Gas && b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {                  // | || [B.2] CS_SL0    ||
            break;                                                                                                   // | || [B.2] CS_SL1    ||
        }                                                                                                            // | || [B.2] CS_SLE    ||
        if dialect == AsmDialect::Gas && b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {                  // | || [B.2] CS_BO0    ||
            in_cblock = true;                                                                                        // | || [B.2] CS_BO1    ||
            out.push(' ');                                                                                           // | || [B.2] CS_BO2    ||
            i += 2;                                                                                                  // | || [B.2] CS_BO3    ||
            continue;                                                                                                // | || [B.2] CS_BO4    ||
        }                                                                                                            // | || [B.2] CS_BOE    ||
        out.push(b as char);                                                                                         // | || [B.2] CS_PSH    ||
        i += 1;                                                                                                      // | || [B.2] CS_INC    ||
    }                                                                                                                // | || [B.2] CS_LPE    ||
    out                                                                                                            // ==| || [B.2] CS_RET    ||
}                                                                                                                    // | || [B.2] FN_CSE    ||
/**
 * Detects any active forbidden dynamic heap symbol (`malloc`, `calloc`, `realloc`, `free`).
 *
 * # Arguments
 * - `active`: Active assembly line already stripped of any Option A right-gutter rail.
 * - `dialect`: Active [`AsmDialect`] controlling comment stripping.
 *
 * # Returns
 * `Some(sym)` for the first whole-word forbidden heap symbol in active code, else `None`.
 *
 * # Panics & Invariants
 * Checks strict identifier word boundaries so labels like `free_list` never false-positive.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1302 | Tryte5 244/0xF4 Rollback]`: Drives `ALLOC_ZERO_HEAP` enforcement.
 */                                                                                                                  // | || [B.2] DOC_HP    ||
#[must_use]                                                                                                          // | || [B.2] MU_HP     ||
pub fn has_forbidden_asm_heap_symbol(active: &str, dialect: AsmDialect) -> Option<&'static str> {                    // | || [B.2] FN_HP     ||
    let cleaned = strip_asm_comment_and_strings(active, dialect);                                                    // | || [B.2] HP_CLN    ||
    for tok in cleaned.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {                                   // | || [B.2] HP_LP     ||
        if tok.is_empty() { continue; }                                                                              // | || [B.2] HP_EMP    ||
        for &bad in &FORBIDDEN_ASM_HEAP_SYMBOLS {                                                                    // | || [B.2] HP_IN     ||
            if tok == bad { return Some(bad); }                                                                      // | || [B.2] HP_HIT    ||
        }                                                                                                            // | || [B.2] HP_INE    ||
    }                                                                                                                // | || [B.2] HP_LPE    ||
    None                                                                                                           // ==| || [B.2] HP_RET    ||
}                                                                                                                    // | || [B.2] FN_HPE    ||
/**
 * Extracts the exported symbol name from a NASM `global` or GAS `.globl`/`.global` directive.
 *
 * # Arguments
 * - `active`: Active assembly line already stripped of any Option A right-gutter rail.
 * - `dialect`: Active [`AsmDialect`] selecting `global` vs `.globl`/`.global`.
 *
 * # Returns
 * `Some(symbol_name)` when `active` declares an exported assembly symbol, else `None`.
 *
 * # Panics & Invariants
 * Pure slice extractor; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[W-LANG-1303 | Tryte5 245/0xF5 Await]`: Feeds advisory exported global docblock checks.
 */                                                                                                                  // | || [B.2] DOC_GLB   ||
#[must_use]                                                                                                          // | || [B.2] MU_GLB    ||
pub fn extract_asm_global_symbol(active: &str, dialect: AsmDialect) -> Option<&str> {                                // | || [B.2] FN_GLB    ||
    let t = active.trim();                                                                                           // | || [B.2] GLB_T     ||
    let mut parts = t.split_whitespace();                                                                            // | || [B.2] GLB_PT    ||
    let head = parts.next()?;                                                                                        // | || [B.2] GLB_HD    ||
    let is_export = match dialect {                                                                                  // | || [B.2] GLB_M0    ||
        AsmDialect::Nasm => head.eq_ignore_ascii_case("global"),                                                     // | || [B.2] GLB_MN    ||
        AsmDialect::Gas => {                                                                                         // | || [B.2] GLB_MG0   ||
            head.eq_ignore_ascii_case(".globl") || head.eq_ignore_ascii_case(".global")                              // | || [B.2] GLB_MG1   ||
        }                                                                                                            // | || [B.2] GLB_MGE   ||
    };                                                                                                               // | || [B.2] GLB_ME    ||
    if !is_export { return None; }                                                                                   // | || [B.2] GLB_NO    ||
    let sym = parts.next()?.trim_end_matches([',', ':', ';']);                                                       // | || [B.2] GLB_SY    ||
    (!sym.is_empty()).then_some(sym)                                                                               // ==| || [B.2] GLB_RET   ||
}                                                                                                                    // | || [B.2] FN_GLBE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Leaf Status Evaluator | Z=0 GATE ]--------------------------------------------+ || [B.3] GATE      ||
// || | DOC: WHAT - Exposes `eval_asm_types_status` evaluating Rev 5 and readiness into `AsmLeafStatus`.                | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 Section 3 assertions and 16B Proof Sheet synthesis on one pure `const fn`.          | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Checks `FRAMEWORK_SEALED == 1`, `rev == 5`, and `ready` with zero heap allocation.                  | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Pure `const fn` Quad-State Status Evaluator ([MIN/REQ]) ]------------------------------------------ | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_asm_types_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Evaluates [`AsmLeafStatus`] for `asm::types` from ABI revision and helper self-check state.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 * - `ready`: `true` when downward `FRAMEWORK_SEALED` and lexical helpers hold cleanly.
 *
 * # Returns
 * - [`AsmLeafStatus::Halt`] (`-2`) if `FRAMEWORK_SEALED != 1` or `rev != 5`.
 * - [`AsmLeafStatus::Rollback`] (`-1`) if `ready` is `false`.
 * - [`AsmLeafStatus::Proceed`] (`+1`) otherwise.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1304 | Tryte5 243/0xF3 Halt]`: Maps directly to `Halt (-2)`.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_asm_types_status(rev: u32, ready: bool) -> AsmLeafStatus {                                         // | || [B.3] FN_EV     ||
    if FRAMEWORK_SEALED != 1 || rev != ASM_TYPES_INTERFACE_REV { AsmLeafStatus::Halt }                               // | || [B.3] EV_H      ||
    else if !ready { AsmLeafStatus::Rollback }                                                                       // | || [B.3] EV_R      ||
    else { AsmLeafStatus::Proceed }                                                                                // ==| || [B.3] EV_P      ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Keeps assembly dialect checks, zero-heap guards, and symbol docs sharp and honest.     : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Centralizes `classify_asm_dialect`, `strip_asm_option_a_rail`,                   : || [B.4] INTERMED  ||
// ||   :   `has_forbidden_asm_heap_symbol`, and `extract_asm_global_symbol` cleanly for `asm::scan` & `asm::verify`.   : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B `rust_body.lib` (`0x01`) handing pure assembly lexical guards   : || [B.4] ENGINE    ||
// ||   :   downward with zero report mutation (`no_leak=true`).                                                        : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | domain=toolchain | pure=true | no_leak=true | audience=tri               : || [B.4] CONTRACT  ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Assembly Types 4x4 Bench           | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Chambers: [A.0] Index | [A.1] Static | [A.2] Self-Audit | [A.3] DAR | [A.4] Tests | [A.5] Proof | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: AUDIT INDEX (class=rust_audit.lib | A.1..A.6 | AUDIT --> CLOSING) | Z=0 INDEX ]------------------------+ || [REQ] A.0 INDEX ||
// || | - [A.1]   [VERIFY]   Always Pass : 10 compile-time calipers locking Rung 6, Rev 5, DAR codes & 12B/16B PODs.    | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `asm_types_self_audit()` verifying dialect, rail, heap & global helpers.     | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    DAR Matrix  : `asm_types_triad_gate(rev)` + `DAR_MAP` escalation ledger (`1301..1304`).    | || [A.0] ITEM_3    ||
// || | - [A.4]   [UNIT]     Tests (1..4): Inline `#[cfg(test)]` suite proving lexical guards, DAR & `0x01` commit.     | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable 16B `asm_types_proof_sheet()` (1x eval -> `0x01` baton).          | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` handoff to Block 5 Closing.             | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 STATIC ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks `FRAMEWORK_SEALED == 1`, Rev 5, baton `0x01`, DAR subcodes `1301..1304` & 12B/16B PODs.       | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops compilation immediately if any ABI pin, enum size, or DAR code drifts.                        | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Ten zero-cost `const _: () = assert!(...)` assertions verified before runtime.                      | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Interlock, DAR Code & C-ABI Layout Assertions ([MIN/REQ]) ]--------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Ten Zero-Cost Compile-Time Assembly Types Calipers ] - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(FRAMEWORK_SEALED == 1);                                                                      // ==| || [A.1] FW_PIN    ||
const _: () = assert!(ASM_TYPES_INTERFACE_REV == 5 && ASM_TYPES_BATON_BIT == 0x01);                                // ==| || [A.1] REV_PIN   ||
const _: () = assert!(!ASM_TYPES_MODULE_ID.is_empty() && !ASM_AUDITOR_ID.is_empty());                              // ==| || [A.1] ID_PIN    ||
const _: () = assert!(DIAG_LANG_ASM_DIRECTIVE_OR_BITS.subcode == 1301);                                            // ==| || [A.1] D1301_PIN ||
const _: () = assert!(                                                                                               // | || [A.1] D1302_0   ||
    DIAG_LANG_ASM_WX_STACK_OR_ALLOC.subcode == 1302                                                                  // | || [A.1] D1302_1   ||
        && DIAG_LANG_ASM_DOCBLOCK_WARN.subcode == 1303                                                               // | || [A.1] D1303_1   ||
        && DIAG_LANG_ASM_SELF_AUDIT_HALT.subcode == 1304,                                                            // | || [A.1] D1304_1   ||
);                                                                                                                 // ==| || [A.1] D1304_E   ||
const _: () = assert!(core::mem::size_of::<AsmLeafStatus>() == 1);                                                 // ==| || [A.1] ENM_PIN   ||
const _: () = assert!(core::mem::size_of::<AsmDialect>() == 1);                                                    // ==| || [A.1] DIA_PIN   ||
const _: () = assert!(core::mem::size_of::<AsmTargetKind>() == 1);                                                 // ==| || [A.1] TGT_PIN   ||
const _: () = assert!(core::mem::size_of::<AsmTypesFlightCard>() == 12);                                           // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<AsmTypesProofSheet>() == 16);                                           // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (In-Memory Self-Audit Probe) | Z=0 VALIDATE ]------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies dialect classifier, rail stripper, heap guard & global extractor in memory.                | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Certifies pure assembly lexical helpers stay honest before `asm::scan` or `asm::verify` runs.       | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive `asm_types_self_audit()` returning static `E-LANG-1304` messages on drift.          | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive `asm_types_self_audit` Probe ([MIN/REQ]) ]----------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `asm_types_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Runs a non-destructive in-memory self-audit over `asm::types` lexical helpers.
 *
 * # Arguments
 * None (validates compiled dialect, rail, zero-heap, and global extractors in memory).
 *
 * # Returns
 * `Ok(())` when NASM/GAS dialects, Option A rails, heap guards, and global extractors pass.
 *
 * # Errors
 * Returns a static `[E-LANG-1304]` diagnostic string if any helper invariant fails.
 *
 * # Panics & Invariants
 * Never panics and performs zero disk I/O.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1304 | Tryte5 243/0xF3 Halt]`: Emitted on leaf self-audit failure.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn asm_types_self_audit() -> Result<(), &'static str> {                                                          // | || [A.2] FN_SA     ||
    if classify_asm_dialect(Path::new("boot.asm")) != AsmDialect::Nasm                                               // | || [A.2] SA_C1A    ||
        || classify_asm_dialect(Path::new("entry.S")) != AsmDialect::Gas                                             // | || [A.2] SA_C1B    ||
    {                                                                                                                // | || [A.2] SA_C1C    ||
        return Err("[E-LANG-1304] asm::types self-audit failed: dialect classification drifted");                    // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_C1E    ||
    if has_forbidden_asm_heap_symbol("call malloc", AsmDialect::Nasm) != Some("malloc")                              // | || [A.2] SA_C2A    ||
        || has_forbidden_asm_heap_symbol("; call malloc", AsmDialect::Nasm).is_some()                                // | || [A.2] SA_C2B    ||
        || has_forbidden_asm_heap_symbol("call free_list", AsmDialect::Gas).is_some()                                // | || [A.2] SA_C2C    ||
    {                                                                                                                // | || [A.2] SA_C2D    ||
        return Err("[E-LANG-1304] asm::types self-audit failed: zero-heap guard drifted");                           // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_C2E    ||
    if extract_asm_global_symbol("global omni_boot", AsmDialect::Nasm) != Some("omni_boot")                          // | || [A.2] SA_C3A    ||
        || extract_asm_global_symbol(".globl omni_entry", AsmDialect::Gas) != Some("omni_entry")                     // | || [A.2] SA_C3B    ||
    {                                                                                                                // | || [A.2] SA_C3C    ||
        return Err("[E-LANG-1304] asm::types self-audit failed: global extractor drifted");                          // | || [A.2] SA_E3     ||
    }                                                                                                                // | || [A.2] SA_C3E    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_RET    ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate & Tryte5 DAR Ledger | Z=0 TRIAD ]----------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `asm_types_triad_gate(rev)` and pins `DAR_MAP` for `DIAG_LANG_ASM_*`.                          | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) on revision drift or self-audit fault before releasing baton `0x01`.          | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `asm_types_self_audit()` then `eval_asm_types_status(rev, true)`.                             | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `asm_types_triad_gate` & O(1) DAR Fault Map ([STD]) ]---------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `asm_types_triad_gate` & O(1) `DAR_MAP` ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// || | DAR_MAP  : A.1=O.3_pins_12B@R20 | A.2=types_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5             | || [A.3] DAR_MAP   ||
/**
 * Runs the Wing-7B `asm::types` Signal Triad gate for revision `rev`.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 *
 * # Returns
 * [`AsmLeafStatus::Proceed`] when self-audit passes at Rev 5, else [`AsmLeafStatus::Halt`].
 *
 * # Panics & Invariants
 * Fails closed on any self-audit failure or revision mismatch; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1304 | Tryte5 243/0xF3 Halt]`: Returned whenever self-audit or revision fails.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn asm_types_triad_gate(rev: u32) -> AsmLeafStatus {                                                             // | || [A.3] FN_TG     ||
    if asm_types_self_audit().is_err() { return AsmLeafStatus::Halt; }                                               // | || [A.3] TG_SA     ||
    eval_asm_types_status(rev, true)                                                                               // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [UNIT] Section 4 - Four-Section Inline Unit Tests | Z=0 UNIT_TESTS ]-----------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Verifies dialect/rail stripping, heap/global guards, DAR tags & `0x01` baton commit.                | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Wing-7B `asm::types` stands fully verified under `cargo test --lib`.                       | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]` with zero test leakage outside Block 4.                      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section `asm::types` Unit Suite ([STD]) ]----------------------------------------------------- | || [A.4.1] SUITE   ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    /**
     * Section 1 (`Always Pass`) inline test verifying dialect detection & Option A rail stripping.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when NASM/GAS extensions classify cleanly and Option A rails strip accurately.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` on helper drift.
     *
     * # Diagnostic & DAR Codes
     * Confirms clean `+1:PROCEED` dialect and rail parsing without `[E-LANG-1301]`.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_asm_types_sec1_always_pass_dialect_and_rails() {                                                         // | || [A.4] T1_FN     ||
        assert_eq!(classify_asm_dialect(Path::new("boot.asm")), AsmDialect::Nasm);                                   // | || [A.4] T1_A1     ||
        assert_eq!(classify_asm_dialect(Path::new("macros.inc")), AsmDialect::Nasm);                                 // | || [A.4] T1_A2     ||
        assert_eq!(classify_asm_dialect(Path::new("entry.S")), AsmDialect::Gas);                                     // | || [A.4] T1_A3     ||
        assert_eq!(strip_asm_option_a_rail("ret ; | || [B.1] RET ||", AsmDialect::Nasm), "ret");                     // | || [A.4] T1_A4     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test verifying zero-heap symbol detection & comment safety.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when bare `malloc`/`free` calls trigger while comments, strings, and `free_list` pass.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on lexical guard regressions.
     *
     * # Diagnostic & DAR Codes
     * Exercises `[E-LANG-1302 | Tryte5 247/0xF7 EscapeDomain]` boundary precision.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_asm_types_sec2_never_fail_heap_guard_and_globals() {                                                     // | || [A.4] T2_FN     ||
        assert_eq!(has_forbidden_asm_heap_symbol("call malloc", AsmDialect::Nasm), Some("malloc"));                  // | || [A.4] T2_A1     ||
        assert_eq!(has_forbidden_asm_heap_symbol("callq free", AsmDialect::Gas), Some("free"));                      // | || [A.4] T2_A2     ||
        assert_eq!(has_forbidden_asm_heap_symbol("db \"malloc\", 0", AsmDialect::Nasm), None);                       // | || [A.4] T2_A3     ||
        assert_eq!(has_forbidden_asm_heap_symbol("call free_list", AsmDialect::Nasm), None);                         // | || [A.4] T2_A4     ||
        assert_eq!(extract_asm_global_symbol(".global kstart", AsmDialect::Gas), Some("kstart"));                    // | || [A.4] T2_A5     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test verifying DAR tags and `asm_types_self_audit`.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `E-LANG-1301..1304` (with `W-LANG-1303`) tags and triad gate pass cleanly.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on tag or self-audit drift.
     *
     * # Diagnostic & DAR Codes
     * Verifies `E-LANG-1301`, `E-LANG-1302`, `W-LANG-1303`, and `E-LANG-1304` tags cleanly.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_asm_types_sec3_invariants_dar_codes_and_self_audit() {                                                   // | || [A.4] T3_FN     ||
        assert_eq!(DIAG_LANG_ASM_DIRECTIVE_OR_BITS.format_tag(), "E-LANG-1301");                                     // | || [A.4] T3_A1     ||
        assert_eq!(DIAG_LANG_ASM_WX_STACK_OR_ALLOC.format_tag(), "E-LANG-1302");                                     // | || [A.4] T3_A2     ||
        assert_eq!(DIAG_LANG_ASM_DOCBLOCK_WARN.format_tag(), "W-LANG-1303");                                         // | || [A.4] T3_A3     ||
        assert_eq!(DIAG_LANG_ASM_SELF_AUDIT_HALT.format_tag(), "E-LANG-1304");                                       // | || [A.4] T3_A4     ||
        assert!(asm_types_self_audit().is_ok());                                                                     // | || [A.4] T3_A5     ||
        assert_eq!(asm_types_triad_gate(5), AsmLeafStatus::Proceed);                                                 // | || [A.4] T3_A6     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying 16B Proof Sheet, Flight Card & `0x01` commit.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `asm_types_proof_sheet` packs `0x01` and `commit_asm_types_baton` succeeds.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on proof or commit law regression.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x01` release without `[E-LANG-1304 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_asm_types_sec4_emergence_proof_sheet_and_commit() {                                                      // | || [A.4] T4_FN     ||
        let ps = asm_types_proof_sheet();                                                                            // | || [A.4] T4_PS     ||
        let card = asm_types_flight_card();                                                                          // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_asm_types_ready());                                                                               // | || [A.4] T4_RD     ||
        assert_eq!(commit_asm_types_baton(&card), Ok(ASM_TYPES_BATON_BIT));                                          // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `AsmTypesProofSheet` evaluating Sec 1..Sec 4 once (`1x`) & releasing `0x01`.        | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `asm/mod.rs` verify `asm::types` in O(1) without cascading re-evaluations.                     | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `asm_types_flight_card` and `is_asm_types_ready`.                            | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `asm_types_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `asm::types` criteria once (`1x`) and synthesizes a 16-byte [`AsmTypesProofSheet`].
 *
 * # Arguments
 * None (evaluates compiled static pins and [`asm_types_self_audit`] in a single pass).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`AsmTypesProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x01` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 1304` (`[E-LANG-1304 | Tryte5 243/0xF3 Halt]`) on failure.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn asm_types_proof_sheet() -> AsmTypesProofSheet {                                                               // | || [A.5] FN_PS     ||
    let s1: i8 = if FRAMEWORK_SEALED == 1 && ASM_TYPES_INTERFACE_REV == 5 { 1 } else { -2 };                         // | || [A.5] PS_S1     ||
    let s2: i8 = if asm_types_self_audit().is_ok() { 1 } else { -2 };                                                // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 {                                                                                        // | || [A.5] PS_S3A    ||
        eval_asm_types_status(ASM_TYPES_INTERFACE_REV, true) as i8                                                   // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3E    ||
    let s4: i8 = if s1 == 1 && s2 == 1 && ASM_TYPES_SEALED == 1 { s3 } else { -2 };                                  // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let validity: i8 = if s1 == 1 && s2 == 1 { 1 } else { -2 };                                                      // | || [A.5] PS_VAL    ||
    let soundness: i8 = if t4 >= 1 { 1 } else if t4 == 0 { 0 } else { -1 };                                          // | || [A.5] PS_SND    ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if s1 >= 0 { mask |= 0x0001; }                                                                                   // | || [A.5] PS_M1     ||
    if s2 >= 0 { mask |= 0x0002; }                                                                                   // | || [A.5] PS_M2     ||
    if s3 >= 0 { mask |= 0x0004; }                                                                                   // | || [A.5] PS_M3     ||
    if s4 >= 0 { mask |= 0x0008; }                                                                                   // | || [A.5] PS_M4     ||
    let esc: u16 = if t4 < 0 { 1304 } else { 0 };                                                                    // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_E0     ||
        (ASM_TYPES_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                              // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    AsmTypesProofSheet {                                                                                             // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RETE   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms NASM/GAS dialect, heap guard & symbol helpers stay accurate on silicon code.  : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks 10 compile-time calipers, self-audit, 4 unit tests & 16B Proof Sheet.      : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B Assembly types leaf (`0x01`) `rust_audit.lib` bench releasing   : || [A.6] ENGINE    ||
// ||   :   `0x01` strictly when helpers and `DIAG_LANG_ASM_*` subcodes hold (`no_leak=true`).                          : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    Readiness & Card : `asm_types_flight_card` & `is_asm_types_ready`.                            | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] Double-Rail/T5   : `project_asm_types_rail` & `project_asm_types_tryte5`.                     | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  Earned Baton     : `ASM_TYPES_SEALED = 1` & Proof Card reconciliation (`0x01`).               | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  Commit Gate      : `can_commit_asm_types` & `commit_asm_types_baton`.                         | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] 4 States & 3rd   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live Readiness & 12B Flight Card Synthesizer | Z=0 PLAY ]--------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12B `AsmTypesFlightCard` via 1x `asm_types_proof_sheet` & exposes leaf readiness.       | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero double-eval: Flight Card reads `ProofSheet` once (`1x`) and maps its verdict onto both rails.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only constructors returning exact 12B POD and boolean readiness predicate.                    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `asm_types_flight_card` & `is_asm_types_ready` ([MIN/REQ]) ]--------------------------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: 1x Flight Card & Readiness Predicate ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes the 12-byte [`AsmTypesFlightCard`] by evaluating [`asm_types_proof_sheet`] once.
 *
 * # Arguments
 * None (evaluates Block 4 `asm_types_proof_sheet()` once cleanly).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`AsmTypesFlightCard`] carrying `baton_mask`, `dar_code`,
 * CPI-/SI rails, `leaf_index = 1`, and zero `reserved`.
 *
 * # Panics & Invariants
 * Single-pass zero-heap synthesis avoiding double evaluation of Block 4 checks; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Valid proof -> `baton_mask = 0x01`, `dar_code = 0`, `macro_cpi = +1`, `micro_si = +1`
 * - Self-audit halt -> `dar_code = 1304` (`[E-LANG-1304 | Tryte5 243/0xF3 Halt]`)
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn asm_types_flight_card() -> AsmTypesFlightCard {                                                               // | || [C.1] FN_FC     ||
    let ps = asm_types_proof_sheet();                                                                                // | || [C.1] FC_PS     ||
    AsmTypesFlightCard {                                                                                             // | || [C.1] FC_0      ||
        baton_mask: if ps.earned_baton != 0 { ASM_TYPES_BATON_BIT } else { 0 },                                      // | || [C.1] FC_1      ||
        dar_code: u32::from(ps.escalation_code),                                                                     // | || [C.1] FC_2      ||
        macro_cpi: if ps.validity > 0 { 1 } else { -2 },                                                             // | || [C.1] FC_3      ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_4      ||
        leaf_index: 1,                                                                                               // | || [C.1] FC_5      ||
        reserved: 0,                                                                                                 // | || [C.1] FC_6      ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `asm::types` earns its `0x01` leaf baton cleanly.
 *
 * # Arguments
 * None (evaluates `asm_types_proof_sheet()` once).
 *
 * # Returns
 * `true` when `earned_baton != 0`, else `false`.
 *
 * # Panics & Invariants
 * Non-destructive readiness check; never panics or writes disk.
 *
 * # Diagnostic & DAR Codes
 * Returns `false` whenever `[E-LANG-1304 | Tryte5 243/0xF3 Halt]` trips in Block 4.
 */                                                                                                                  // | || [C.1] DOC_RD    ||
#[must_use]                                                                                                          // | || [C.1] MU_RD     ||
pub fn is_asm_types_ready() -> bool { asm_types_proof_sheet().earned_baton != 0 }                                  // ==| || [C.1] FN_RD     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail Label & Tryte5 Sentinel Projectors | Z=0 PROJECT ]-------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `AsmTypesFlightCard` onto CPI-/SI Double-Rail labels & Tryte5 sentinel bytes.              | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Wing-7B Assembly telemetry aligned with Track 0 Tryte5 (`243..246`) & Double-Rail labels.     | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` matchers reverse-walking `Closing <-- Audit` over `(macro_cpi, micro_si)`.          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail & Tryte5 Projection Functions ([STD]) ]------------------------------------------------ | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: `project_asm_types_rail` & `project_asm_types_tryte5` ] - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects [`AsmTypesFlightCard`] onto its CPI-/SI Double-Rail status label.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`AsmTypesFlightCard`].
 *
 * # Returns
 * `"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"THROW:ROLLBACK"`, or `"TRIPWIRE:HALT"`.
 *
 * # Panics & Invariants
 * Pure `const fn` matching `(card.macro_cpi, card.micro_si)`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps `-2` -> `[E-LANG-1304 | Tryte5 243/0xF3 Halt]`, `-1` ->
 * `[E-LANG-1301 | Tryte5 244/0xF4 Rollback]`, `0` -> `0:AWAIT`, `+1` -> `+1:PROCEED`.
 */                                                                                                                  // | || [C.2] DOC_RL    ||
#[must_use]                                                                                                          // | || [C.2] MU_RL     ||
pub const fn project_asm_types_rail(card: &AsmTypesFlightCard) -> &'static str {                                     // | || [C.2] FN_RL     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] RL_MT     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] RL_1      ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] RL_2      ||
        (_, -1) => "THROW:ROLLBACK",                                                                                 // | || [C.2] RL_3      ||
        _ => "TRIPWIRE:HALT",                                                                                        // | || [C.2] RL_4      ||
    }                                                                                                                // | || [C.2] RL_MTE    ||
}                                                                                                                    // | || [C.2] FN_RLE    ||
/**
 * Projects [`AsmTypesFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`AsmTypesFlightCard`].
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
pub const fn project_asm_types_tryte5(card: &AsmTypesFlightCard) -> u8 {                                             // | || [C.2] FN_T5     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { Tryte5Trunk::Halt.as_u8() }                                      // | || [C.2] T5_H      ||
    else if card.micro_si == -1 { Tryte5Trunk::Rollback.as_u8() }                                                    // | || [C.2] T5_R      ||
    else if card.micro_si == 0 { Tryte5Trunk::Await.as_u8() }                                                        // | || [C.2] T5_A      ||
    else { Tryte5Trunk::Proceed.as_u8() }                                                                          // ==| || [C.2] T5_P      ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Earned Leaf Baton Seal (`0x01`) | Z=0 RECORD ]------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes compile-time sealed baton `ASM_TYPES_SEALED = 1` consumed by `scan`, `verify` & hub.      | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Enables O(1) earned-baton interlocking across Wing-7B `asm/` without recursive runtime audits.      | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Single `pub const u32` locked by Block 4 `A.5` and verified by `asm::scan` `A.1`.                   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Compile-Time Earned Baton Lock ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] BATON   ||
// || | - - [ Group C.3.1.a: `ASM_TYPES_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Compile-time earned baton seal confirming Wing-7B `asm::types` (`0x01`) stands sealed.
 *
 * # Value & Invariants
 * Fixed at `1` after Block 4 static calipers verify NASM/GAS taxonomy, dialect classifiers,
 * and 12B/16B PODs; read by `asm::scan`, `asm::verify`, and `asm/mod.rs` in O(1).
 *
 * # Diagnostic & DAR Codes
 * Any non-`1` drift halts downstream compile-time assertions and `[E-LANG-1304 | Tryte5 243/0xF3]`.
 */                                                                                                                  // | || [C.3] DOC_SL    ||
pub const ASM_TYPES_SEALED: u32 = 1;                                                                               // ==| || [PIN] SEALED=1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate | Z=0 COMMIT ]---------------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Releases `ASM_TYPES_BATON_BIT` (`0x01`) strictly when `card` clears Commit Law invariants.          | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses to release a baton when padding, leaf ordinal, or T4 state drifts (`-1`/`-2`).              | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_asm_types` pure predicate gating `commit_asm_types_baton`.                              | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Release ([MIN/REQ]) ]------------------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: `can_commit_asm_types` & `commit_asm_types_baton` ] - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release baton `0x01`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`AsmTypesFlightCard`].
 *
 * # Returns
 * `true` strictly when `baton_mask == 0x01`, `dar_code == 0`, `macro_cpi > 0`,
 * `micro_si >= 0`, `leaf_index == 1`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Pure `const fn` gating [`commit_asm_types_baton`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal maps to `[E-LANG-1304 | Tryte5 243/0xF3 Halt]` in [`commit_asm_types_baton`].
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_asm_types(card: &AsmTypesFlightCard) -> bool {                                               // | || [C.4] FN_CAN    ||
    ASM_TYPES_SEALED == 1 && card.baton_mask == ASM_TYPES_BATON_BIT && card.dar_code == 0                            // | || [C.4] CAN_1     ||
        && card.macro_cpi > 0 && card.micro_si >= 0 && card.leaf_index == 1 && card.reserved == 0                  // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_asm_types`] before releasing `ASM_TYPES_BATON_BIT` (`0x01`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`AsmTypesFlightCard`] seeking leaf baton release.
 *
 * # Returns
 * `Ok(ASM_TYPES_BATON_BIT)` (`0x01`) when all Commit Law invariants pass cleanly.
 *
 * # Errors
 * Returns `Err("E-LANG-1304")` whenever [`can_commit_asm_types`] returns `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal emits `[E-LANG-1304 | Tryte5 243/0xF3 Halt]` (`DIAG_LANG_ASM_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_asm_types_baton(card: &AsmTypesFlightCard) -> Result<u32, &'static str> {                        // | || [C.4] FN_CMT    ||
    if can_commit_asm_types(card) { Ok(ASM_TYPES_BATON_BIT) } else { Err("E-LANG-1304") }                          // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes NASM & GNU GAS taxonomy labels cleanly so silicon checks start on solid rock.   : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Exposes `AsmDialect`, `AsmTargetKind`, `AsmScanOutcome`, DAR codes & `0x01`.     : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B Assembly types (`0x01`) leaf closing with 12B/16B PODs & seal.  : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=operational | t4_state=+1:PROCEED | t4_positions=4       : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ double_rail=true | proof_bound=true | commit_mode=pass_on | witness_states=4 | no_leak=true: || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ audience=tri | schema_tier=standard | third_key=true | subsections=4 | groups=4            : || [C.5] CONTR_3   ||
// ||   : - witness_proceed  (+1:PROCEED)  : NASM/GAS classifier, scan carrier & DAR codes clear `0x01` baton cleanly.  : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Advisory assembly posture resting calmly at `0:AWAIT`.                     : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Dialect or heap guard drift isolated before source scanning runs.          : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Rung-6 interlock or self-audit trip stops fail-closed (`E-LANG-1304`).     : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Mark 3:2 (open:WEB) [C99.241[++++0]]                                                     : || [C.5] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
