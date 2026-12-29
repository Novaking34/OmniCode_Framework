// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7C .tape Auditor Capsule Hub       | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Mod-Hub Ontology ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omnicheck/src/auditors/languages/omnicode/tape/mod.rs                                  | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.tape                                                | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.omnicode.tape                                      | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7C (`0x0002`) - Native `.tape` Auditor Capsule Hub (`0x07` -> Wing-7C Bit `0x0002`) | || [M.2] LAYER     ||
// || | @archetype     rust_mod_hub | split_orchestrator | std_only | zero_deps | zero_unsafe | tier_1_working          | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_mod_hub ] | Option A 143+1 LF = 144 B | Rust 2024                          | || [M.2] ONTOLOGY  ||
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
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Hub Seams ([MIN/REQ]) ]------------------------------------- | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck` Wing 7C Native `.tape` Capsule)               | || [M.4] SYSTEM    ||
// || | @role          Orchestrate `.tape` `types`, `scan` & `verify` (`0x07`) Into Wing-7C Bit `0x0002`                | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7C `.tape` Capsule Hub)                      | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(1) 3-leaf baton rollup (`0x01|0x02|0x04 == 0x07`) -> Wing-7C Bit `0x0002`                      | || [M.5] SCALE     ||
// || | @format        rust_vault_mod_hub                                                                               | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x01 (types) | IDEAL=0x07 (3 leaves) | MAX=0x0002 OmniCode Bit 1            | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.mod_hub schema_tier:standard                                | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: omnicode/mod.rs | below: Rungs 1..6 (`0x007F`) | children: types, scan, verify           | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Exposes dedicated `.tape` ribbon auditing (`audit_tape_*`, `tape_self_audit`).                | || [M.6] INVAR 2   ||
// || |                3. Capsule bit `0x0002` commits strictly when all 3 child leaves (`0x07`) pass proof gates.      | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 2 Kings 12:19                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "And the rest of the acts of Joash, and all that he did, are they not written in the book of the            : || [Z:-1] KJV_TXT  ||
// ||   :    chronicles of the kings of Judah?"                                                                         : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web 2 Kings 15:6                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "Now the rest of the acts of Azariah, and all that he did, aren't they written in the book of the           : || [Z:-1] WEB_TXT  ||
// ||   :    chronicles of the kings of Judah?"                                                                         : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C40.149[0+00+]] (2 Kings 12:19) | [C40.211[+0+00]] (2 Kings 15:6) dual-witness coordinates    : || [Z:-1] ANCHOR   ||
// ||   : @principle     A dedicated `.tape` capsule hub guards Rung-2 prose ribbons from METADATA straight to REEL     : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:91bca9869dfc66848bad89ec:213b4d2b1c5f5ec359bcd5be51360a6caf812aacfa377630      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Provides a dedicated front door for checking `.tape` prose-ribbon modules, verifying : || [M.8] HUMAN     ||
// ||   :     the ordered 5-Block spine (`METADATA..REEL`) and W^X safety cleanly.                                      : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Mounts `types`, `scan`, and `verify`, exposing `TAPE_AUDITOR_ID`,              : || [M.8] INTERMED  ||
// ||   :     `audit_tape_file*`, `audit_tape_content*`, `audit_tape_block_unit*`, and `tape_self_audit()`.             : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-heap Wing-7C `rust_mod_hub` interlocking downward on Rungs 1..6  : || [M.8] ENGINE    ||
// ||   :     (`0x007F`) and rolling `types|scan|verify` (`0x07`) into OmniCode Wing Bit `0x0002`.                      : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.mod_hub | modules=10 | tags=24 | seal=V2 | no_leak=true            : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, `.tape` capsule hub contract, and ALGO-02 V2 witness locked; yielding Static Hemisphere X.          : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Native `.tape` Capsule Hub         | [Z:+1] OPEN   || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Module Doc | [O.2] Leaves & Re-Exports | [O.3] Pins | [O.4] PODs | [O.5..6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index (class=rust_opening.mod_hub | O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------+ || [MIN/REQ] O.0   ||
// || | - [O.1] Module Doc  : Inner `/*! ... */` documentation for Wing-7C `omnicode::tape` capsule hub.                | || [O.0] ITEM_1    ||
// || | - [O.2] Submodules  : Mounts downward `types`, `scan`, `verify` (`0x01|0x02|0x04`) & re-exports public API.     | || [O.0] ITEM_2    ||
// || | - [O.3] Pins        : Rev 5, full child mask `0x07`, Wing-7C baton `0x0002`, and `TAPE_HUB_MODULE_ID`.          | || [O.0] ITEM_3    ||
// || | - [O.4] Proof PODs  : Fixed 12-byte `TapeHubFlightCard` and 16-byte `TapeHubProofSheet` C-ABI PODs.             | || [O.0] ITEM_4    ||
// || | - [O.5..6] Posture  : Tri-Audience mental model and `@intake_posture` gate into Block 3.                        | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module-Level Rustdoc Header | Z=0 DOCS ]---------------------------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Documents Wing-7C `omnicode::tape` capsule hub rolling `types|scan|verify` into `0x0002`.           | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Exposes one clean public `.tape` 5-stage ribbon auditor surface for `omni_tape` & `omnicode`.       | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Inner `/*! ... */` module rustdoc verified cleanly under `cargo doc -D warnings`.                   | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Inner Module Documentation ([MIN/REQ]) ]----------------------------------------------------------- | || [O.1.1] DOC     ||
// || | - - [ Group O.1.1.a: `omnicode::tape` Hub Rustdoc ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Wing-7C capsule hub for native `.tape` 5-stage keyword ribbon verification
 * (`auditors::languages::omnicode::tape`).
 *
 * # Purpose
 * Mounts the three downward capsule leaves (`types`, `scan`, `verify`), re-exports the flat
 * public `.tape` auditor API (`TAPE_AUDITOR_ID`, `TAPE_SPINE_KEYWORDS`, `audit_tape_content*`,
 * `tape_self_audit`), and rolls leaf Proof Sheets (`0x07`) into Wing-7C capsule baton `0x0002`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0201..0204]`: Native `.tape` spine order, clause/flow, W^X & self-audit DAR codes.
 */                                                                                                                  // | || [O.1] MOD_DOCE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward Submodule Mounts & Public Re-Exports | Z=0 SUBMODULES ]---------------------------------------+ || [O.2] SUBMODS   ||
