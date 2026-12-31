// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7B Assembly Auditor Verify Leaf    | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/languages/traditional/asm/verify.rs                             | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.languages.traditional.asm.verify                    | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.traditional.asm                                    | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7B (`0x0100`) - NASM/GAS Policy Verifier, DAR Emitter & Assembler Dry-Run (`0x04`)  | || [M.2] LAYER     ||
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
// || | @role          Enforce NASM/GAS Mode, W^X `.note.GNU-stack`, Zero-Heap, Optional Tool Dry-Run & `1301..1304`    | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7B Assembly Verify Leaf)                     | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) whole-file & block-unit ASM audit + `asm_self_audit()` & optional `nasm`/`as`/`gcc` check   | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x04 (verify) | IDEAL=WholeFile + BlockUnit | MAX=All NASM & GAS Sources    | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: asm/mod.rs | below: asm/types.rs + asm/scan.rs + Rungs 1..6 (`0x007F`)                   | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Enforces mode/section (`1301`), W^X ELF stack & zero-heap (`1302`), and doc warn (`1303`).    | || [M.6] INVAR 2   ||
// || |                3. Exempts 16-bit MBR boot sectors & `.inc` fragments from ELF `.note.GNU-stack` requirements.   | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Jeremiah 50:23                                                                                 : || [Z:-1] KJV (0)  ||
// ||   :   "How is the hammer of the whole earth cut asunder and broken! how is Babylon become a desolation among the  : || [Z:-1] KJV_TXT  ||
// ||   :    nations!"                                                                                                  : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Psalms 45:10                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "Listen, daughter, consider, and turn your ear. Forget your own people, and also your father's house."      : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C83.20[--+-+]] (Jeremiah 50:23) | [C60.27[-0---]] (Psalms 45:10) dual-witness coordinates     : || [Z:-1] ANCHOR   ||
// ||   : @principle     Verified freestanding assembly holds W^X stack seals, zero heap, and exact silicon boundaries  : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:42995341cbdae726e81b8873:d01d788b4d8b7ca4ac62f81ca66de415a492e7f0b58412a8      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Verifies NASM and GNU GAS assembly files so missing modes, executable stacks, or     : || [M.8] HUMAN     ||
// ||   :     forbidden heap calls get caught with clear, coded diagnostics before code ever touches bare silicon.      : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `audit_asm_content_scoped`, `audit_asm_content_with_rules`,         : || [M.8] INTERMED  ||
// ||   :     `audit_asm_file_with_rules`, optional `nasm`/`as`/`gcc` dry-runs, and `asm_self_audit()` (`1301..1304`).  : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Wing-7B Assembly verify leaf (`0x04`) completing the 3-leaf capsule   : || [M.8] ENGINE    ||
// ||   :     DAG (`0x01|0x02|0x04 == 0x07`) strictly downward over Rungs `1..6` (`0x007F`).                            : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, NASM/GAS verifier contract, and ALGO-02 V2 witness locked; yielding Static Hemisphere X.            : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Assembly Verifier & PODs          | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Module Doc | [O.2] Imports | [O.3] Pins | [O.4] PODs | [O.5] Model | [O.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: OPENING INDEX (class=rust_opening.lib | O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------------------+ || [REQ] O.0 INDEX ||
// || | - [O.1] [MIN/REQ] Module Docstring : Closed `/*! ... */` multi-line crate header for `asm::verify`.             | || [O.0] ITEM_1    ||
// || | - [O.2] [MIN/REQ] Downward Imports : `asm::{types,scan}`, Rung 6 framework & `core` hygiene.                    | || [O.0] ITEM_2    ||
// || | - [O.3] [MIN/REQ] Static Pins      : `ASM_VERIFY_INTERFACE_REV`, `ASM_VERIFY_BATON_BIT` (`0x04`) & ID.          | || [O.0] ITEM_3    ||
// || | - [O.4] [STD]     C-ABI PODs       : 12B `AsmVerifyFlightCard` & 16B `AsmVerifyProofSheet`.                     | || [O.0] ITEM_4    ||
// || | - [O.5] [STD]     Mental Model     : Tri-Audience summary explaining coded DAR assembly verification.           | || [O.0] ITEM_5    ||
// || | - [O.6] [STD]     Intake Posture   : `@intake_posture` gate locking Hemisphere X before Block 3 executes.       | || [O.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation Standard | Z=0 DOCSTRING ]--------------------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Publishes closed multi-line `/*! ... */` rustdoc for `traditional::asm::verify`.                    | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps crate-level rustdoc clean under `RUSTDOCFLAGS="-D warnings"` with zero right-rail bleed.      | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed inner doc comment naming public entrypoints, DAR codes (`1301..1304`) & Rung 6 dispatch.     | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: `asm::verify` Crate Module Docstring ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * NASM/GAS assembly policy verifier, optional assembler dry-run driver, and Rung-6 5-Block
 * dispatcher (`traditional::asm::verify`, leaf baton `0x04`).
 *
 * # Purpose
 * Translates `AsmScanOutcome` into structured coded DAR tickets, verifies
 * architecture mode/section directives, non-executable `.note.GNU-stack` W^X stack seals on ELF
 * modules (exempting 16-bit MBR boot sectors & `.inc` headers), enforces `ALLOC_ZERO_HEAP`,
 * optionally invokes `nasm`/`gcc -c`/`as`, and dispatches Rung-6 `MetadataFileKind::Asm`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1301 | Tryte5 244/0xF4 Rollback]`: Missing mode/section or assembler syntax fault.
 * - `[E-LANG-1302 | Tryte5 247/0xF7 EscapeDomain]`: W^X stack or `ALLOC_ZERO_HEAP` fault.
 * - `[W-LANG-1303 | Tryte5 245/0xF5 Await]`: Advisory exported global docblock warning.
 * - `[E-LANG-1304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Self-audit or Commit Law failure.
 */                                                                                                                  // | || [O.1] MOD_DOCE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Approved Downward Crate Imports | Z=0 IMPORTS ]--------------------------------------------------------+ || [O.2] IMPORTS   ||
// || | DOC: WHAT - Imports `asm::{types,scan}`, Rung-6 5-Block auditors, `core` hygiene & `std::process::Command`.     | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict intra-capsule downward flow (`types -> scan -> verify`) with zero upward coupling.  | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports only (`zero_deps`, zero glob imports).                                       | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Approved Downward Crate Imports ([MIN/REQ]) ]------------------------------------------------------ | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Downward `asm::{types,scan}`, Rung 6 Framework & Process Imports ] - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::fs;                                                                                                         // | || [O.2] USE_FS    ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PATH  ||
use std::process::Command;                                                                                           // | || [O.2] USE_CMD   ||
use std::time::{SystemTime, UNIX_EPOCH};                                                                             // | || [O.2] USE_TM    ||
use super::scan::{ASM_SCAN_SEALED, scan_asm_source};                                                                 // | || [O.2] USE_SC    ||
use super::types::{                                                                                                  // | || [O.2] USE_TY0   ||
    ASM_TYPES_SEALED, AsmDialect, AsmLeafStatus, AsmTargetKind, DIAG_LANG_ASM_DIRECTIVE_OR_BITS,                     // | || [O.2] USE_TY1   ||
    DIAG_LANG_ASM_DOCBLOCK_WARN, DIAG_LANG_ASM_SELF_AUDIT_HALT, DIAG_LANG_ASM_WX_STACK_OR_ALLOC,                     // | || [O.2] USE_TY2   ||
};                                                                                                                   // | || [O.2] USE_TYE   ||
use crate::auditors::framework::audit::audit_audit_scoped;                                                           // | || [O.2] USE_AU    ||
use crate::auditors::framework::body::audit_body_scoped;                                                             // | || [O.2] USE_BD    ||
use crate::auditors::framework::closing::audit_closing_scoped;                                                       // | || [O.2] USE_CL    ||
use crate::auditors::framework::metadata::{MetadataFileKind, audit_metadata_scoped};                                 // | || [O.2] USE_MT    ||
use crate::auditors::framework::opening::audit_opening_scoped;                                                       // | || [O.2] USE_OP    ||
use crate::core::{                                                                                                   // | || [O.2] USE_CR0   ||
    AuditScope, CheckReport, ScopeMode, T4Verdict, audit_common_hygiene_scoped, detect_audit_scope,                  // | || [O.2] USE_CR1   ||
};                                                                                                                   // | || [O.2] USE_CRE   ||
use crate::rules::RuleSet;                                                                                           // | || [O.2] USE_RL    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Leaf Baton & Module Identity Pins | Z=0 CONSTANTS ]--------------------------------+ || [O.3] PINS      ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x04`, and `ASM_VERIFY_MODULE_ID`.                                         | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors downward interlock (`TYPES_SEALED & SCAN_SEALED`) and static ABI calipers in Block 4.       | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Compile-time `pub const` pins verified by `const _: () = assert!(...)` in Block 4 `A.1`.            | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Immutable Revision, Leaf Baton & Module Identity ([MIN/REQ]) ]------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Rev 5, Baton `0x04` & Module Identity Constants ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Immutable interface revision pin for `traditional::asm::verify` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed at `5`; mismatch halts [`eval_asm_verify_status`] fail-closed.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Emitted on revision drift.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const ASM_VERIFY_INTERFACE_REV: u32 = 5;                                                                       // ==| || [PIN] REV=5     ||
/**
 * Earned intra-capsule baton bit for `traditional::asm::verify` (`0x04`).
 *
 * # Value & Invariants
 * Disjoint bit `0x04` rolled by `asm/mod.rs` into capsule mask `0x07`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Withheld if proof fails.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const ASM_VERIFY_BATON_BIT: u32 = 0x04;                                                                        // ==| || [PIN] BIT=0x04  ||
/**
 * Canonical dot-separated module identity constant for `asm::verify` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Published to `asm/mod.rs` submodule roster and verified non-empty in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Empty ID fails leaf commit gate.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const ASM_VERIFY_MODULE_ID: &str =                                                                               // | || [O.3] MID_DEF   ||
    "omnicode.track7.validator.omnicheck.auditors.languages.traditional.asm.verify";                               // ==| || [PIN] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: C-ABI 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `AsmVerifyFlightCard` (12B) and `AsmVerifyProofSheet` (16B) stack PODs.                     | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Provides O(1) earned-baton telemetry to `asm/mod.rs` capsule hub.                                   | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` zero-padding layouts statically pinned in Block 4 `A.1`.                               | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Exact 12B Flight Card & 16B Proof Sheet Records ([STD]) ]------------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: 12B `AsmVerifyFlightCard` & 16B `AsmVerifyProofSheet` ] - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `asm::verify` leaf readiness.
 *
 * # Fields
 * - `baton_mask`: Earned leaf baton (`0x04` when ready, else `0x00`).
 * - `dar_code`: Escalation subcode (`0` clean, `1304` halt).
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `leaf_index` / `reserved`: Leaf ordinal (`3`) and zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Emitted on halt card projection.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct AsmVerifyFlightCard {                                                                                     // | || [O.4] FC_DEF    ||
    /** Earned intra-capsule baton bitmask (`0x04` when ready, else `0x00`). */                                      // | || [O.4] FC_F1     ||
    pub baton_mask: u32,                                                                                             // | || [POD] BATON     ||
    /** DAR diagnostic subcode (`0` when clean, `1304` on self-audit halt). */                                       // | || [O.4] FC_F2     ||
    pub dar_code: u32,                                                                                               // | || [POD] DAR       ||
    /** Macro CPI- rail ground clarity (`+1` clear, `-2` trip). */                                                   // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /** Micro -SI execution verdict (`+1`, `0`, `-1`, `-2`). */                                                      // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /** Leaf ordinal inside the Assembly capsule (`3` for `verify`). */                                              // | || [O.4] FC_F5     ||
    pub leaf_index: u8,                                                                                              // | || [POD] LEAF      ||
    /** Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`). */                                      // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized in `asm::verify` Block 4.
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
pub struct AsmVerifyProofSheet {                                                                                     // | || [O.4] PS_DEF    ||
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
// ||   : For Everyday Builders: Verifies NASM/GAS files have clean modes, non-exec stacks, and zero heap allocations.  : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Translates `AsmScanOutcome` into coded `DIAG_LANG_ASM_*` tickets, runs optional  : || [O.5] INTERMED  ||
// ||   :   `nasm`/`as`/`gcc` dry-runs, and dispatches Rung-6 5-Block checks for `MetadataFileKind::Asm`.               : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B Assembly verify leaf (`0x04`) downward-interlocked on           : || [O.5] ENGINE    ||
// ||   :   `ASM_TYPES_SEALED == 1 && ASM_SCAN_SEALED == 1` with zero upward coupling (`no_leak=true`).                 : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Assembly Policy & 5-Block Verifier        | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Scoped Auditor | [B.2] Wrappers & Status Gate | [B.3] Tri-Aud WHY & Gate      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.3 | BODY --> AUDIT) | Z=0 NAVIGATION ]---------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Scoped Auditor     : `audit_asm_content_scoped_with_tools` + optional dry-run.     | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [STD]     Wrappers & Gate    : `audit_asm_{content,file}*` & `eval_asm_verify_status`.       | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Tri-Aud WHY/Gate   : Operational Assembly verifier boundary + `@body_contract`.    | || [B.0] ITEM_3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Primary Scoped NASM & GAS Content Verifier | Z=0 VERIFIER ]-----------------------------------+ || [B.1] VERIFIER  ||
// || | DOC: WHAT - Runs hygiene, `scan_asm_source`, DAR emission, optional assembler dry-run & Rung-6 dispatch.        | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Enforces NASM/GAS directives, ELF W^X stack & zero-heap rules across whole files and templates.     | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Emits `1301` (directive/syntax), `1302` (W^X/heap), and advisory `W-LANG-1303` (docblock).          | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Primary Scoped Assembly Verifier & Optional Assembler Dry-Run ([MIN/REQ]) ]------------------------ | || [B.1.1] VER_FN  ||
// || | - - [ Group B.1.1.a: `run_optional_assembler_dry_run` & `audit_asm_content_scoped_with_tools` ] - - - - - - -   | || [GRP] B.1.1.a   ||
fn run_optional_assembler_dry_run(                                                                                   // | || [B.1] FN_DRY    ||
    path: &Path, text: &str, dialect: AsmDialect, target: AsmTargetKind, report: &mut CheckReport,                   // | || [B.1] DRY_A1    ||
) {                                                                                                                  // | || [B.1] DRY_SIG   ||
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos());                            // | || [B.1] DRY_NS    ||
    let pid = std::process::id();                                                                                    // | || [B.1] DRY_PID   ||
    let raw_ext = path.extension().and_then(|e| e.to_str()).unwrap_or("asm");                                        // | || [B.1] DRY_EXT   ||
    let src_ext = match dialect {                                                                                    // | || [B.1] DRY_SE0   ||
        AsmDialect::Nasm => "asm",                                                                                   // | || [B.1] DRY_SEN   ||
        AsmDialect::Gas => if raw_ext == "S" { "S" } else { "s" },                                                   // | || [B.1] DRY_SEG   ||
    };                                                                                                               // | || [B.1] DRY_SEE   ||
    let tmp_dir = std::env::temp_dir();                                                                              // | || [B.1] DRY_TD    ||
    let tmp_src = tmp_dir.join(format!("omnicheck_asm_{pid}_{nanos}.{src_ext}"));                                    // | || [B.1] DRY_TS    ||
    let tmp_out = tmp_dir.join(format!("omnicheck_asm_{pid}_{nanos}.out"));                                          // | || [B.1] DRY_TO    ||
    if fs::write(&tmp_src, text).is_err() { return; }                                                                // | || [B.1] DRY_WR    ||
    let (tool_name, output) = match dialect {                                                                        // | || [B.1] DRY_RN0   ||
        AsmDialect::Nasm => {                                                                                        // | || [B.1] DRY_RN1   ||
            let args: &[&str] = if target == AsmTargetKind::BootSector16 {                                           // | || [B.1] DRY_NFM   ||
                &["-f", "bin", "-Wall", "-Wno-reloc-abs-word", "-Werror"]                                            // | || [B.1] DRY_NFM1  ||
            } else {                                                                                                 // | || [B.1] DRY_NFM2  ||
                &["-f", "elf64", "-Wall", "-Werror"]                                                                 // | || [B.1] DRY_NFM3  ||
            };                                                                                                       // | || [B.1] DRY_NFME  ||
            ("nasm", Command::new("nasm").args(args).arg(&tmp_src)                                                   // | || [B.1] DRY_NC1   ||
                .arg("-o").arg(&tmp_out).output())                                                                   // | || [B.1] DRY_NC2   ||
        }                                                                                                            // | || [B.1] DRY_RNE1  ||
        AsmDialect::Gas if src_ext == "S" => (                                                                       // | || [B.1] DRY_RN2   ||
            "gcc", Command::new("gcc").args(["-c", "-Wall", "-Werror"]).arg(&tmp_src)                                // | || [B.1] DRY_GC1   ||
                .arg("-o").arg(&tmp_out).output(),                                                                   // | || [B.1] DRY_GC2   ||
        ),                                                                                                           // | || [B.1] DRY_RNE2  ||
        AsmDialect::Gas => (                                                                                         // | || [B.1] DRY_RN3   ||
            "as", Command::new("as").arg("--fatal-warnings").arg(&tmp_src)                                           // | || [B.1] DRY_AS1   ||
                .arg("-o").arg(&tmp_out).output(),                                                                   // | || [B.1] DRY_AS2   ||
        ),                                                                                                           // | || [B.1] DRY_RNE3  ||
    };                                                                                                               // | || [B.1] DRY_RNE   ||
    let _ = fs::remove_file(&tmp_src);                                                                               // | || [B.1] DRY_RM1   ||
    let _ = fs::remove_file(&tmp_out);                                                                               // | || [B.1] DRY_RM2   ||
    match output {                                                                                                   // | || [B.1] DRY_M0    ||
        Ok(res) if res.status.success() => {                                                                         // | || [B.1] DRY_OK    ||
            report.push_trace("asm-tool", path, format!("{tool_name} syntax/assemble dry-run ok"));                  // | || [B.1] DRY_TR    ||
        }                                                                                                            // | || [B.1] DRY_OKE   ||
        Ok(res) => {                                                                                                 // | || [B.1] DRY_FL    ||
            let stderr = String::from_utf8_lossy(&res.stderr);                                                       // | || [B.1] DRY_SE    ||
            let first = stderr.lines().next().unwrap_or("assembler returned non-zero status");                       // | || [B.1] DRY_F1    ||
            report.push_coded_error(                                                                                 // | || [B.1] DRY_PE0   ||
                path, None, DIAG_LANG_ASM_DIRECTIVE_OR_BITS,                                                         // | || [B.1] DRY_PE1   ||
                format!("Assembler dry-run ({tool_name}) failed: {first}"),                                          // | || [B.1] DRY_PE2   ||
            );                                                                                                       // | || [B.1] DRY_PE3   ||
        }                                                                                                            // | || [B.1] DRY_FLE   ||
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {                                                  // | || [B.1] DRY_NF    ||
            report.notes.push(format!("{tool_name} not found on PATH; skipped live dry-run"));                       // | || [B.1] DRY_NFN   ||
        }                                                                                                            // | || [B.1] DRY_NFE   ||
        Err(err) => {                                                                                                // | || [B.1] DRY_ER    ||
            report.notes.push(format!("Skipped {tool_name} dry-run: {err}"));                                        // | || [B.1] DRY_ERN   ||
        }                                                                                                            // | || [B.1] DRY_ERE   ||
    }                                                                                                                // | || [B.1] DRY_ME    ||
}                                                                                                                    // | || [B.1] FN_DRYE   ||
/**
 * Audits a NASM or GNU GAS assembly file with explicit [`RuleSet`], [`ScopeMode`], and tool toggle.
 *
 * # Arguments
 * - `path`: Target assembly file or template path (`.asm`, `.nasm`, `.inc`, `.s`, `.S`).
 * - `raw`: Raw file bytes to inspect.
 * - `run_tools`: When `true`, runs an optional `nasm`/`gcc -c`/`as` dry-run on whole files.
 * - `rules`: Active [`RuleSet`] governing hygiene and 5-Block policy.
 * - `scope_mode`: Explicit [`ScopeMode`] (`Auto`, `Whole`, or `BlockUnit`).
 * - `report`: Mutable [`CheckReport`] collecting coded DAR tickets and traces.
 *
 * # Returns
 * `()` after incrementing `report.items_checked` and recording all applicable diagnostics.
 *
 * # Panics & Invariants
 * Never panics on invalid UTF-8, missing host assemblers, or malformed directives.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1301 | Tryte5 244/0xF4 Rollback]`: Missing mode/section or live assembler fault.
 * - `[E-LANG-1302 | Tryte5 247/0xF7 EscapeDomain]`: W^X stack or `ALLOC_ZERO_HEAP` fault.
 * - `[W-LANG-1303 | Tryte5 245/0xF5 Await]`: Advisory exported global docblock warning.
 */                                                                                                                  // | || [B.1] DOC_ASW   ||
pub fn audit_asm_content_scoped_with_tools(                                                                          // | || [B.1] FN_ASW    ||
    path: &Path, raw: &[u8], run_tools: bool, rules: &RuleSet, scope_mode: ScopeMode,                                // | || [B.1] ASW_A1    ||
    report: &mut CheckReport,                                                                                        // | || [B.1] ASW_A2    ||
) {                                                                                                                  // | || [B.1] ASW_SIG   ||
    report.items_checked += 1;                                                                                       // | || [B.1] ASW_CNT   ||
    let raw_str = std::str::from_utf8(raw).unwrap_or("");                                                            // | || [B.1] ASW_RS    ||
    let scope = detect_audit_scope(path, raw_str, scope_mode);                                                       // | || [B.1] ASW_SC0   ||
    let Some(text) = audit_common_hygiene_scoped(path, raw, true, rules, scope, report) else {                       // | || [B.1] ASW_HYG   ||
        return;                                                                                                      // | || [B.1] ASW_HYGR  ||
    };                                                                                                               // | || [B.1] ASW_HYGE  ||
    let scope = detect_audit_scope(path, &text, scope_mode);                                                         // | || [B.1] ASW_SC1   ||
    let scan = scan_asm_source(path, &text);                                                                         // | || [B.1] ASW_SCN   ||
    let is_whole = matches!(scope, AuditScope::WholeFile);                                                           // | || [B.1] ASW_WH    ||
    let needs_dir = (is_whole || scope.has_block(2) || scope.has_block(3))                                           // | || [B.1] ASW_ND0   ||
        && scan.target_kind != AsmTargetKind::IncludeFragment;                                                       // | || [B.1] ASW_ND1   ||
    if needs_dir && !scan.has_mode_or_section {                                                                      // | || [B.1] ASW_D0    ||
        report.push_coded_error(                                                                                     // | || [B.1] ASW_D1    ||
            path, None, DIAG_LANG_ASM_DIRECTIVE_OR_BITS,                                                             // | || [B.1] ASW_D2    ||
            "Assembly unit missing explicit mode or section directive ([BITS]/section/.section)",                    // | || [B.1] ASW_D3    ||
        );                                                                                                           // | || [B.1] ASW_D4    ||
    }                                                                                                                // | || [B.1] ASW_DE    ||
    for &(ln, sym) in &scan.heap_call_lines {                                                                        // | || [B.1] ASW_H0    ||
        report.push_coded_error(                                                                                     // | || [B.1] ASW_H1    ||
            path, Some(ln), DIAG_LANG_ASM_WX_STACK_OR_ALLOC,                                                         // | || [B.1] ASW_H2    ||
            format!("Bedrock assembly violates ALLOC_ZERO_HEAP via '{sym}'"),                                        // | || [B.1] ASW_H3    ||
        );                                                                                                           // | || [B.1] ASW_H4    ||
    }                                                                                                                // | || [B.1] ASW_HE    ||
    for &ln in &scan.exec_stack_lines {                                                                              // | || [B.1] ASW_X0    ||
        report.push_coded_error(                                                                                     // | || [B.1] ASW_X1    ||
            path, Some(ln), DIAG_LANG_ASM_WX_STACK_OR_ALLOC,                                                         // | || [B.1] ASW_X2    ||
            "Executable .note.GNU-stack section violates W^X non-executable stack discipline",                       // | || [B.1] ASW_X3    ||
        );                                                                                                           // | || [B.1] ASW_X4    ||
    }                                                                                                                // | || [B.1] ASW_XE    ||
    if scope.has_block(5) && scan.target_kind == AsmTargetKind::ElfObject                                            // | || [B.1] ASW_W0    ||
        && !scan.has_gnu_stack_wx                                                                                    // | || [B.1] ASW_W0B   ||
    {                                                                                                                // | || [B.1] ASW_W0C   ||
        report.push_coded_error(                                                                                     // | || [B.1] ASW_W1    ||
            path, None, DIAG_LANG_ASM_WX_STACK_OR_ALLOC,                                                             // | || [B.1] ASW_W2    ||
            "ELF assembly Block 5 missing non-executable .note.GNU-stack W^X section",                               // | || [B.1] ASW_W3    ||
        );                                                                                                           // | || [B.1] ASW_W4    ||
    }                                                                                                                // | || [B.1] ASW_WE    ||
    for (ln, sym) in &scan.undoc_global_lines {                                                                      // | || [B.1] ASW_G0    ||
        report.push_coded_warn(                                                                                      // | || [B.1] ASW_G1    ||
            path, Some(*ln), DIAG_LANG_ASM_DOCBLOCK_WARN,                                                            // | || [B.1] ASW_G2    ||
            format!("Exported assembly symbol '{sym}' missing preceding docblock comment"),                          // | || [B.1] ASW_G3    ||
        );                                                                                                           // | || [B.1] ASW_G4    ||
    }                                                                                                                // | || [B.1] ASW_GE    ||
    if run_tools && is_whole && scan.target_kind != AsmTargetKind::IncludeFragment {                                 // | || [B.1] ASW_T0    ||
        run_optional_assembler_dry_run(path, &text, scan.dialect, scan.target_kind, report);                         // | || [B.1] ASW_T1    ||
    }                                                                                                                // | || [B.1] ASW_TE    ||
    if scope.has_block(1) {                                                                                          // | || [B.1] ASW_FW1   ||
        audit_metadata_scoped(path, &text, MetadataFileKind::Asm, rules, scope, report);                             // | || [B.1] ASW_FW1C  ||
    }                                                                                                                // | || [B.1] ASW_FW1E  ||
    if scope.has_block(2) {                                                                                          // | || [B.1] ASW_FW2   ||
        audit_opening_scoped(path, &text, MetadataFileKind::Asm, rules, scope, report);                              // | || [B.1] ASW_FW2C  ||
    }                                                                                                                // | || [B.1] ASW_FW2E  ||
    if scope.has_block(3) {                                                                                          // | || [B.1] ASW_FW3   ||
        audit_body_scoped(path, &text, MetadataFileKind::Asm, rules, scope, report);                                 // | || [B.1] ASW_FW3C  ||
    }                                                                                                                // | || [B.1] ASW_FW3E  ||
    if scope.has_block(4) {                                                                                          // | || [B.1] ASW_FW4   ||
        audit_audit_scoped(path, &text, MetadataFileKind::Asm, rules, scope, report);                                // | || [B.1] ASW_FW4C  ||
    }                                                                                                                // | || [B.1] ASW_FW4E  ||
    if scope.has_block(5) {                                                                                          // | || [B.1] ASW_FW5   ||
        audit_closing_scoped(path, &text, MetadataFileKind::Asm, rules, scope, report);                              // | || [B.1] ASW_FW5C  ||
    }                                                                                                                // | || [B.1] ASW_FW5E  ||
    let dia = match scan.dialect { AsmDialect::Nasm => "nasm", AsmDialect::Gas => "gas" };                           // | || [B.1] ASW_DL    ||
    let tgt = match scan.target_kind {                                                                               // | || [B.1] ASW_TG0   ||
        AsmTargetKind::ElfObject => "elf",                                                                           // | || [B.1] ASW_TG1   ||
        AsmTargetKind::BootSector16 => "mbr16",                                                                      // | || [B.1] ASW_TG2   ||
        AsmTargetKind::IncludeFragment => "inc",                                                                     // | || [B.1] ASW_TG3   ||
    };                                                                                                               // | || [B.1] ASW_TGE   ||
    report.push_trace(                                                                                               // | || [B.1] ASW_TR0   ||
        "asm", path,                                                                                                 // | || [B.1] ASW_TR1   ||
        format!("{} lines; 5-Block + ASM ({dia}/{tgt}, mask=0x{:02X})",                                              // | || [B.1] ASW_TR2   ||
            text.lines().count(), scope.present_mask()),                                                             // | || [B.1] ASW_TR3   ||
    );                                                                                                               // | || [B.1] ASW_TRE   ||
}                                                                                                                    // | || [B.1] FN_ASWE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Convenience Wrappers & Pure Quad-State Leaf Status Gate | Z=0 WRAPPERS ]--------------------+ || [B.2] WRAPPERS  ||
// || | DOC: WHAT - Exposes `audit_asm_content*`, `audit_asm_file*`, and `eval_asm_verify_status`.                      | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves uniform Wing-7B auditor signatures across CLI, `track/sweep`, and 4-tier test suites.     | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Thin wrappers delegating cleanly into `audit_asm_content_scoped_with_tools`.                        | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Public Assembly Audit Wrappers & Pure Verifier Status Gate ([STD]) ]------------------------------- | || [B.2.1] WRP_FNS ||
// || | - - [ Group B.2.1.a: `audit_asm_content*`, `audit_asm_file*` & `eval_asm_verify_status` ] - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * Audits an assembly buffer with explicit [`RuleSet`] and [`ScopeMode`] (zero external tools).
 *
 * # Arguments
 * - `path`: Target assembly file path.
 * - `raw`: Raw file bytes to inspect.
 * - `rules`: Active [`RuleSet`].
 * - `scope_mode`: Explicit [`ScopeMode`].
 * - `report`: Mutable [`CheckReport`].
 *
 * # Returns
 * `()` after delegating cleanly to [`audit_asm_content_scoped_with_tools`] with `run_tools=false`.
 *
 * # Panics & Invariants
 * Never panics and never spawns external processes.
 *
 * # Diagnostic & DAR Codes
 * - Emits `DIAG_LANG_ASM_*` (`1301..1303`) via [`audit_asm_content_scoped_with_tools`].
 */                                                                                                                  // | || [B.2] DOC_ACS   ||
pub fn audit_asm_content_scoped(                                                                                     // | || [B.2] FN_ACS    ||
    path: &Path, raw: &[u8], rules: &RuleSet, scope_mode: ScopeMode, report: &mut CheckReport,                       // | || [B.2] ACS_A1    ||
) {                                                                                                                  // | || [B.2] ACS_SIG   ||
    audit_asm_content_scoped_with_tools(path, raw, false, rules, scope_mode, report);                                // | || [B.2] ACS_CL    ||
}                                                                                                                    // | || [B.2] FN_ACSE   ||
/**
 * Audits an assembly buffer with explicit [`RuleSet`] and [`ScopeMode::Auto`].
 *
 * # Arguments
 * - `path`: Target assembly file path.
 * - `raw`: Raw file bytes to inspect.
 * - `rules`: Active [`RuleSet`].
 * - `report`: Mutable [`CheckReport`].
 *
 * # Returns
 * `()` after delegating to [`audit_asm_content_scoped`].
 *
 * # Panics & Invariants
 * Never panics; pure in-memory verification.
 *
 * # Diagnostic & DAR Codes
 * - Emits `DIAG_LANG_ASM_*` (`1301..1303`).
 */                                                                                                                  // | || [B.2] DOC_ACR   ||
pub fn audit_asm_content_with_rules(                                                                                 // | || [B.2] FN_ACR    ||
    path: &Path, raw: &[u8], rules: &RuleSet, report: &mut CheckReport,                                              // | || [B.2] ACR_A1    ||
) {                                                                                                                  // | || [B.2] ACR_SIG   ||
    audit_asm_content_scoped(path, raw, rules, ScopeMode::Auto, report);                                             // | || [B.2] ACR_CL    ||
}                                                                                                                    // | || [B.2] FN_ACRE   ||
/**
 * Audits an assembly buffer using compiled Rev 5 default rules.
 *
 * # Arguments
 * - `path`: Target assembly file path.
 * - `raw`: Raw file bytes to inspect.
 * - `report`: Mutable [`CheckReport`].
 *
 * # Returns
 * `()` after loading `RuleSet::builtin_rev5()` and delegating to [`audit_asm_content_with_rules`].
 *
 * # Panics & Invariants
 * Never panics; pure in-memory convenience entrypoint.
 *
 * # Diagnostic & DAR Codes
 * - Emits `DIAG_LANG_ASM_*` (`1301..1303`).
 */                                                                                                                  // | || [B.2] DOC_AC    ||
pub fn audit_asm_content(path: &Path, raw: &[u8], report: &mut CheckReport) {                                        // | || [B.2] FN_AC     ||
    let rules = RuleSet::builtin_rev5();                                                                             // | || [B.2] AC_RL     ||
    audit_asm_content_with_rules(path, raw, &rules, report);                                                         // | || [B.2] AC_CL     ||
}                                                                                                                    // | || [B.2] FN_ACE    ||
/**
 * Reads and audits an on-disk assembly file using explicit [`RuleSet`] rules.
 *
 * # Arguments
 * - `path`: On-disk path to a `.asm`, `.nasm`, `.inc`, `.s`, or `.S` file.
 * - `rules`: Active [`RuleSet`].
 * - `report`: Mutable [`CheckReport`].
 *
 * # Returns
 * `()` after reading `path` and auditing its bytes cleanly.
 *
 * # Panics & Invariants
 * Never panics; I/O read failures emit a coded `[E-LANG-1301]` diagnostic.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1301]` on file read error or directive fault; `[E-LANG-1302]` on W^X/heap fault.
 */                                                                                                                  // | || [B.2] DOC_AFR   ||
pub fn audit_asm_file_with_rules(path: &Path, rules: &RuleSet, report: &mut CheckReport) {                           // | || [B.2] FN_AFR    ||
    match fs::read(path) {                                                                                           // | || [B.2] AFR_M0    ||
        Ok(raw) => audit_asm_content_with_rules(path, &raw, rules, report),                                          // | || [B.2] AFR_OK    ||
        Err(e) => report.push_coded_error(                                                                           // | || [B.2] AFR_E0    ||
            path, None, DIAG_LANG_ASM_DIRECTIVE_OR_BITS, format!("Failed to read asm file: {e}"),                    // | || [B.2] AFR_E1    ||
        ),                                                                                                           // | || [B.2] AFR_EE    ||
    }                                                                                                                // | || [B.2] AFR_ME    ||
}                                                                                                                    // | || [B.2] FN_AFRE   ||
/**
 * Reads and audits an on-disk assembly file using compiled Rev 5 default rules.
 *
 * # Arguments
 * - `path`: On-disk assembly file path.
 * - `report`: Mutable [`CheckReport`].
 *
 * # Returns
 * `()` after delegating cleanly to [`audit_asm_file_with_rules`].
 *
 * # Panics & Invariants
 * Never panics; pure convenience wrapper.
 *
 * # Diagnostic & DAR Codes
 * - Emits `DIAG_LANG_ASM_*` (`1301..1303`).
 */                                                                                                                  // | || [B.2] DOC_AF    ||
pub fn audit_asm_file(path: &Path, report: &mut CheckReport) {                                                       // | || [B.2] FN_AF     ||
    let rules = RuleSet::builtin_rev5();                                                                             // | || [B.2] AF_RL     ||
    audit_asm_file_with_rules(path, &rules, report);                                                                 // | || [B.2] AF_CL     ||
}                                                                                                                    // | || [B.2] FN_AFE    ||
/**
 * Evaluates [`AsmLeafStatus`] for `asm::verify` from ABI revision and self-audit readiness.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 * - `ready`: `true` when `asm_self_audit()` passes cleanly.
 *
 * # Returns
 * - [`AsmLeafStatus::Halt`] (`-2`) if child seals drift or `rev != 5`.
 * - [`AsmLeafStatus::Rollback`] (`-1`) if `ready` is `false`.
 * - [`AsmLeafStatus::Proceed`] (`+1`) otherwise.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1304 | Tryte5 243/0xF3 Halt]`: Maps directly to `Halt (-2)`.
 */                                                                                                                  // | || [B.2] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.2] MU_EV     ||
pub const fn eval_asm_verify_status(rev: u32, ready: bool) -> AsmLeafStatus {                                        // | || [B.2] FN_EV     ||
    if ASM_TYPES_SEALED != 1 || ASM_SCAN_SEALED != 1 || rev != ASM_VERIFY_INTERFACE_REV {                            // | || [B.2] EV_H0     ||
        AsmLeafStatus::Halt                                                                                          // | || [B.2] EV_H1     ||
    } else if !ready { AsmLeafStatus::Rollback }                                                                     // | || [B.2] EV_R      ||
    else { AsmLeafStatus::Proceed }                                                                                // ==| || [B.2] EV_P      ||
}                                                                                                                    // | || [B.2] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||   + - [ B.3: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.3] WHY       ||
// ||   : For Everyday Builders: Verifies NASM and GNU GAS files enforce safe stacks, zero heap, and clear docs.        : || [B.3] HUMAN     ||
// ||   : For Intermediate Developers: Implements `audit_asm_content_scoped_with_tools`, convenience wrappers, and      : || [B.3] INTERMED  ||
// ||   :   optional `nasm`/`gcc`/`as` dry-runs over Rung-6 `MetadataFileKind::Asm` cleanly.                            : || [B.3] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B `rust_body.lib` (`0x04`) completing the 3-leaf Assembly DAG     : || [B.3] ENGINE    ||
// ||   :   strictly downward over `asm::types` and `asm::scan` (`no_leak=true`).                                       : || [B.3] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | domain=toolchain | pure=false | no_leak=true | audience=tri              : || [B.3] CONTRACT  ||
// ||   : @body_contract+ schema_tier=standard | subsections=2 | groups=2                                               : || [B.3] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.3] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Assembly Verify 4x4 Bench          | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Chambers: [A.0] Index | [A.1] Static | [A.2] Self-Audit | [A.3] DAR | [A.4] Tests | [A.5] Proof | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: AUDIT INDEX (class=rust_audit.lib | A.1..A.6 | AUDIT --> CLOSING) | Z=0 INDEX ]------------------------+ || [REQ] A.0 INDEX ||
// || | - [A.1]   [VERIFY]   Always Pass : 7 compile-time calipers locking `ASM_TYPES_SEALED`, `SCAN` & 12B/16B PODs.   | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `asm_self_audit()` verifying nominal ELF64 & heap/W^X fault catch.           | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    DAR Matrix  : `asm_verify_triad_gate(rev)` + `DAR_MAP` escalation ledger (`1301..1304`).   | || [A.0] ITEM_3    ||
// || | - [A.4]   [UNIT]     Tests (1..4): Inline tests covering all 10 `templates/asm/*`, MBR16, faults & `0x04`.      | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable 16B `asm_verify_proof_sheet()` (1x eval -> `0x04` baton).         | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` handoff to Block 5 Closing.             | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 STATIC ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks `ASM_TYPES_SEALED == 1`, `ASM_SCAN_SEALED == 1`, Rev 5, baton `0x04` & 12B/16B PODs.          | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops compilation immediately if any lower Assembly seal, DAR code, or POD size drifts.             | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Seven zero-cost `const _: () = assert!(...)` assertions verified at compile time.                   | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Downward Seals, DAR Codes & C-ABI Layout Assertions ([MIN/REQ]) ]--------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Seven Zero-Cost Compile-Time Assembly Verify Calipers ] - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(ASM_TYPES_SEALED == 1 && ASM_SCAN_SEALED == 1);                                              // ==| || [A.1] LOW_PIN   ||
const _: () = assert!(ASM_VERIFY_INTERFACE_REV == 5 && ASM_VERIFY_BATON_BIT == 0x04);                              // ==| || [A.1] REV_PIN   ||
const _: () = assert!(!ASM_VERIFY_MODULE_ID.is_empty());                                                           // ==| || [A.1] ID_PIN    ||
const _: () = assert!(DIAG_LANG_ASM_DIRECTIVE_OR_BITS.subcode == 1301);                                            // ==| || [A.1] D1301_PIN ||
const _: () = assert!(                                                                                               // | || [A.1] D1302_0   ||
    DIAG_LANG_ASM_WX_STACK_OR_ALLOC.subcode == 1302                                                                  // | || [A.1] D1302_1   ||
        && DIAG_LANG_ASM_DOCBLOCK_WARN.subcode == 1303                                                               // | || [A.1] D1303_1   ||
        && DIAG_LANG_ASM_SELF_AUDIT_HALT.subcode == 1304,                                                            // | || [A.1] D1304_1   ||
);                                                                                                                 // ==| || [A.1] D1304_E   ||
const _: () = assert!(core::mem::size_of::<AsmVerifyFlightCard>() == 12);                                          // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<AsmVerifyProofSheet>() == 16);                                          // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (In-Memory Self-Audit Probe) | Z=0 VALIDATE ]------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies clean 5-Block ELF64 NASM approval and forbidden `malloc` call rejection in memory.         | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Certifies Assembly verifier policy rules before `asm/mod.rs` publishes `"READY"`.                   | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Runs `audit_asm_content` on nominal and heap-injected fixtures without disk I/O.                    | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Public In-Memory `asm_self_audit` Probe ([MIN/REQ]) ]---------------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `asm_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Runs in-memory self-audit checks on the NASM & GNU GAS assembly auditor.
 *
 * # Arguments
 * None (validates compiled Assembly verifier rules on clean ELF64 and heap-injected fixtures).
 *
 * # Returns
 * `Ok(())` when clean ELF64 assembly proceeds and forbidden heap calls roll back cleanly.
 *
 * # Errors
 * Returns a static `[E-LANG-1304]` string if clean assembly fails or heap calls escape.
 *
 * # Panics & Invariants
 * Pure in-memory self-audit with zero filesystem writes; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Exercises `[E-LANG-1302]` and escalates failure under `[E-LANG-1304 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn asm_self_audit() -> Result<(), &'static str> {                                                                // | || [A.2] FN_SA     ||
    let ok_asm = concat!(                                                                                            // | || [A.2] SA_O0     ||
        "; BLOCK 1:\n; BLOCK 2:\nbits 64\n; BLOCK 3:\nsection .text\n",                                              // | || [A.2] SA_O1     ||
        "; Clean routine\nglobal ok_fn\nok_fn:\n  ret\n; BLOCK 4:\n; BLOCK 5:\n",                                    // | || [A.2] SA_O2     ||
        "section .note.GNU-stack noalloc noexec nowrite progbits\n",                                                 // | || [A.2] SA_O3     ||
    );                                                                                                               // | || [A.2] SA_OE     ||
    let mut r_ok = CheckReport::default();                                                                           // | || [A.2] SA_RO     ||
    audit_asm_content(Path::new("probe.asm"), ok_asm.as_bytes(), &mut r_ok);                                         // | || [A.2] SA_CO     ||
    if r_ok.verdict() != T4Verdict::Proceed {                                                                        // | || [A.2] SA_E10    ||
        return Err("[E-LANG-1304] asm self-audit failed: valid ELF64 assembly rejected");                            // | || [A.2] SA_E11    ||
    }                                                                                                                // | || [A.2] SA_E1E    ||
    let bad_hp = ok_asm.replace("  ret", "  call malloc\n  ret");                                                    // | || [A.2] SA_BH     ||
    let mut r_bad = CheckReport::default();                                                                          // | || [A.2] SA_RB     ||
    audit_asm_content(Path::new("bad.asm"), bad_hp.as_bytes(), &mut r_bad);                                          // | || [A.2] SA_CB     ||
    let coded = r_bad.issues.iter().any(|i| i.diag_code == Some(DIAG_LANG_ASM_WX_STACK_OR_ALLOC));                   // | || [A.2] SA_CD     ||
    if r_bad.verdict() != T4Verdict::Rollback || !coded {                                                            // | || [A.2] SA_E20    ||
        return Err("[E-LANG-1304] asm self-audit failed: forbidden heap call escaped");                              // | || [A.2] SA_E21    ||
    }                                                                                                                // | || [A.2] SA_E2E    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate & Tryte5 DAR Ledger | Z=0 TRIAD ]----------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `asm_verify_triad_gate(rev)` and pins `DAR_MAP` for `DIAG_LANG_ASM_*`.                         | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) on revision drift or self-audit fault before releasing baton `0x04`.          | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `asm_self_audit()` then `eval_asm_verify_status(rev, true)`.                                  | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `asm_verify_triad_gate` & O(1) DAR Fault Map ([STD]) ]--------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `asm_verify_triad_gate` & O(1) `DAR_MAP` ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
// || | DAR_MAP  : A.1=O.3_pins_12B@R20 | A.2=asm_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5               | || [A.3] DAR_MAP   ||
/**
 * Runs the Wing-7B `asm::verify` Signal Triad gate for revision `rev`.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 *
 * # Returns
 * [`AsmLeafStatus::Proceed`] when `asm_self_audit()` passes at Rev 5, else `Halt`.
 *
 * # Panics & Invariants
 * Fails closed on any self-audit failure or revision mismatch; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1304 | Tryte5 243/0xF3 Halt]`: Returned whenever self-audit or revision fails.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn asm_verify_triad_gate(rev: u32) -> AsmLeafStatus {                                                            // | || [A.3] FN_TG     ||
    if asm_self_audit().is_err() { return AsmLeafStatus::Halt; }                                                     // | || [A.3] TG_SA     ||
    eval_asm_verify_status(rev, true)                                                                              // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [UNIT] Section 4 - Four-Section Inline Unit Suite | Z=0 UNIT_TESTS ]-----------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Verifies all 10 live `templates/asm/*`, W^X/heap faults, 16-bit MBR exemption & `0x04`.             | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees Wing-7B Assembly verifier matches live NASM & GAS disk templates at 0 errors.            | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]` with zero test leakage outside Block 4.                      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section `asm::verify` Unit Suite ([STD]) ]---------------------------------------------------- | || [A.4.1] SUITE   ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    /**
     * Section 1 (`Always Pass`) inline test auditing all 10 live `validator/templates/asm/` files.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when all 5 NASM `.asm` and all 5 GNU GAS `*_gas.S` templates pass with `0` errors.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if any canonical assembly template fails verification.
     *
     * # Diagnostic & DAR Codes
     * Confirms clean `+1:PROCEED` across all 10 `templates/asm/` living schemas.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_asm_sec1_always_pass_all_10_disk_templates() {                                                           // | || [A.4] T1_FN     ||
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../templates/asm");                                    // | || [A.4] T1_DR     ||
        let names = [                                                                                                // | || [A.4] T1_N0     ||
            "metadata_block.asm", "opening_block.asm", "body_block.asm",                                             // | || [A.4] T1_N1     ||
            "audit_block.asm", "closing_block.asm", "metadata_block_gas.S",                                          // | || [A.4] T1_N2     ||
            "opening_block_gas.S", "body_block_gas.S", "audit_block_gas.S",                                          // | || [A.4] T1_N3     ||
            "closing_block_gas.S",                                                                                   // | || [A.4] T1_N4     ||
        ];                                                                                                           // | || [A.4] T1_NE     ||
        for name in names {                                                                                          // | || [A.4] T1_FOR    ||
            let p = dir.join(name);                                                                                  // | || [A.4] T1_P      ||
            let raw = std::fs::read(&p).expect("read asm template");                                                 // | || [A.4] T1_RD     ||
            let mut r = CheckReport::default();                                                                      // | || [A.4] T1_RP     ||
            audit_asm_content(&p, &raw, &mut r);                                                                     // | || [A.4] T1_CL     ||
            assert_eq!(r.error_count(), 0, "{name}: {:?}", r.issues);                                                // | || [A.4] T1_A1     ||
        }                                                                                                            // | || [A.4] T1_EFOR   ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test rejecting missing mode, heap call & missing W^X stack.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when missing directives, `malloc`, and missing `.note.GNU-stack` emit coded errors.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` if any injected fault escapes.
     *
     * # Diagnostic & DAR Codes
     * Asserts `DIAG_LANG_ASM_DIRECTIVE_OR_BITS` (`1301`) and `WX_STACK_OR_ALLOC` (`1302`).
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_asm_sec2_never_fail_rejects_directive_heap_and_wx() {                                                    // | || [A.4] T2_FN     ||
        let bad = "; BLOCK 1:\n; BLOCK 2:\n; BLOCK 3:\ncall malloc\n; BLOCK 4:\n; BLOCK 5:\n";                       // | || [A.4] T2_B      ||
        let mut r = CheckReport::default();                                                                          // | || [A.4] T2_RP     ||
        audit_asm_content(Path::new("bad.asm"), bad.as_bytes(), &mut r);                                             // | || [A.4] T2_CL     ||
        assert_eq!(r.verdict(), T4Verdict::Rollback);                                                                // | || [A.4] T2_A1     ||
        assert!(r.issues.iter().any(|i| i.diag_code == Some(DIAG_LANG_ASM_DIRECTIVE_OR_BITS)));                      // | || [A.4] T2_A2     ||
        assert!(r.issues.iter().any(|i| i.diag_code == Some(DIAG_LANG_ASM_WX_STACK_OR_ALLOC)));                      // | || [A.4] T2_A3     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test proving 16-bit MBR exemption & advisory `W-LANG-1303`.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when 16-bit MBR passes without ELF `.note.GNU-stack` and bare `global` emits warning.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` if MBR16 triggers false ELF error or warning escalates.
     *
     * # Diagnostic & DAR Codes
     * Locks Track 0 MBR16 exemption and `[W-LANG-1303 | Tryte5 245/0xF5 Await]` advisory posture.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_asm_sec3_invariants_mbr16_exempt_and_docblock_warn() {                                                   // | || [A.4] T3_FN     ||
        let src = concat!(                                                                                           // | || [A.4] T3_S0     ||
            "; BLOCK 1:\n; BLOCK 2:\n[BITS 16]\n[ORG 0x7C00]\n; BLOCK 3:\n",                                         // | || [A.4] T3_S1     ||
            "nop\nglobal boot_entry\nboot_entry:\n  hlt\n; BLOCK 4:\n; BLOCK 5:\ndw 0xAA55\n",                       // | || [A.4] T3_S2     ||
        );                                                                                                           // | || [A.4] T3_SE     ||
        let mut r = CheckReport::default();                                                                          // | || [A.4] T3_RP     ||
        audit_asm_content(Path::new("mbr.asm"), src.as_bytes(), &mut r);                                             // | || [A.4] T3_CL     ||
        assert_eq!(r.verdict(), T4Verdict::Proceed, "{:?}", r.issues);                                               // | || [A.4] T3_A1     ||
        assert!(r.issues.iter().any(|i| i.diag_code == Some(DIAG_LANG_ASM_DOCBLOCK_WARN)));                          // | || [A.4] T3_A2     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying `asm_self_audit`, 16B Proof Sheet & `0x04`.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `asm_verify_proof_sheet` packs `0x04` and `commit_asm_verify_baton` succeeds.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on proof or commit law regression.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x04` release without `[E-LANG-1304 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_asm_verify_sec4_emergence_proof_sheet_and_commit() {                                                     // | || [A.4] T4_FN     ||
        assert!(asm_self_audit().is_ok());                                                                           // | || [A.4] T4_SA     ||
        assert_eq!(asm_verify_triad_gate(5), AsmLeafStatus::Proceed);                                                // | || [A.4] T4_TG     ||
        let ps = asm_verify_proof_sheet();                                                                           // | || [A.4] T4_PS     ||
        let card = asm_verify_flight_card();                                                                         // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_asm_verify_ready());                                                                              // | || [A.4] T4_RD     ||
        assert_eq!(commit_asm_verify_baton(&card), Ok(ASM_VERIFY_BATON_BIT));                                        // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `AsmVerifyProofSheet` evaluating Sec 1..Sec 4 once (`1x`) & releasing `0x04`.       | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `asm/mod.rs` verify `asm::verify` in O(1) without cascading re-evaluations.                    | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `asm_verify_flight_card` and `is_asm_verify_ready`.                          | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `asm_verify_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `asm::verify` criteria once (`1x`) and synthesizes a 16-byte [`AsmVerifyProofSheet`].
 *
 * # Arguments
 * None (evaluates downward seals and [`asm_self_audit`] in a single pass).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`AsmVerifyProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x04` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 1304` (`[E-LANG-1304 | Tryte5 243/0xF3 Halt]`) on failure.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn asm_verify_proof_sheet() -> AsmVerifyProofSheet {                                                             // | || [A.5] FN_PS     ||
    let s1: i8 = if ASM_TYPES_SEALED == 1 && ASM_SCAN_SEALED == 1 && ASM_VERIFY_INTERFACE_REV == 5 {                 // | || [A.5] PS_S1A    ||
        1                                                                                                            // | || [A.5] PS_S1B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S1E    ||
    let s2: i8 = if asm_self_audit().is_ok() { 1 } else { -2 };                                                      // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 {                                                                                        // | || [A.5] PS_S3A    ||
        eval_asm_verify_status(ASM_VERIFY_INTERFACE_REV, true) as i8                                                 // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3E    ||
    let s4: i8 = if s1 == 1 && s2 == 1 && ASM_VERIFY_SEALED == 1 { s3 } else { -2 };                                 // | || [A.5] PS_S4     ||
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
        (ASM_VERIFY_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                             // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    AsmVerifyProofSheet {                                                                                            // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RETE   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Proves every NASM & GAS mode, W^X stack, heap & template check stays honest.           : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks 7 compile-time calipers, `asm_self_audit`, 10-template test & 16B Proof.   : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B Assembly verify leaf (`0x04`) `rust_audit.lib` bench releasing  : || [A.6] ENGINE    ||
// ||   :   `0x04` strictly when downward `types|scan` seals and coded DAR tests hold (`no_leak=true`).                 : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    Readiness & Card : `asm_verify_flight_card` & `is_asm_verify_ready`.                          | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] Double-Rail/T5   : `project_asm_verify_rail` & `project_asm_verify_tryte5`.                   | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  Earned Baton     : `ASM_VERIFY_SEALED = 1` & Proof Card reconciliation (`0x04`).              | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  Commit Gate      : `can_commit_asm_verify` & `commit_asm_verify_baton`.                       | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] 4 States & 3rd   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live Readiness & 12B Flight Card Synthesizer | Z=0 PLAY ]--------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12B `AsmVerifyFlightCard` via 1x `asm_verify_proof_sheet` & exposes leaf readiness.     | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero double-eval: Flight Card reads `ProofSheet` once (`1x`) and maps its verdict onto both rails.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only constructors returning exact 12B POD and boolean readiness predicate.                    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `asm_verify_flight_card` & `is_asm_verify_ready` ([MIN/REQ]) ]------------------------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: 1x Flight Card & Readiness Predicate ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes the 12-byte [`AsmVerifyFlightCard`] by evaluating [`asm_verify_proof_sheet`] once.
 *
 * # Arguments
 * None (evaluates Block 4 `asm_verify_proof_sheet()` once cleanly).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`AsmVerifyFlightCard`] carrying `baton_mask`, `dar_code`,
 * CPI-/SI rails, `leaf_index = 3`, and zero `reserved`.
 *
 * # Panics & Invariants
 * Single-pass zero-heap synthesis avoiding double evaluation of Block 4 checks; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Valid proof -> `baton_mask = 0x04`, `dar_code = 0`, `macro_cpi = +1`, `micro_si = +1`
 * - Self-audit halt -> `dar_code = 1304` (`[E-LANG-1304 | Tryte5 243/0xF3 Halt]`)
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn asm_verify_flight_card() -> AsmVerifyFlightCard {                                                             // | || [C.1] FN_FC     ||
    let ps = asm_verify_proof_sheet();                                                                               // | || [C.1] FC_PS     ||
    AsmVerifyFlightCard {                                                                                            // | || [C.1] FC_0      ||
        baton_mask: if ps.earned_baton != 0 { ASM_VERIFY_BATON_BIT } else { 0 },                                     // | || [C.1] FC_1      ||
        dar_code: u32::from(ps.escalation_code),                                                                     // | || [C.1] FC_2      ||
        macro_cpi: if ps.validity > 0 { 1 } else { -2 },                                                             // | || [C.1] FC_3      ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_4      ||
        leaf_index: 3,                                                                                               // | || [C.1] FC_5      ||
        reserved: 0,                                                                                                 // | || [C.1] FC_6      ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `asm::verify` earns its `0x04` leaf baton cleanly.
 *
 * # Arguments
 * None (evaluates `asm_verify_proof_sheet()` once).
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
pub fn is_asm_verify_ready() -> bool { asm_verify_proof_sheet().earned_baton != 0 }                                // ==| || [C.1] FN_RD     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail Label & Tryte5 Sentinel Projectors | Z=0 PROJECT ]-------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `AsmVerifyFlightCard` onto CPI-/SI Double-Rail labels & Tryte5 sentinel bytes.             | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Wing-7B Assembly verifier telemetry aligned with Track 0 Tryte5 (`243..246`) & Double-Rail.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` matchers reverse-walking `Closing <-- Audit` over `(macro_cpi, micro_si)`.          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail & Tryte5 Projection Functions ([STD]) ]------------------------------------------------ | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: `project_asm_verify_rail` & `project_asm_verify_tryte5` ] - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects [`AsmVerifyFlightCard`] onto its CPI-/SI Double-Rail status label.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`AsmVerifyFlightCard`].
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
pub const fn project_asm_verify_rail(card: &AsmVerifyFlightCard) -> &'static str {                                   // | || [C.2] FN_RL     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] RL_MT     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] RL_1      ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] RL_2      ||
        (_, -1) => "THROW:ROLLBACK",                                                                                 // | || [C.2] RL_3      ||
        _ => "TRIPWIRE:HALT",                                                                                        // | || [C.2] RL_4      ||
    }                                                                                                                // | || [C.2] RL_MTE    ||
}                                                                                                                    // | || [C.2] FN_RLE    ||
/**
 * Projects [`AsmVerifyFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`AsmVerifyFlightCard`].
 *
 * # Returns
 * `246` (`Proceed`), `245` (`Await`), `244` (`Rollback`), or `243` (`Halt`).
 *
 * # Panics & Invariants
 * Pure `const fn` grounded on `crate::error::Tryte5Trunk::as_u8`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps directly to Track 0 Tryte5 sentinels (`243/0xF3 Halt` through `246/0xF6 Proceed`).
 */                                                                                                                  // | || [C.2] DOC_T5    ||