// || | DOC: WHAT - Mounts `types`, `scan`, `verify` and re-exports public `.tape` auditor symbols.                     | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps downward intra-capsule hierarchy clean while presenting a flat ergonomic API to callers.      | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit `pub mod` mounts and named `pub use` statements (zero glob exports).                       | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Submodule Mounts & Flat Re-Exports ([MIN/REQ]) ]--------------------------------------------------- | || [O.2.1] MOUNTS  ||
// || | - - [ Group O.2.1.a: `types`, `scan`, `verify` Mounts & Public Re-Exports ] - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
/**
 * Leaf 1 (`0x01`): `.tape` spine constants, Six Clauses, scan outcome struct, status, and PODs.
 */                                                                                                                  // | || [O.2] DOC_M1    ||
pub mod types;                                                                                                       // | || [O.2] MOD_TY    ||
/**
 * Leaf 2 (`0x02`): pure single-pass 5-stage spine, border/flow, and Six-Clause `.tape` scanner.
 */                                                                                                                  // | || [O.2] DOC_M2    ||
pub mod scan;                                                                                                        // | || [O.2] MOD_SC    ||
/**
 * Leaf 3 (`0x04`): `.tape` spine/W^X verifier, Rung-6 5-Block dispatch, and self-audit probe.
 */                                                                                                                  // | || [O.2] DOC_M3    ||
pub mod verify;                                                                                                      // | || [O.2] MOD_VF    ||
pub use scan::{                                                                                                      // | || [O.2] RE_SC0    ||
    TAPE_SCAN_BATON_BIT, TAPE_SCAN_MODULE_ID, TAPE_SCAN_SEALED, is_tape_scan_ready,                                  // | || [O.2] RE_SC1    ||
    scan_tape_source, tape_scan_proof_sheet,                                                                         // | || [O.2] RE_SC2    ||
};                                                                                                                   // | || [O.2] RE_SCE    ||
pub use types::{                                                                                                     // | || [O.2] RE_TY0    ||
    DIAG_OMNI_TAPE_CLAUSE_OR_LOWER, DIAG_OMNI_TAPE_SELF_AUDIT_HALT, DIAG_OMNI_TAPE_SPINE_ORDER,                      // | || [O.2] RE_TY1    ||
    DIAG_OMNI_TAPE_WX_OR_CLASS, TAPE_AUDITOR_ID, TAPE_CAPSULE_BATON_BIT, TAPE_SIX_CLAUSES,                           // | || [O.2] RE_TY2    ||
    TAPE_SPINE_KEYWORDS, TAPE_TYPES_BATON_BIT, TAPE_TYPES_MODULE_ID, TAPE_TYPES_SEALED,                              // | || [O.2] RE_TY3    ||
    TapeLeafStatus, TapeScanOutcome, is_tape_types_ready, tape_types_proof_sheet,                                    // | || [O.2] RE_TY4    ||
};                                                                                                                   // | || [O.2] RE_TYE    ||
pub use verify::{                                                                                                    // | || [O.2] RE_VF0    ||
    TAPE_VERIFY_BATON_BIT, TAPE_VERIFY_MODULE_ID, TAPE_VERIFY_SEALED, audit_tape_content,                            // | || [O.2] RE_VF1    ||
    audit_tape_content_scoped, audit_tape_content_with_rules, is_tape_verify_ready,                                  // | || [O.2] RE_VF2    ||
    tape_self_audit, tape_verify_proof_sheet,                                                                        // | || [O.2] RE_VF3    ||
};                                                                                                                   // | || [O.2] RE_VFE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Hub Revision, Masks & Identity Pins | Z=0 CONSTANTS ]----------------------------------------+ || [O.3] PINS      ||
// || | DOC: WHAT - Locks Rev 5, `TAPE_FULL_CHILD_MASK = 0x07`, `TAPE_HUB_MODULE_ID`, and submodule ID array.           | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives `omnicode/mod.rs` exact 3-leaf rollup bounds (`0x07 -> 0x0002`).                              | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Static `pub const` pins verified compile-time in Block 4 `A.1`.                                     | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Hub Revision, Child Mask & Submodule Roster ([MIN/REQ]) ]------------------------------------------ | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Immutable `tape` Hub Constants ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/**
 * Interface revision pin locked by the `omnicode::tape` capsule hub (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed to `5u32`; verified at compile time in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0204 | Tryte5 243/0xF3 Halt]`: Revision drift halts capsule commit.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const TAPE_HUB_INTERFACE_REV: u32 = 5;                                                                         // ==| || [PIN] REV=5     ||
/**
 * Required 3-leaf intra-capsule bitmask (`0x01 | 0x02 | 0x04 == 0x07`).
 *
 * # Value & Invariants
 * All three downward leaves (`types`, `scan`, `verify`) must clear before `0x0002` releases.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0204 | Tryte5 243/0xF3 Halt]`: Partial child mask refuses Wing-7C baton.
 */                                                                                                                  // | || [O.3] DOC_MSK   ||
pub const TAPE_FULL_CHILD_MASK: u32 =                                                                                // | || [O.3] MSK_0     ||
    TAPE_TYPES_BATON_BIT | TAPE_SCAN_BATON_BIT | TAPE_VERIFY_BATON_BIT;                                            // ==| || [PIN] MASK=0x07 ||
/**
 * Canonical dot-separated hub module identifier matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Fixed string `"omnicode.track7.validator.omnicheck.auditors.languages.omnicode.tape"`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0204 | Tryte5 243/0xF3 Halt]`: Verified non-empty in Block 4 `A.1`.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const TAPE_HUB_MODULE_ID: &str =                                                                                 // | || [O.3] MID_0     ||
    "omnicode.track7.validator.omnicheck.auditors.languages.omnicode.tape";                                        // ==| || [PIN] MOD_ID    ||
/**
 * Ordered 3-leaf submodule identifier roster for `omnicode::tape`.
 *
 * # Value & Invariants
 * Holds `[types, scan, verify]` in strict baton order (`0x01`, `0x02`, `0x04`); verified unique.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0204 | Tryte5 243/0xF3 Halt]`: Duplicate or empty ID fails hub self-audit.
 */                                                                                                                  // | || [O.3] DOC_RST   ||
pub const TAPE_SUBMODULE_IDS: [&str; 3] = [                                                                          // | || [O.3] RST_0     ||
    TAPE_TYPES_MODULE_ID, TAPE_SCAN_MODULE_ID, TAPE_VERIFY_MODULE_ID,                                                // | || [O.3] RST_1     ||
];                                                                                                                 // ==| || [PIN] SUBMODS   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: C-ABI Hub Flight Card & Proof Sheet PODs | Z=0 ONTOLOGY ]----------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Declares exact 12-byte `TapeHubFlightCard` and 16-byte `TapeHubProofSheet` PODs.                    | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Gives `omnicode/mod.rs` O(1) capsule rollup visibility (`0x07 -> 0x0002`).                          | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` zero-padding layouts verified statically in Block 4 `A.1`.                             | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: `TapeHubFlightCard` & `TapeHubProofSheet` ([STD]) ]------------------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: 12B Hub Flight Card & 16B Hub Proof Sheet PODs ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for the `omnicode::tape` capsule hub.
 *
 * # Fields
 * - `active_mask`: Observed bitwise OR of ready child leaves (`0x07` full pass).
 * - `expected_mask`: Required child mask (`TAPE_FULL_CHILD_MASK == 0x07`).
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `leaf_count` / `reserved`: Submodule leaf count (`3`) and zero tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0204 | Tryte5 243/0xF3 Halt]`: Returned when Commit Law refuses `0x0002`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct TapeHubFlightCard {                                                                                       // | || [O.4] FC_DEF    ||
    /**
     * Observed bitwise OR of ready leaves (`0x01 | 0x02 | 0x04`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub active_mask: u32,                                                                                            // | || [POD] ACTIVE    ||
    /**
     * Required 3-leaf mask (`0x07`).
     */                                                                                                              // | || [O.4] FC_F2     ||
    pub expected_mask: u32,                                                                                          // | || [POD] EXPECT    ||
    /**
     * Macro CPI- rail clarity (`+1` clear, `-2` trip).
     */                                                                                                              // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /**
     * Micro -SI execution verdict (`+1`, `0`, `-1`, `-2`).
     */                                                                                                              // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /**
     * Registered downward leaf count (`3`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub leaf_count: u8,                                                                                              // | || [POD] COUNT     ||
    /**
     * Zero alignment tail (`0`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD for the `omnicode::tape` capsule hub.
 *
 * # Fields
 * - `earned_baton`: Packed baton word (`TAPE_CAPSULE_BATON_BIT == 0x0002` in high 16 bits).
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
pub struct TapeHubProofSheet {                                                                                       // | || [O.4] PS_DEF    ||
    /**
     * Packed capsule baton word (`0x0002` in high 16 bits when valid and sound, else `0`).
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
     * Section 2 child rollup verdict (`+1` or `-2`).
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
// ||   : For Everyday Builders: Exposes one clear home for verifying native `.tape` 5-stage keyword ribbons.           : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Re-exports `TAPE_SPINE_KEYWORDS`, `audit_tape_content*` & `0x07 -> 0x0002`.      : || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Wing-7C capsule hub (`0x07 -> 0x0002`) for `omnicode/mod.rs`. : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.mod_hub | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true   : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | `.tape` Capsule Mask & Hub Gate           | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] Active Leaf Mask | [B.2] Hub Status Evaluator | [B.3] Tri-Aud WHY & Contract    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Hub Map (class=rust_body.mod_hub | B.1..B.2 -> B.3 | BODY --> AUDIT) | Z=0 MAP ]------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Leaf Mask       : `tape_active_leaf_mask` OR-ing ready `types|scan|verify` into `0x07`.      | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Status Gate     : `eval_tape_hub_status` pure `const fn` quad-state hub evaluator.           | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Tri-Aud WHY     : Zero-`#[test]` Body boundary + `@body_contract` handoff to Block 4.        | || [B.0] ITEM_3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Active 3-Leaf Readiness Mask Collector | Z=0 ROLLUP ]-----------------------------------------+ || [B.1] ROLLUP    ||
// || | DOC: WHAT - Queries `types`, `scan`, and `verify` readiness predicates into one 3-bit mask (`0x07`).            | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Makes intra-capsule child readiness inspectable in O(1) before Wing-7C baton `0x0002` fires.        | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Bitwise OR of disjoint leaf baton constants (`0x01`, `0x02`, `0x04`).                               | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `tape_active_leaf_mask` ([MIN/REQ]) ]-------------------------------------------------------------- | || [B.1.1] MASK    ||
// || | - - [ Group B.1.1.a: `tape_active_leaf_mask` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Computes the bitwise OR of ready downward leaves (`types | scan | verify`) inside `tape`.
 *
 * # Arguments
 * None (queries each leaf's readiness predicate once).
 *
 * # Returns
 * `u32` bitmask where `TAPE_FULL_CHILD_MASK` (`0x07`) signifies all three leaves are ready.
 *
 * # Panics & Invariants
 * Pure zero-allocation rollup; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0204 | Tryte5 243/0xF3 Halt]`: Any missing leaf bit holds `0x0002` back.
 */                                                                                                                  // | || [B.1] DOC_MSK   ||
#[must_use]                                                                                                          // | || [B.1] MU_MSK    ||
pub fn tape_active_leaf_mask() -> u32 {                                                                              // | || [B.1] FN_MSK    ||
    let mut m: u32 = 0;                                                                                              // | || [B.1] MSK_0     ||
    if is_tape_types_ready() { m |= TAPE_TYPES_BATON_BIT; }                                                          // | || [B.1] MSK_1     ||
    if is_tape_scan_ready() { m |= TAPE_SCAN_BATON_BIT; }                                                            // | || [B.1] MSK_2     ||
    if is_tape_verify_ready() { m |= TAPE_VERIFY_BATON_BIT; }                                                        // | || [B.1] MSK_3     ||
    m                                                                                                              // ==| || [B.1] MSK_RET   ||
}                                                                                                                    // | || [B.1] FN_MSKE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Pure Quad-State Hub Status Evaluator | Z=0 GATE ]-------------------------------------------+ || [B.2] GATE      ||
// || | DOC: WHAT - Evaluates Rev 5, observed mask & expected mask into `TapeLeafStatus`.                               | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces fail-closed `Halt` / `Rollback` / `Await` / `Proceed` rules on `tape` hub rollups.         | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` checking lower leaf seals, `rev == 5`, `expected != 0`, and mask completeness.      | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `eval_tape_hub_status` Pure Evaluator ([MIN/REQ]) ]------------------------------------------------ | || [B.2.1] EVAL    ||
// || | - - [ Group B.2.1.a: `eval_tape_hub_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * Evaluates [`TapeLeafStatus`] for the `omnicode::tape` capsule hub from revision and leaf masks.
 *
 * # Arguments
 * - `rev`: Observed hub interface revision (expected `5`).
 * - `active_mask`: Observed bitwise OR of ready child leaves.
 * - `expected_mask`: Required child bitmask (normally `0x07`).
 *
 * # Returns
 * - [`TapeLeafStatus::Halt`] (`-2`) if leaf seals drift, `rev != 5`, or `expected_mask == 0`.
 * - [`TapeLeafStatus::Rollback`] (`-1`) if `active_mask == 0`.
 * - [`TapeLeafStatus::Await`] (`0`) if `(active_mask & expected_mask) != expected_mask`.
 * - [`TapeLeafStatus::Proceed`] (`+1`) when every expected leaf bit is active.
 *
 * # Panics & Invariants
 * Pure `const fn` with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0204 | Tryte5 243/0xF3 Halt]`: Returned on ABI drift or empty expected mask.
 */                                                                                                                  // | || [B.2] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.2] MU_EV     ||
pub const fn eval_tape_hub_status(                                                                                   // | || [B.2] FN_EV0    ||
    rev: u32, active_mask: u32, expected_mask: u32,                                                                  // | || [B.2] FN_EV1    ||
) -> TapeLeafStatus {                                                                                                // | || [B.2] FN_EV     ||
    if TAPE_TYPES_SEALED != 1 || TAPE_SCAN_SEALED != 1 || TAPE_VERIFY_SEALED != 1                                    // | || [B.2] EV_C1A    ||
        || rev != TAPE_HUB_INTERFACE_REV || expected_mask == 0                                                       // | || [B.2] EV_C1B    ||
    {                                                                                                                // | || [B.2] EV_C1C    ||
        TapeLeafStatus::Halt                                                                                         // | || [B.2] EV_H      ||
    } else if active_mask == 0 {                                                                                     // | || [B.2] EV_C2     ||
        TapeLeafStatus::Rollback                                                                                     // | || [B.2] EV_R      ||
    } else if (active_mask & expected_mask) != expected_mask {                                                       // | || [B.2] EV_C3     ||
        TapeLeafStatus::Await                                                                                        // | || [B.2] EV_A      ||
    } else {                                                                                                         // | || [B.2] EV_C4     ||
        TapeLeafStatus::Proceed                                                                                    // ==| || [B.2] EV_P      ||
    }                                                                                                                // | || [B.2] EV_END    ||
}                                                                                                                    // | || [B.2] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||   + - [ B.3: Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - + || [B.3] CONTRACT  ||
// ||   : For Everyday Builders: Confirms all three `.tape` pieces are active together before passing work upward.      : || [B.3] HUMAN     ||
// ||   : For Intermediate Developers: Collects `0x01|0x02|0x04` and grades capsule completeness via a pure `const fn`. : || [B.3] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Pure `rust_body.mod_hub` Wing-7C capsule hub (`subsystems=2`).          : || [B.3] ENGINE    ||
// ||   : @body_contract class=rust_body.mod_hub | subsystems=2 | zero_deps=true | zero_unsafe=true | no_leak=true      : || [B.3] CONTR_1   ||
// ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=2                                : || [B.3] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.3] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | `tape` Hub QA           | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Calipers | [A.2] Self-Audit | [A.3] Triad | [A.4] Tests | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX (class=rust_audit.mod_hub | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ATRIUM ]---------------+ || [MIN/REQ] A.0   ||
// || | - [A.1] [VERIFY]   Calipers    : Compile-time pins for 3 leaf seals, `0x07`, `0x0002` & 12B/16B POD ABI.        | || [A.0] STEP_1    ||
// || | - [A.2] [VALIDATE] Self-Audit  : `tape_hub_self_audit` cascading 3 leaves + unique submodule ID scan.           | || [A.0] STEP_2    ||
// || | - [A.3] [TRIAD]    Triad Gate  : `tape_hub_triad_gate` & O(1) `DAR_MAP` for `omnicode::tape`.                   | || [A.0] STEP_3    ||
// || | - [A.4] [UNIT]     Unit Suite  : Four-Section inline hub tests confirming `0x07 -> 0x0002` baton relay.         | || [A.0] STEP_4    ||
// || | - [A.5] [PROOF]    Proof Sheet : 1x executable `tape_hub_proof_sheet` rolling 3 leaves into `0x0002`.           | || [A.0] STEP_5    ||
// || | - [A.6] [WHY]      Contract    : Tri-Audience WHY + `@audit_contract` sealing Block 4.                          | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 VERIFY ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 3 leaf seals, `TAPE_FULL_CHILD_MASK == 0x07`, `0x0002` & 1B/12B/16B POD sizes.                | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Fails compilation immediately if any `.tape` leaf seal, mask, or POD layout drifts.                 | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Seven zero-cost `const _: () = assert!(...)` assertions verified before runtime.                    | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static 3-Leaf Seals, Masks & C-ABI Layout Assertions ([MIN/REQ]) ]--------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Seven Compile-Time `tape` Hub Calipers ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(TAPE_TYPES_SEALED == 1 && TAPE_SCAN_SEALED == 1 && TAPE_VERIFY_SEALED == 1);                 // ==| || [A.1] LWR_PIN   ||
const _: () = assert!(TAPE_HUB_INTERFACE_REV == 5 && TAPE_FULL_CHILD_MASK == 0x07);                                // ==| || [A.1] MSK_PIN   ||
const _: () = assert!(TAPE_CAPSULE_BATON_BIT == 0x0002 && TAPE_SUBMODULE_IDS.len() == 3);                          // ==| || [A.1] BIT_PIN   ||
const _: () = assert!(!TAPE_HUB_MODULE_ID.is_empty());                                                             // ==| || [A.1] ID_PIN    ||
const _: () = assert!(core::mem::size_of::<TapeLeafStatus>() == 1);                                                // ==| || [A.1] ENM_PIN   ||
const _: () = assert!(core::mem::size_of::<TapeHubFlightCard>() == 12);                                            // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<TapeHubProofSheet>() == 16);                                            // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Cascading Hub Self-Audit) | Z=0 VALIDATE ]--------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Cascades `types`, `scan`, and `verify` self-audits and validates unique submodule identifiers.      | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees all 3 `.tape` leaves hold invariant truth before Wing-7C baton `0x0002` fires.           | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Calls `types::tape_types_self_audit`, `scan::tape_scan_self_audit`, and `tape_self_audit`.          | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Cascading `tape_hub_self_audit` ([MIN/REQ]) ]------------------------------------------------------ | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `tape_hub_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Cascades non-destructive self-audits across `types`, `scan`, and `verify` and checks unique IDs.
 *
 * # Arguments
 * None (evaluates all 3 downward leaves and the 3-entry static submodule roster in memory).
 *
 * # Returns
 * `Ok(())` when every leaf self-audit passes and all 3 `TAPE_SUBMODULE_IDS` are distinct.
 *
 * # Errors
 * Returns the first leaf `[E-OMNI-0204]` failure or roster uniqueness error.
 *
 * # Panics & Invariants
 * Pure in-memory validation; never panics or writes disk.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0204 | Tryte5 243/0xF3 Halt]`: Halts `0x0002` capsule release on any failure.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn tape_hub_self_audit() -> Result<(), &'static str> {                                                           // | || [A.2] FN_SA     ||
    for (i, a) in TAPE_SUBMODULE_IDS.iter().enumerate() {                                                            // | || [A.2] SA_R0     ||
        if a.is_empty() {                                                                                            // | || [A.2] SA_R1     ||
            return Err("[E-OMNI-0204] tape hub roster contains empty submodule ID");                                 // | || [A.2] SA_R2     ||
        }                                                                                                            // | || [A.2] SA_R3     ||
        for b in &TAPE_SUBMODULE_IDS[(i + 1)..] {                                                                    // | || [A.2] SA_R4     ||
            if a == b {                                                                                              // | || [A.2] SA_R5     ||
                return Err("[E-OMNI-0204] tape hub roster contains duplicate submodule ID");                         // | || [A.2] SA_R6     ||
            }                                                                                                        // | || [A.2] SA_R7     ||
        }                                                                                                            // | || [A.2] SA_R8     ||
    }                                                                                                                // | || [A.2] SA_RE     ||
    types::tape_types_self_audit()?;                                                                                 // | || [A.2] SA_1      ||
    scan::tape_scan_self_audit()?;                                                                                   // | || [A.2] SA_2      ||
    tape_self_audit()                                                                                              // ==| || [A.2] SA_3      ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Hub Triad Gate & Tryte5 DAR Ledger | Z=0 TRIAD ]------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `tape_hub_triad_gate(expected)` and pins `DAR_MAP` for `omnicode::tape`.                       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) when hub self-audit breaks before releasing Wing-7C `0x0002`.                 | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `tape_hub_self_audit()` then `eval_tape_hub_status(5, active, expected)`.                     | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `tape_hub_triad_gate` & O(1) DAR Fault Map ([STD]) ]----------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `tape_hub_triad_gate` & O(1) `DAR_MAP` ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
// || | DAR_MAP  : A.1=O.3_0x07_12B@R20 | A.2=3_leaves_audit@R10 | A.3=triad_gate@R15 | A.4=hub_unit_suite@R5           | || [A.3] DAR_MAP   ||
/**
 * Runs the Wing-7C `omnicode::tape` Signal Triad gate against `expected_mask`.
 *
 * # Arguments
 * - `expected_mask`: Required 3-leaf mask (normally `TAPE_FULL_CHILD_MASK == 0x07`).
 *
 * # Returns
 * [`TapeLeafStatus::Halt`] when self-audit fails or `expected_mask == 0`, else the quad-state
 * verdict from [`eval_tape_hub_status`].
 *
 * # Panics & Invariants
 * Fails closed on any self-audit failure; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0204 | Tryte5 243/0xF3 Halt]`: Returned whenever hub audit or mask fails.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn tape_hub_triad_gate(expected_mask: u32) -> TapeLeafStatus {                                                   // | || [A.3] FN_TG     ||
    if tape_hub_self_audit().is_err() { return TapeLeafStatus::Halt; }                                               // | || [A.3] TG_SA     ||
    eval_tape_hub_status(TAPE_HUB_INTERFACE_REV, tape_active_leaf_mask(), expected_mask)                           // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [UNIT] Section 4 - Four-Section Inline Hub Unit Tests | Z=0 UNIT_TESTS ]-------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Verifies flat re-exports, `0x07 -> 0x0002` baton commit, fault cards & readiness handshake.         | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms all 3 `.tape` leaves converge cleanly under `cargo test --lib`.                            | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]` with zero test leakage outside Block 4.                      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section `tape` Hub Unit Suite ([STD]) ]------------------------------------------------------- | || [A.4.1] SUITE   ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    /**
     * Section 1 (`Always Pass`) inline test verifying re-exports, `0x07` mask & `0x0002` commit.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `tape_active_leaf_mask() == 0x07` and Wing-7C baton `0x0002` commits cleanly.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` on capsule rollup drift.
     *
     * # Diagnostic & DAR Codes
     * Confirms clean `+1:PROCEED` `0x0002` baton handoff.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_tape_hub_sec1_always_pass_reexports_and_baton() {                                                        // | || [A.4] T1_FN     ||
        assert_eq!(tape_active_leaf_mask(), TAPE_FULL_CHILD_MASK);                                                   // | || [A.4] T1_A1     ||
        let card = tape_hub_flight_card();                                                                           // | || [A.4] T1_FC     ||
        assert_eq!(commit_tape_hub_baton(&card), Ok(TAPE_CAPSULE_BATON_BIT));                                        // | || [A.4] T1_A2     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test verifying bad rev, zero mask, partial `Await` & card.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when all fault statuses and forged Flight Card commit refusals fire cleanly.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if any negative hub guard leaks.
     *
     * # Diagnostic & DAR Codes
     * Verifies `E-OMNI-0204` refusal on partial or forged cards.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_tape_hub_sec2_never_fail_guards_and_fault_cards() {                                                      // | || [A.4] T2_FN     ||
        assert_eq!(eval_tape_hub_status(0, 0x07, 0x07), TapeLeafStatus::Halt);                                       // | || [A.4] T2_A1     ||
        assert_eq!(eval_tape_hub_status(5, 0, 0x07), TapeLeafStatus::Rollback);                                      // | || [A.4] T2_A2     ||
        assert_eq!(eval_tape_hub_status(5, 0x03, 0x07), TapeLeafStatus::Await);                                      // | || [A.4] T2_A3     ||
        let bad = TapeHubFlightCard {                                                                                // | || [A.4] T2_B0     ||
            active_mask: 0x03, expected_mask: 0x07, macro_cpi: 1, micro_si: 0,                                       // | || [A.4] T2_B1     ||
            leaf_count: 3, reserved: 0,                                                                              // | || [A.4] T2_B2     ||
        };                                                                                                           // | || [A.4] T2_BE     ||
        assert!(commit_tape_hub_baton(&bad).is_err());                                                               // | || [A.4] T2_A4     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test verifying unique submodule IDs and hub self-audit.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when all 3 submodule IDs are distinct and `tape_hub_self_audit()` returns `Ok(())`.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_ne!` on roster drift.
     *
     * # Diagnostic & DAR Codes
     * Confirms unique `TAPE_SUBMODULE_IDS` with zero `[E-OMNI-0204]` faults.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_tape_hub_sec3_invariants_unique_submodule_ids() {                                                        // | || [A.4] T3_FN     ||
        assert_ne!(TAPE_SUBMODULE_IDS[0], TAPE_SUBMODULE_IDS[1]);                                                    // | || [A.4] T3_A1     ||
        assert_ne!(TAPE_SUBMODULE_IDS[1], TAPE_SUBMODULE_IDS[2]);                                                    // | || [A.4] T3_A2     ||
        assert!(tape_hub_self_audit().is_ok());                                                                      // | || [A.4] T3_A3     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying 16B Hub Proof Sheet, readiness & status.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `tape_hub_proof_sheet` packs `0x0002`, readiness holds, and status is `"READY"`.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on Proof Sheet or readiness drift.
     *
     * # Diagnostic & DAR Codes
     * Confirms `+1:PROCEED` `0x0002` capsule baton synthesis.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_tape_sec4_emergence_self_audit_and_readiness() {                                                         // | || [A.4] T4_FN     ||
        let ps = tape_hub_proof_sheet();                                                                             // | || [A.4] T4_PS     ||
        assert!(tape_self_audit().is_ok());                                                                          // | || [A.4] T4_SA     ||
        assert!(is_tape_auditor_ready());                                                                            // | || [A.4] T4_RD     ||
        assert_eq!(tape_auditor_status(), "READY");                                                                  // | || [A.4] T4_ST     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert_eq!(ps.earned_baton >> 16, TAPE_CAPSULE_BATON_BIT);                                                   // | || [A.4] T4_BT     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Capsule Proof Sheet Synthesizer (1x Rollup) | Z=0 PROOF SYNTHESIS ]-----------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `TapeHubProofSheet` rolling `types|scan|verify` once (`1x`) -> `0x0002`.            | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `omnicode/mod.rs` verify `tape` in O(1) without redundant nested leaf re-audits.               | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `tape_hub_flight_card` and `is_tape_auditor_ready`.                          | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Capsule Proof Sheet Synthesizer ([STD]) ]-------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `tape_hub_proof_sheet` & `0x07 -> 0x0002` Relay ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates all 3 `tape` leaf Proof Sheets once (`1x`) and synthesizes a 16-byte
 * [`TapeHubProofSheet`] releasing Wing-7C capsule baton `0x0002`.
 *
 * # Arguments
 * None (rolls up `tape_types_proof_sheet`, `tape_scan_proof_sheet`, and `tape_verify_proof_sheet`).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`TapeHubProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap rollup over all 3 leaves; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Packs `TAPE_CAPSULE_BATON_BIT` (`0x0002`) in high 16 bits strictly when valid and sound.
 * - Sets `escalation_code = 204` (`[E-OMNI-0204 | Tryte5 243/0xF3 Halt]`) on fault.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn tape_hub_proof_sheet() -> TapeHubProofSheet {                                                                 // | || [A.5] FN_PS     ||
    let s1: i8 = if TAPE_TYPES_SEALED == 1 && TAPE_SCAN_SEALED == 1                                                  // | || [A.5] PS_S1A    ||
        && TAPE_VERIFY_SEALED == 1 && TAPE_HUB_INTERFACE_REV == 5                                                    // | || [A.5] PS_S1B    ||
    { 1 } else { -2 };                                                                                               // | || [A.5] PS_S1E    ||
    let mut active: u32 = 0;                                                                                         // | || [A.5] PS_A0     ||
    if tape_types_proof_sheet().earned_baton != 0 { active |= TAPE_TYPES_BATON_BIT; }                                // | || [A.5] PS_A1     ||
    if tape_scan_proof_sheet().earned_baton != 0 { active |= TAPE_SCAN_BATON_BIT; }                                  // | || [A.5] PS_A2     ||
    if tape_verify_proof_sheet().earned_baton != 0 { active |= TAPE_VERIFY_BATON_BIT; }                              // | || [A.5] PS_A3     ||
    let s2: i8 = if active == TAPE_FULL_CHILD_MASK { 1 } else if active == 0 { -1 } else { 0 };                      // | || [A.5] PS_S2     ||
    let s3: i8 = if s1 == 1 {                                                                                        // | || [A.5] PS_S3A    ||
        eval_tape_hub_status(TAPE_HUB_INTERFACE_REV, active, TAPE_FULL_CHILD_MASK) as i8                             // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3E    ||
    let s4: i8 = if s1 == 1 && TAPE_HUB_SEALED == 1 { s3 } else { -2 };                                              // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let validity: i8 = if s1 == 1 && s2 >= 0 { 1 } else { -2 };                                                      // | || [A.5] PS_VAL    ||
    let soundness: i8 = if t4 >= 1 { 1 } else if t4 == 0 { 0 } else { -1 };                                          // | || [A.5] PS_SND    ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if s1 >= 0 { mask |= 0x0001; }                                                                                   // | || [A.5] PS_M1     ||
    if s2 >= 0 { mask |= 0x0002; }                                                                                   // | || [A.5] PS_M2     ||
    if s3 >= 0 { mask |= 0x0004; }                                                                                   // | || [A.5] PS_M3     ||
    if s4 >= 0 { mask |= 0x0008; }                                                                                   // | || [A.5] PS_M4     ||
    let esc: u16 = if t4 < 0 { 204 } else { 0 };                                                                     // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 1 {                                                                   // | || [A.5] PS_E0     ||
        (TAPE_CAPSULE_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                           // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    TapeHubProofSheet {                                                                                              // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RETE   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms all three `.tape` pieces stand verified together before reporting ready.      : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Rolls 3 leaf Proof Sheets once (`1x`) into Wing-7C capsule baton `0x0002`.       : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Wing-7C `rust_audit.mod_hub` certifying `0x07 -> 0x0002`.     : || [A.6] ENGINE    ||
// ||   : @audit_contract class=rust_audit.mod_hub | domain=toolchain | verify=true | validate=true                     : || [A.6] CONTR_1   ||
// ||   : @audit_contract+ four_sections=true | proof_sheet=true | dar_table=true | no_leak=true | audience=tri         : || [A.6] CONTR_2   ||
// ||   : @audit_contract+ schema_tier=standard | subsections=5 | groups=5                                              : || [A.6] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] Play | [C.2] Project | [C.3] Record | [C.4] Commit | [C.5] Witness & 3rd Key     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.mod_hub | AUDIT --> CLOSING) | Z=0 T4 OUTPUT PORT ]------------------+ || [MIN/REQ] C.0   ||
// || | - [C.1] [PLAY]    : `TAPE_HUB_SEALED = 1`, `is_tape_auditor_ready()` & `tape_auditor_status()`.                 | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] : Double-Rail CPI-SI projector (`project_tape_hub_rail`) & Tryte5 trunk mapper.               | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  : 1x `tape_hub_flight_card()` packing Block 4 A.5 Proof Sheet into 12B stack POD.             | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  : Pure `const fn` `can_commit_tape_hub` & `commit_tape_hub_baton` (`0x0002`).                 | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] : Tri-Audience WHY, 4 witness states, `@closing_contract` & `@scripture_third_key`.           | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] Capsule Readiness Seal & Health Handshake | Z=0 PLAY ]------------------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Publishes `TAPE_HUB_SEALED = 1`, `is_tape_auditor_ready()` & `tape_auditor_status()`.               | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Lets `omnicode/mod.rs` verify `tape` capsule readiness in O(1) before assembling Wing `0x0200`.     | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `tape_hub_proof_sheet().earned_baton != 0`.                                               | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `TAPE_HUB_SEALED`, `is_tape_auditor_ready` & `tape_auditor_status` ([MIN/REQ]) ]------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: Capsule `0x0002` Seal & Readiness Handshake ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * Compile-time seal pin attesting Wing-7C `omnicode::tape` hub Option A `5/5 +1:STANDARD`.
 *
 * # Value & Invariants
 * Fixed to `1u8`; checked statically by `omnicode/mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0204 | Tryte5 243/0xF3 Halt]`: Unset seal halts Wing-7C hub compilation.
 */                                                                                                                  // | || [C.1] DOC_SL    ||
pub const TAPE_HUB_SEALED: u8 = 1;                                                                                 // ==| || [SEAL] HUB=1    ||
/**
 * Returns `true` when the `omnicode::tape` capsule synthesizes a valid Wing-7C baton (`0x0002`).
 *
 * # Arguments
 * None (evaluates [`tape_hub_proof_sheet`] once).
 *
 * # Returns
 * `true` on clean `+1:PROCEED` capsule rollup, else `false`.
 *
 * # Panics & Invariants
 * Pure read-only readiness probe; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0204 | Tryte5 243/0xF3 Halt]`: Returns `false` if any child leaf fails.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_tape_auditor_ready() -> bool {                                                                             // | || [C.1] FN_RDY    ||
    tape_hub_proof_sheet().earned_baton != 0                                                                       // ==| || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for Track 7 `.tape` auditor health checks.
 *
 * # Arguments
 * None (delegates directly to [`is_tape_auditor_ready`]).
 *
 * # Returns
 * `"READY"` when all 3 `.tape` leaves clear cleanly, else `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * Never panics.
 *
 * # Diagnostic & DAR Codes
 * Returns `"UNAVAILABLE"` whenever `[E-OMNI-0204]` holds the capsule closed.
 */                                                                                                                  // | || [C.1] DOC_ST    ||
#[must_use]                                                                                                          // | || [C.1] MU_ST     ||
pub fn tape_auditor_status() -> &'static str {                                                                       // | || [C.1] FN_ST     ||
    if is_tape_auditor_ready() { "READY" } else { "UNAVAILABLE" }                                                  // ==| || [C.1] ST_RET    ||
}                                                                                                                    // | || [C.1] FN_STE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail CPI-SI & Tryte5 Trunk Projectors | Z=0 PROJECT ]---------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `TapeHubFlightCard` into Double-Rail CPI-SI string & `Tryte5Trunk` sentinel.               | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps safe-stop quad-state diagnostics uniform across Wing-7C capsule hubs.                         | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` match over `(macro_cpi, micro_si)`.                                                 | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: `project_tape_hub_rail` & `project_tape_hub_trunk` ([STD]) ]--------------------------------------- | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: Double-Rail String & Tryte5 Trunk Mapping ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects a [`TapeHubFlightCard`] onto its Double-Rail CPI-SI status string.
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`TapeHubFlightCard`] to project.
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
pub const fn project_tape_hub_rail(card: &TapeHubFlightCard) -> &'static str {                                       // | || [C.2] FN_PR     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] PR_M0     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] PR_P1     ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] PR_0      ||
        (1, -1) => "CLEAR:ROLLBACK",                                                                                 // | || [C.2] PR_N1     ||
        _ => "HALT:HALT",                                                                                            // | || [C.2] PR_HL     ||
    }                                                                                                              // ==| || [C.2] PR_END    ||
}                                                                                                                    // | || [C.2] FN_PRE    ||
/**
 * Maps a [`TapeHubFlightCard`] onto its Tryte5 sentinel trunk (`Proceed/Await/Rollback/Halt`).
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`TapeHubFlightCard`] to classify.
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
pub const fn project_tape_hub_trunk(card: &TapeHubFlightCard) -> crate::error::Tryte5Trunk {                         // | || [C.2] FN_PT     ||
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
// || +---[ C.3: [RECORD] Stack-Only 12-Byte Hub Flight Card Synthesizer | Z=0 RECORD ]---------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Synthesizes 12B `TapeHubFlightCard` consuming Block 4 A.5 `tape_hub_proof_sheet` once (`1x`).       | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Binds hub telemetry directly to Block 4 A.5 rollup proof without repeating leaf audits.             | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reads `ps.validity`, `ps.t4_verdict` & `tape_active_leaf_mask()` into C-ABI fields.                 | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: `tape_hub_flight_card` Proof-Bound Constructor ([MIN/REQ]) ]--------------------------------------- | || [C.3.1] CARD    ||
// || | - - [ Group C.3.1.a: `tape_hub_flight_card` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Synthesizes a 12-byte [`TapeHubFlightCard`] bound directly to Block 4 A.5 Proof Sheet truth.
 *
 * # Arguments
 * None (consumes [`tape_hub_proof_sheet`] once).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`TapeHubFlightCard`] capturing observed vs required leaf masks.
 *
 * # Panics & Invariants
 * Stack-only zero-heap constructor; never panics.
 *
 * # Diagnostic & DAR Codes
 * Sets `macro_cpi = -2` whenever Proof Sheet validity fails (`E-OMNI-0204`).
 */                                                                                                                  // | || [C.3] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.3] MU_FC     ||