#[must_use]                                                                                                          // | || [C.2] MU_T5     ||
pub const fn project_asm_verify_tryte5(card: &AsmVerifyFlightCard) -> u8 {                                           // | || [C.2] FN_T5     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { crate::error::Tryte5Trunk::Halt.as_u8() }                        // | || [C.2] T5_H      ||
    else if card.micro_si == -1 { crate::error::Tryte5Trunk::Rollback.as_u8() }                                      // | || [C.2] T5_R      ||
    else if card.micro_si == 0 { crate::error::Tryte5Trunk::Await.as_u8() }                                          // | || [C.2] T5_A      ||
    else { crate::error::Tryte5Trunk::Proceed.as_u8() }                                                            // ==| || [C.2] T5_P      ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Earned Leaf Baton Seal (`0x04`) | Z=0 RECORD ]------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes compile-time sealed baton `ASM_VERIFY_SEALED = 1` consumed by `asm/mod.rs`.               | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Enables O(1) earned-baton interlocking across Wing-7B `asm/` without recursive runtime audits.      | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Single `pub const u32` locked by Block 4 `A.5` and verified by `asm/mod.rs` `A.1`.                  | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Compile-Time Earned Baton Lock ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] BATON   ||
// || | - - [ Group C.3.1.a: `ASM_VERIFY_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/**
 * Compile-time earned baton seal confirming Wing-7B `asm::verify` (`0x04`) stands sealed.
 *
 * # Value & Invariants
 * Fixed at `1` after Block 4 static calipers verify downward `ASM_TYPES_SEALED == 1`,
 * `ASM_SCAN_SEALED == 1`, and 12B/16B PODs; read by `asm/mod.rs` in O(1).
 *
 * # Diagnostic & DAR Codes
 * Any non-`1` drift halts downstream compile-time assertions and `[E-LANG-1304 | Tryte5 243/0xF3]`.
 */                                                                                                                  // | || [C.3] DOC_SL    ||
pub const ASM_VERIFY_SEALED: u32 = 1;                                                                              // ==| || [PIN] SEALED=1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate | Z=0 COMMIT ]---------------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Releases `ASM_VERIFY_BATON_BIT` (`0x04`) strictly when `card` clears Commit Law invariants.         | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses to release a baton when padding, leaf ordinal, or T4 state drifts (`-1`/`-2`).              | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_asm_verify` pure predicate gating `commit_asm_verify_baton`.                            | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Release ([MIN/REQ]) ]------------------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: `can_commit_asm_verify` & `commit_asm_verify_baton` ] - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release baton `0x04`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`AsmVerifyFlightCard`].
 *
 * # Returns
 * `true` strictly when `baton_mask == 0x04`, `dar_code == 0`, `macro_cpi > 0`,
 * `micro_si >= 0`, `leaf_index == 3`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Pure `const fn` gating [`commit_asm_verify_baton`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal maps to `[E-LANG-1304 | Tryte5 243/0xF3 Halt]` in [`commit_asm_verify_baton`].
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_asm_verify(card: &AsmVerifyFlightCard) -> bool {                                             // | || [C.4] FN_CAN    ||
    ASM_VERIFY_SEALED == 1 && card.baton_mask == ASM_VERIFY_BATON_BIT && card.dar_code == 0                          // | || [C.4] CAN_1     ||
        && card.macro_cpi > 0 && card.micro_si >= 0 && card.leaf_index == 3 && card.reserved == 0                  // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_asm_verify`] before releasing `ASM_VERIFY_BATON_BIT` (`0x04`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`AsmVerifyFlightCard`] seeking leaf baton release.
 *
 * # Returns
 * `Ok(ASM_VERIFY_BATON_BIT)` (`0x04`) when all Commit Law invariants pass cleanly.
 *
 * # Errors
 * Returns `Err("E-LANG-1304")` whenever [`can_commit_asm_verify`] returns `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal emits `[E-LANG-1304 | Tryte5 243/0xF3 Halt]` (`DIAG_LANG_ASM_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_asm_verify_baton(card: &AsmVerifyFlightCard) -> Result<u32, &'static str> {                      // | || [C.4] FN_CMT    ||
    if can_commit_asm_verify(card) { Ok(ASM_VERIFY_BATON_BIT) } else { Err("E-LANG-1304") }                        // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes NASM & GNU GAS verification cleanly across boot sectors and ELF64 silicon code. : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `audit_asm_*`, `asm_self_audit`, `ASM_VERIFY_SEALED` & `0x04` baton.   : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B Assembly verify (`0x04`) leaf closing with 12B/16B PODs & seal. : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=operational | t4_state=+1:PROCEED | t4_positions=4       : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ double_rail=true | proof_bound=true | commit_mode=pass_on | witness_states=4 | no_leak=true: || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ audience=tri | schema_tier=standard | third_key=true | subsections=4 | groups=4            : || [C.5] CONTR_3   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Assembly verifier passes self-audit & templates and commits `0x04`.        : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Advisory exported-global doc posture rests calmly at `0:AWAIT`.            : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Missing mode, heap call, or exec stack triggers `-1:ROLLBACK` cleanly.     : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Downward seals or self-audit halt stops fail-closed (`E-LANG-1304`).       : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Genesis 39:10 (open:WEB) [C4.187[+-++0]]                                                 : || [C.5] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