pub fn tape_hub_flight_card() -> TapeHubFlightCard {                                                                 // | || [C.3] FN_FC     ||
    let ps = tape_hub_proof_sheet();                                                                                 // | || [C.3] FC_PS     ||
    let active = if ps.earned_baton != 0 { TAPE_FULL_CHILD_MASK } else { tape_active_leaf_mask() };                  // | || [C.3] FC_AC     ||
    let macro_cpi: i8 = if ps.validity > 0 { 1 } else { -2 };                                                        // | || [C.3] FC_MC     ||
    TapeHubFlightCard {                                                                                              // | || [C.3] FC_R0     ||
        active_mask: active, expected_mask: TAPE_FULL_CHILD_MASK,                                                    // | || [C.3] FC_R1     ||
        macro_cpi, micro_si: ps.t4_verdict, leaf_count: 3, reserved: 0,                                              // | || [C.3] FC_R2     ||
    }                                                                                                              // ==| || [C.3] FC_RE     ||
}                                                                                                                    // | || [C.3] FN_FCE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Capsule Commit Law Gate (`0x0002`) | Z=0 COMMIT ]--------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Verifies Commit Law via `can_commit_tape_hub` & releases Wing-7C baton `0x0002`.                    | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses partial or forged cards fail-closed before `omnicode/mod.rs` accepts `0x0002`.              | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` guard checking full `0x07` mask, `macro_cpi == 1` & `micro_si == 1`.                | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: `can_commit_tape_hub` & `commit_tape_hub_baton` ([MIN/REQ]) ]-------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: Atomic `0x0002` Capsule Commit Gate ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Returns `true` iff `card` satisfies Commit Law for Wing-7C `omnicode::tape` (`0x0002`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`TapeHubFlightCard`].
 *
 * # Returns
 * `true` when `expected_mask == 0x07`, `(active_mask & 0x07) == 0x07`, `macro_cpi == 1`, and
 * `micro_si == 1`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Prevents `[E-OMNI-0204]` partial/degraded capsules from committing `0x0002`.
 */                                                                                                                  // | || [C.4] DOC_CC    ||
#[must_use]                                                                                                          // | || [C.4] MU_CC     ||
pub const fn can_commit_tape_hub(card: &TapeHubFlightCard) -> bool {                                                 // | || [C.4] FN_CC     ||
    card.expected_mask == TAPE_FULL_CHILD_MASK                                                                       // | || [C.4] CC_1      ||
        && (card.active_mask & TAPE_FULL_CHILD_MASK) == TAPE_FULL_CHILD_MASK                                         // | || [C.4] CC_2      ||
        && card.macro_cpi == 1                                                                                       // | || [C.4] CC_3      ||
        && card.micro_si == 1                                                                                      // ==| || [C.4] CC_4      ||
}                                                                                                                    // | || [C.4] FN_CCE    ||
/**
 * Atomically verifies [`can_commit_tape_hub`] before releasing Wing-7C capsule baton `0x0002`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`TapeHubFlightCard`] seeking baton commit.
 *
 * # Returns
 * `Ok(TAPE_CAPSULE_BATON_BIT)` (`0x0002`) on clean Commit Law pass.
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
pub const fn commit_tape_hub_baton(card: &TapeHubFlightCard) -> Result<u32, &'static str> {                          // | || [C.4] FN_CMT    ||
    if can_commit_tape_hub(card) { Ok(TAPE_CAPSULE_BATON_BIT) } else { Err("E-OMNI-0204") }                        // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms the native `.tape` 5-stage ribbon inspector stands ready for Track 7 use.     : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `TAPE_HUB_SEALED`, readiness helpers & atomic `0x0002` commit gate.    : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Wing-7C hub closing port bridging `0x07 -> 0x0002` cleanly.   : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.mod_hub | archetype=split_orchestrator | t4_state=+1:PROCEED             : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4 | double_rail=true | proof_bound=true | commit_mode=pass_on | no_leak=true  : || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ witness_states=4 | audience=tri | schema_tier=standard | third_key=true                    : || [C.5] CONTR_3   ||
// ||   : @closing_contract+ subsections=4 | groups=4                                                                   : || [C.5] CONTR_4   ||
// ||   : - witness_proceed  (+1:PROCEED)  : `omnicode::tape` verified Sound; committing Wing-7C baton `0x0002`.        : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Capsule rests calmly at equilibrium awaiting partial leaf recovery.        : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk `Closing <-- Audit` localizes failing `.tape` leaf.           : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : ABI drift or `[E-OMNI-0204]` fault locks `0x0002` promotion closed.        : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Exodus 11:1 (open:WEB) [C7.106[0-++0]]                                                   : || [C.5] 3RD_KEY   ||
// ||   :   "Yahweh said to Moses, "Yet one plague more will I bring on Pharaoh, and on Egypt; afterwards he will let   : || [C.5] 3RD_TXT   ||
// ||   :    you go. When he lets you go, he will surely thrust you out altogether."                                    : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
