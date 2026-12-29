// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7C Omni-Tape Bridge Capsule Hub    | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/languages/omnicode/omni_tape/mod.rs                             | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.omni_tape                                           | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.omnicode.omni_tape                                 | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7C (`0x0004`) - `.omni`/`.tape` Bridge Capsule Hub (`0x07` -> Wing-7C Bit `0x0004`) | || [M.2] LAYER     ||
// || | @archetype     rust_mod_hub | split_orchestrator | std_only | zero_deps | zero_unsafe | tier_1_working          | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_mod_hub ] | Option A 143+1 LF = 144 B | Rust 2024                          | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-21                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-27                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Hub Seams ([MIN/REQ]) ]------------------------------------- | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck` Wing 7C `.omni`/`.tape` Bridge Capsule)       | || [M.4] SYSTEM    ||
// || | @role          Orchestrate `.omni`/`.tape` Bridge `types`, `scan` & `verify` (`0x07`) Into Wing-7C Bit `0x0004` | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7C Bridge Capsule Hub)                       | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(1) 3-leaf baton rollup (`0x01|0x02|0x04 == 0x07`) -> Wing-7C Bit `0x0004`                      | || [M.5] SCALE     ||
// || | @format        rust_vault_mod_hub                                                                               | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x01 (types) | IDEAL=0x07 (3 leaves) | MAX=0x0004 OmniCode Bit 2            | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.mod_hub schema_tier:standard                                | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: omnicode/mod.rs | below: omni, tape, Rungs 1..6 (`0x007F`) | children: types, scan, ver  | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Preserves 100% of public `audit_omni_tape_*` APIs by cleanly delegating to `omni` and `tape`. | || [M.6] INVAR 2   ||
// || |                3. Capsule bit `0x0004` commits strictly when all 3 child leaves (`0x07`) pass proof gates.      | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 2 Kings 15:26                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "And the rest of the acts of Pekahiah, and all that he did, behold, they are written in the book of the     : || [Z:-1] KJV_TXT  ||
// ||   :    chronicles of the kings of Israel."                                                                        : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web 2 Kings 15:31                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "Now the rest of the acts of Pekah, and all that he did, behold, they are written in the book of the        : || [Z:-1] WEB_TXT  ||
// ||   :    chronicles of the kings of Israel."                                                                        : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C40.231[++0+-]] (2 Kings 15:26) | [C40.236[+++-+]] (2 Kings 15:31) dual-witness coordinates   : || [Z:-1] ANCHOR   ||
// ||   : @principle     A clean delegating bridge preserves Rung-8/9 callers while letting `.omni` and `.tape` thrive  : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:c530bf678bb26c3967f5589b:c63edea169659eca9005b9397d11dfc12cccd16944d273b7      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Keeps the single combined `.omni`/`.tape` entry point working cleanly for both       : || [M.8] HUMAN     ||
// ||   :     assembly objects and prose ribbons while routing each format to its dedicated inspector capsule.          : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Mounts `types`, `scan`, and `verify`, re-exporting `OMNI_TAPE_AUDITOR_ID`,     : || [M.8] INTERMED  ||
// ||   :     `audit_omni_tape_file*`, `audit_omni_tape_content*`, `audit_omni_tape_pair*`, and `omni_tape_self_*`.     : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-heap Wing-7C `rust_mod_hub` interlocking downward on `omni`,     : || [M.8] ENGINE    ||
// ||   :     `tape`, and Rungs `1..6` (`0x007F`), rolling `0x07` into OmniCode Wing Bit `0x0004`.                      : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.mod_hub | modules=10 | tags=24 | seal=V2 | no_leak=true            : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, `.omni`/`.tape` bridge hub contract, and ALGO-02 V2 witness locked; yielding Hemisphere X.          : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | `.omni`/`.tape` Bridge Hub         | [Z:+1] OPEN   || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Module Doc | [O.2] Leaves & Re-Exports | [O.3] Pins | [O.4] PODs | [O.5..6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index (class=rust_opening.mod_hub | O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------+ || [MIN/REQ] O.0   ||
// || | - [O.1] Module Doc  : Inner `/*! ... */` documentation for Wing-7C `omnicode::omni_tape` bridge hub.            | || [O.0] ITEM_1    ||
// || | - [O.2] Submodules  : Mounts `types`, `scan`, `verify` (`0x07`) & re-exports all legacy `omni_tape` APIs.       | || [O.0] ITEM_2    ||
// || | - [O.3] Pins        : Rev 5, full child mask `0x07`, Wing-7C baton `0x0004`, and `OMNI_TAPE_HUB_MODULE_ID`.     | || [O.0] ITEM_3    ||
// || | - [O.4] Proof PODs  : Fixed 12-byte `OmniTapeHubFlightCard` and 16-byte `OmniTapeHubProofSheet` C-ABI PODs.     | || [O.0] ITEM_4    ||
// || | - [O.5..6] Posture  : Tri-Audience mental model and `@intake_posture` gate into Block 3.                        | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module-Level Rustdoc Header | Z=0 DOCS ]---------------------------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Documents Wing-7C `omnicode::omni_tape` delegating bridge hub rolling `0x07` -> `0x0004`.           | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps all legacy `omni_tape` callers intact while delegating to native `omni` and `tape` capsules.  | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Inner `/*! ... */` module rustdoc verified cleanly under `cargo doc -D warnings`.                   | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Inner Module Documentation ([MIN/REQ]) ]----------------------------------------------------------- | || [O.1.1] DOC     ||
// || | - - [ Group O.1.1.a: `omnicode::omni_tape` Hub Rustdoc ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Wing-7C delegating bridge hub for native `.omni` and `.tape` verification
 * (`auditors::languages::omnicode::omni_tape`).
 *
 * # Purpose
 * Mounts the three downward bridge leaves (`types`, `scan`, `verify`), re-exports 100% of the
 * legacy public API (`TAPE_SPINE_KEYWORDS`, `OMNI_TAPE_AUDITOR_ID`, `audit_omni_tape_content*`,
 * `omni_tape_self_audit`, `is_omni_tape_auditor_ready`, `omni_tape_auditor_status`), and rolls
 * leaf Proof Sheets (`0x07`) into Wing-7C capsule baton `0x0004`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0301..0304]`: Bridge unknown-ext, delegate fault, companion pair drift & self-audit.
 */                                                                                                                  // | || [O.1] MOD_DOCE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward Submodule Mounts & Public Re-Exports | Z=0 SUBMODULES ]---------------------------------------+ || [O.2] SUBMODS   ||
// || | DOC: WHAT - Mounts `types`, `scan`, `verify` & re-exports `TAPE_SPINE_KEYWORDS` plus bridge verify APIs.        | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves 100% of existing `omni_tape` caller imports with zero breaking changes.                   | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit `pub mod` mounts and named `pub use` statements (zero glob exports).                       | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Submodule Mounts & Flat Re-Exports ([MIN/REQ]) ]--------------------------------------------------- | || [O.2.1] MOUNTS  ||
// || | - - [ Group O.2.1.a: `types`, `scan`, `verify` Mounts & Legacy Re-Exports ] - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
/**
 * Leaf 1 (`0x01`): bridge route kinds, status enum, `OMNI_TAPE_AUDITOR_ID`, and proof PODs.
 */                                                                                                                  // | || [O.2] DOC_M1    ||
pub mod types;                                                                                                       // | || [O.2] MOD_TY    ||
/**
 * Leaf 2 (`0x02`): pure path/extension router and companion `.omni`/`.tape` stem matcher.
 */                                                                                                                  // | || [O.2] DOC_M2    ||
pub mod scan;                                                                                                        // | || [O.2] MOD_SC    ||
/**
 * Leaf 3 (`0x04`): delegating verifier routing `.omni` -> `omni` and `.tape` -> `tape`.
 */                                                                                                                  // | || [O.2] DOC_M3    ||
pub mod verify;                                                                                                      // | || [O.2] MOD_VF    ||
pub use crate::auditors::languages::omnicode::tape::TAPE_SPINE_KEYWORDS;                                             // | || [O.2] RE_SPN    ||
pub use scan::{                                                                                                      // | || [O.2] RE_SC0    ||
    OMNI_TAPE_SCAN_BATON_BIT, OMNI_TAPE_SCAN_MODULE_ID, OMNI_TAPE_SCAN_SEALED,                                       // | || [O.2] RE_SC1    ||
    classify_omni_tape_route, companion_stems_match, is_omni_tape_scan_ready,                                        // | || [O.2] RE_SC2    ||
    omni_tape_scan_proof_sheet,                                                                                      // | || [O.2] RE_SC3    ||
};                                                                                                                   // | || [O.2] RE_SCE    ||
pub use types::{                                                                                                     // | || [O.2] RE_TY0    ||
    DIAG_OMNI_BRIDGE_DELEGATE_FAIL, DIAG_OMNI_BRIDGE_EXT_UNKNOWN, DIAG_OMNI_BRIDGE_PAIR_DRIFT,                       // | || [O.2] RE_TY1    ||
    DIAG_OMNI_BRIDGE_SELF_AUDIT_HALT, OMNI_TAPE_AUDITOR_ID, OMNI_TAPE_CAPSULE_BATON_BIT,                             // | || [O.2] RE_TY2    ||
    OMNI_TAPE_TYPES_BATON_BIT, OMNI_TAPE_TYPES_MODULE_ID, OMNI_TAPE_TYPES_SEALED, OmniTapeKind,                      // | || [O.2] RE_TY3    ||
    OmniTapeLeafStatus, OmniTapeRouteOutcome, is_omni_tape_types_ready,                                              // | || [O.2] RE_TY4    ||
    omni_tape_types_proof_sheet,                                                                                     // | || [O.2] RE_TY5    ||
};                                                                                                                   // | || [O.2] RE_TYE    ||
pub use verify::{                                                                                                    // | || [O.2] RE_VF0    ||
    OMNI_TAPE_VERIFY_BATON_BIT, OMNI_TAPE_VERIFY_MODULE_ID, OMNI_TAPE_VERIFY_SEALED,                                 // | || [O.2] RE_VF1    ||
    audit_omni_tape_content, audit_omni_tape_content_strict, audit_omni_tape_content_with_rules,                     // | || [O.2] RE_VF2    ||
    audit_omni_tape_pair_stems, is_omni_tape_verify_ready, omni_tape_self_audit,                                     // | || [O.2] RE_VF3    ||
    omni_tape_verify_proof_sheet,                                                                                    // | || [O.2] RE_VF4    ||
};                                                                                                                   // | || [O.2] RE_VFE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Hub Revision, Masks & Identity Pins | Z=0 CONSTANTS ]----------------------------------------+ || [O.3] PINS      ||
// || | DOC: WHAT - Locks Rev 5, `OMNI_TAPE_FULL_CHILD_MASK = 0x07`, `OMNI_TAPE_HUB_MODULE_ID` & submodule IDs.         | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives `omnicode/mod.rs` exact 3-leaf rollup bounds (`0x07 -> 0x0004`).                              | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Static `pub const` pins verified compile-time in Block 4 `A.1`.                                     | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Hub Revision, Child Mask & Submodule Roster ([MIN/REQ]) ]------------------------------------------ | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Immutable `omni_tape` Hub Constants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Interface revision pin locked by the `omnicode::omni_tape` bridge hub (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed to `5u32`; verified at compile time in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0304 | Tryte5 243/0xF3 Halt]`: Revision drift halts capsule commit.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const OMNI_TAPE_HUB_INTERFACE_REV: u32 = 5;                                                                    // ==| || [PIN] REV=5     ||
/**
 * Required 3-leaf intra-capsule bitmask (`0x01 | 0x02 | 0x04 == 0x07`).
 *
 * # Value & Invariants
 * All three downward leaves (`types`, `scan`, `verify`) must clear before `0x0004` releases.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0304 | Tryte5 243/0xF3 Halt]`: Partial child mask refuses Wing-7C baton.
 */                                                                                                                  // | || [O.3] DOC_MSK   ||
pub const OMNI_TAPE_FULL_CHILD_MASK: u32 =                                                                           // | || [O.3] MSK_0     ||
    OMNI_TAPE_TYPES_BATON_BIT | OMNI_TAPE_SCAN_BATON_BIT | OMNI_TAPE_VERIFY_BATON_BIT;                             // ==| || [PIN] MASK=0x07 ||
/**
 * Canonical dot-separated hub module identifier matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Fixed string `"omnicode.track7.validator.omnicheck.auditors.languages.omnicode.omni_tape"`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0304 | Tryte5 243/0xF3 Halt]`: Verified non-empty in Block 4 `A.1`.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const OMNI_TAPE_HUB_MODULE_ID: &str =                                                                            // | || [O.3] MID_0     ||
    "omnicode.track7.validator.omnicheck.auditors.languages.omnicode.omni_tape";                                   // ==| || [PIN] MOD_ID    ||
/**
 * Ordered 3-leaf submodule identifier roster for `omnicode::omni_tape`.
 *
 * # Value & Invariants
 * Holds `[types, scan, verify]` in strict baton order (`0x01`, `0x02`, `0x04`); verified unique.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0304 | Tryte5 243/0xF3 Halt]`: Duplicate or empty ID fails hub self-audit.
 */                                                                                                                  // | || [O.3] DOC_RST   ||
pub const OMNI_TAPE_SUBMODULE_IDS: [&str; 3] = [                                                                     // | || [O.3] RST_0     ||
    OMNI_TAPE_TYPES_MODULE_ID, OMNI_TAPE_SCAN_MODULE_ID, OMNI_TAPE_VERIFY_MODULE_ID,                                 // | || [O.3] RST_1     ||
];                                                                                                                 // ==| || [PIN] SUBMODS   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: C-ABI Hub Flight Card & Proof Sheet PODs | Z=0 ONTOLOGY ]----------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Declares exact 12-byte `OmniTapeHubFlightCard` & 16-byte `OmniTapeHubProofSheet` PODs.              | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Gives `omnicode/mod.rs` O(1) bridge capsule rollup visibility (`0x07 -> 0x0004`).                   | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` zero-padding layouts verified statically in Block 4 `A.1`.                             | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: `OmniTapeHubFlightCard` & `OmniTapeHubProofSheet` ([STD]) ]---------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: 12B Hub Flight Card & 16B Hub Proof Sheet PODs ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for the `omnicode::omni_tape` hub.
 *
 * # Fields
 * - `active_mask`: Observed bitwise OR of ready child leaves (`0x07` full pass).
 * - `expected_mask`: Required child mask (`OMNI_TAPE_FULL_CHILD_MASK == 0x07`).
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `leaf_count` / `reserved`: Submodule leaf count (`3`) and zero tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0304 | Tryte5 243/0xF3 Halt]`: Returned when Commit Law refuses `0x0004`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct OmniTapeHubFlightCard {                                                                                   // | || [O.4] FC_DEF    ||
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
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD for the `omnicode::omni_tape` hub.
 *
 * # Fields
 * - `earned_baton`: Packed baton word (`OMNI_TAPE_CAPSULE_BATON_BIT == 0x0004` in high 16 bits).
 * - `criteria_mask` / `escalation_code`: 4-bit pass mask (`0x000F`) and DAR subcode (`0`/`304`).
 * - `sec1_verify..sec4_emerge`, `validity`, `soundness`, `t4_verdict`, `reserved`: T4 verdicts.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `16` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0304 | Tryte5 243/0xF3 Halt]`: Encodes `escalation_code = 304` on fault.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct OmniTapeHubProofSheet {                                                                                   // | || [O.4] PS_DEF    ||
    /**
     * Packed capsule baton word (`0x0004` in high 16 bits when valid and sound, else `0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Sec 1..Sec 4 (`0x000F` on full pass).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * DAR escalation subcode (`0` none, `304` halt).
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
// ||   : For Everyday Builders: Keeps the unified `omni_tape` inspector doorway working identically across upgrades.   : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Re-exports `TAPE_SPINE_KEYWORDS`, `audit_omni_tape_*` & rolls `0x07 -> 0x0004`.  : || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Wing-7C bridge hub (`0x07 -> 0x0004`) over `omni` & `tape`.   : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.mod_hub | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true   : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | `.omni`/`.tape` Bridge Mask & Hub Gate    | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] Active Leaf Mask | [B.2] Hub Status Evaluator | [B.3] Tri-Aud WHY & Contract    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Hub Map (class=rust_body.mod_hub | B.1..B.2 -> B.3 | BODY --> AUDIT) | Z=0 MAP ]------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Leaf Mask       : `omni_tape_active_leaf_mask` OR-ing ready `types|scan|verify` into `0x07`. | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Status Gate     : `eval_omni_tape_hub_status` pure `const fn` quad-state hub evaluator.      | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Tri-Aud WHY     : Zero-`#[test]` Body boundary + `@body_contract` handoff to Block 4.        | || [B.0] ITEM_3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Active 3-Leaf Readiness Mask Collector | Z=0 ROLLUP ]-----------------------------------------+ || [B.1] ROLLUP    ||
// || | DOC: WHAT - Queries `types`, `scan`, and `verify` readiness predicates into one 3-bit mask (`0x07`).            | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Makes bridge child readiness inspectable in O(1) before Wing-7C baton `0x0004` fires.               | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Bitwise OR of disjoint leaf baton constants (`0x01`, `0x02`, `0x04`).                               | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `omni_tape_active_leaf_mask` ([MIN/REQ]) ]--------------------------------------------------------- | || [B.1.1] MASK    ||
// || | - - [ Group B.1.1.a: `omni_tape_active_leaf_mask` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Computes the bitwise OR of ready downward leaves (`types | scan | verify`) inside `omni_tape`.
 *
 * # Arguments
 * None (queries each leaf's readiness predicate once).
 *
 * # Returns
 * `u32` bitmask where `OMNI_TAPE_FULL_CHILD_MASK` (`0x07`) signifies all three leaves are ready.
 *
 * # Panics & Invariants
 * Pure zero-allocation rollup; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0304 | Tryte5 243/0xF3 Halt]`: Any missing leaf bit holds `0x0004` back.
 */                                                                                                                  // | || [B.1] DOC_MSK   ||
#[must_use]                                                                                                          // | || [B.1] MU_MSK    ||
pub fn omni_tape_active_leaf_mask() -> u32 {                                                                         // | || [B.1] FN_MSK    ||
    let mut m: u32 = 0;                                                                                              // | || [B.1] MSK_0     ||
    if is_omni_tape_types_ready() { m |= OMNI_TAPE_TYPES_BATON_BIT; }                                                // | || [B.1] MSK_1     ||
    if is_omni_tape_scan_ready() { m |= OMNI_TAPE_SCAN_BATON_BIT; }                                                  // | || [B.1] MSK_2     ||
    if is_omni_tape_verify_ready() { m |= OMNI_TAPE_VERIFY_BATON_BIT; }                                              // | || [B.1] MSK_3     ||
    m                                                                                                              // ==| || [B.1] MSK_RET   ||
}                                                                                                                    // | || [B.1] FN_MSKE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Pure Quad-State Hub Status Evaluator | Z=0 GATE ]-------------------------------------------+ || [B.2] GATE      ||
// || | DOC: WHAT - Evaluates Rev 5, observed mask & expected mask into `OmniTapeLeafStatus`.                           | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces fail-closed `Halt` / `Rollback` / `Await` / `Proceed` rules on `omni_tape` hub rollups.    | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` checking lower leaf seals, `rev == 5`, `expected != 0`, and mask completeness.      | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `eval_omni_tape_hub_status` Pure Evaluator ([MIN/REQ]) ]------------------------------------------- | || [B.2.1] EVAL    ||
// || | - - [ Group B.2.1.a: `eval_omni_tape_hub_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Evaluates [`OmniTapeLeafStatus`] for the `omnicode::omni_tape` bridge hub from revision and
 * child leaf masks.
 *
 * # Arguments
 * - `rev`: Observed hub interface revision (expected `5`).
 * - `active_mask`: Observed bitwise OR of ready child leaves.
 * - `expected_mask`: Required child bitmask (normally `0x07`).
 *
 * # Returns
 * - [`OmniTapeLeafStatus::Halt`] (`-2`) if leaf seals drift, `rev != 5`, or `expected_mask == 0`.
 * - [`OmniTapeLeafStatus::Rollback`] (`-1`) if `active_mask == 0`.
 * - [`OmniTapeLeafStatus::Await`] (`0`) if `(active_mask & expected_mask) != expected_mask`.
 * - [`OmniTapeLeafStatus::Proceed`] (`+1`) when every expected leaf bit is active.
 *
 * # Panics & Invariants
 * Pure `const fn` with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0304 | Tryte5 243/0xF3 Halt]`: Returned on ABI drift or empty expected mask.
 */                                                                                                                  // | || [B.2] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.2] MU_EV     ||
pub const fn eval_omni_tape_hub_status(                                                                              // | || [B.2] FN_EV0    ||
    rev: u32, active_mask: u32, expected_mask: u32,                                                                  // | || [B.2] FN_EV1    ||
) -> OmniTapeLeafStatus {                                                                                            // | || [B.2] FN_EV     ||
    if OMNI_TAPE_TYPES_SEALED != 1 || OMNI_TAPE_SCAN_SEALED != 1 || OMNI_TAPE_VERIFY_SEALED != 1                     // | || [B.2] EV_C1A    ||
        || rev != OMNI_TAPE_HUB_INTERFACE_REV || expected_mask == 0                                                  // | || [B.2] EV_C1B    ||
    {                                                                                                                // | || [B.2] EV_C1C    ||
        OmniTapeLeafStatus::Halt                                                                                     // | || [B.2] EV_H      ||
    } else if active_mask == 0 {                                                                                     // | || [B.2] EV_C2     ||
        OmniTapeLeafStatus::Rollback                                                                                 // | || [B.2] EV_R      ||
    } else if (active_mask & expected_mask) != expected_mask {                                                       // | || [B.2] EV_C3     ||
        OmniTapeLeafStatus::Await                                                                                    // | || [B.2] EV_A      ||
    } else {                                                                                                         // | || [B.2] EV_C4     ||
        OmniTapeLeafStatus::Proceed                                                                                // ==| || [B.2] EV_P      ||
    }                                                                                                                // | || [B.2] EV_END    ||
}                                                                                                                    // | || [B.2] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||   + - [ B.3: Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - + || [B.3] CONTRACT  ||
// ||   : For Everyday Builders: Confirms all three bridge pieces are ready before releasing the Wing-7C relay baton.   : || [B.3] HUMAN     ||
// ||   : For Intermediate Developers: Collects `0x01|0x02|0x04` and grades bridge completeness via a pure `const fn`.  : || [B.3] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Pure `rust_body.mod_hub` Wing-7C bridge hub (`subsystems=2`).           : || [B.3] ENGINE    ||
// ||   : @body_contract class=rust_body.mod_hub | subsystems=2 | zero_deps=true | zero_unsafe=true | no_leak=true      : || [B.3] CONTR_1   ||
// ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=2                                : || [B.3] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.3] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | `omni_tape` Hub QA      | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Calipers | [A.2] Self-Audit | [A.3] Triad | [A.4] Tests | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX (class=rust_audit.mod_hub | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ATRIUM ]---------------+ || [MIN/REQ] A.0   ||
// || | - [A.1] [VERIFY]   Calipers    : Compile-time pins for 3 leaf seals, `0x07`, `0x0004` & 12B/16B POD ABI.        | || [A.0] STEP_1    ||
// || | - [A.2] [VALIDATE] Self-Audit  : `omni_tape_hub_self_audit` cascading 3 leaves + unique submodule ID scan.      | || [A.0] STEP_2    ||
// || | - [A.3] [TRIAD]    Triad Gate  : `omni_tape_hub_triad_gate` & O(1) `DAR_MAP` for `omnicode::omni_tape`.         | || [A.0] STEP_3    ||
// || | - [A.4] [UNIT]     Unit Suite  : Four-Section inline hub tests confirming `0x07 -> 0x0004` & legacy ID.         | || [A.0] STEP_4    ||
// || | - [A.5] [PROOF]    Proof Sheet : 1x executable `omni_tape_hub_proof_sheet` rolling 3 leaves into `0x0004`.      | || [A.0] STEP_5    ||
// || | - [A.6] [WHY]      Contract    : Tri-Audience WHY + `@audit_contract` sealing Block 4.                          | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 VERIFY ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 3 leaf seals, `OMNI_TAPE_FULL_CHILD_MASK == 0x07`, `0x0004` & 1B/12B/16B POD sizes.           | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Fails compilation immediately if any bridge leaf seal, mask, or POD layout drifts.                  | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Seven zero-cost `const _: () = assert!(...)` assertions verified before runtime.                    | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static 3-Leaf Seals, Masks & C-ABI Layout Assertions ([MIN/REQ]) ]--------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Seven Compile-Time `omni_tape` Hub Calipers ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(                                                                                               // | || [A.1] LWR_0     ||
    OMNI_TAPE_TYPES_SEALED == 1 && OMNI_TAPE_SCAN_SEALED == 1 && OMNI_TAPE_VERIFY_SEALED == 1,                       // | || [A.1] LWR_1     ||
);                                                                                                                 // ==| || [A.1] LWR_PIN   ||
const _: () = assert!(OMNI_TAPE_HUB_INTERFACE_REV == 5 && OMNI_TAPE_FULL_CHILD_MASK == 0x07);                      // ==| || [A.1] MSK_PIN   ||
const _: () = assert!(OMNI_TAPE_CAPSULE_BATON_BIT == 0x0004 && OMNI_TAPE_SUBMODULE_IDS.len() == 3);                // ==| || [A.1] BIT_PIN   ||
const _: () = assert!(!OMNI_TAPE_HUB_MODULE_ID.is_empty());                                                        // ==| || [A.1] ID_PIN    ||
const _: () = assert!(core::mem::size_of::<OmniTapeLeafStatus>() == 1);                                            // ==| || [A.1] ENM_PIN   ||
const _: () = assert!(core::mem::size_of::<OmniTapeHubFlightCard>() == 12);                                        // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<OmniTapeHubProofSheet>() == 16);                                        // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Cascading Hub Self-Audit) | Z=0 VALIDATE ]--------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Cascades `types`, `scan`, and `verify` self-audits and validates unique submodule identifiers.      | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees all 3 bridge leaves hold invariant truth before Wing-7C baton `0x0004` fires.            | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Calls `types`, `scan`, and `omni_tape_self_audit` after checking roster uniqueness.                 | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Cascading `omni_tape_hub_self_audit` ([MIN/REQ]) ]------------------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `omni_tape_hub_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Cascades non-destructive self-audits across `types`, `scan`, and `verify` and checks unique IDs.
 *
 * # Arguments
 * None (evaluates all 3 downward leaves and the 3-entry static submodule roster in memory).
 *
 * # Returns
 * `Ok(())` when every leaf self-audit passes and all 3 `OMNI_TAPE_SUBMODULE_IDS` are distinct.
 *
 * # Errors
 * Returns the first leaf `[E-OMNI-0304]` failure or roster uniqueness error.
 *
 * # Panics & Invariants
 * Pure in-memory validation; never panics or writes disk.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0304 | Tryte5 243/0xF3 Halt]`: Halts `0x0004` capsule release on any failure.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn omni_tape_hub_self_audit() -> Result<(), &'static str> {                                                      // | || [A.2] FN_SA     ||
    for (i, a) in OMNI_TAPE_SUBMODULE_IDS.iter().enumerate() {                                                       // | || [A.2] SA_R0     ||
        if a.is_empty() {                                                                                            // | || [A.2] SA_R1     ||
            return Err("[E-OMNI-0304] omni_tape hub roster contains empty submodule ID");                            // | || [A.2] SA_R2     ||
        }                                                                                                            // | || [A.2] SA_R3     ||
        for b in &OMNI_TAPE_SUBMODULE_IDS[(i + 1)..] {                                                               // | || [A.2] SA_R4     ||
            if a == b {                                                                                              // | || [A.2] SA_R5     ||
                return Err("[E-OMNI-0304] omni_tape hub roster contains duplicate submodule ID");                    // | || [A.2] SA_R6     ||
            }                                                                                                        // | || [A.2] SA_R7     ||
        }                                                                                                            // | || [A.2] SA_R8     ||
    }                                                                                                                // | || [A.2] SA_RE     ||
    types::omni_tape_types_self_audit()?;                                                                            // | || [A.2] SA_1      ||
    scan::omni_tape_scan_self_audit()?;                                                                              // | || [A.2] SA_2      ||
    omni_tape_self_audit()                                                                                         // ==| || [A.2] SA_3      ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Hub Triad Gate & Tryte5 DAR Ledger | Z=0 TRIAD ]------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `omni_tape_hub_triad_gate(expected)` and pins `DAR_MAP` for `omnicode::omni_tape`.             | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) when hub self-audit breaks before releasing Wing-7C `0x0004`.                 | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `omni_tape_hub_self_audit()` then `eval_omni_tape_hub_status(5, active, expected)`.           | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `omni_tape_hub_triad_gate` & O(1) DAR Fault Map ([STD]) ]------------------------------------------ | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `omni_tape_hub_triad_gate` & O(1) `DAR_MAP` ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// || | DAR_MAP  : A.1=O.3_0x07_12B@R20 | A.2=3_leaves_audit@R10 | A.3=triad_gate@R15 | A.4=hub_unit_suite@R5           | || [A.3] DAR_MAP   ||
/**
 * Runs the Wing-7C `omnicode::omni_tape` Signal Triad gate against `expected_mask`.
 *
 * # Arguments
 * - `expected_mask`: Required 3-leaf mask (normally `OMNI_TAPE_FULL_CHILD_MASK == 0x07`).
 *
 * # Returns
 * [`OmniTapeLeafStatus::Halt`] when self-audit fails or `expected_mask == 0`, else the quad-state
 * verdict from [`eval_omni_tape_hub_status`].
 *
 * # Panics & Invariants
 * Fails closed on any self-audit failure; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0304 | Tryte5 243/0xF3 Halt]`: Returned whenever hub audit or mask fails.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn omni_tape_hub_triad_gate(expected_mask: u32) -> OmniTapeLeafStatus {                                          // | || [A.3] FN_TG     ||
    if omni_tape_hub_self_audit().is_err() { return OmniTapeLeafStatus::Halt; }                                      // | || [A.3] TG_SA     ||
    eval_omni_tape_hub_status(                                                                                       // | || [A.3] TG_RET0   ||
        OMNI_TAPE_HUB_INTERFACE_REV, omni_tape_active_leaf_mask(), expected_mask,                                    // | || [A.3] TG_RET1   ||
    )                                                                                                              // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [UNIT] Section 4 - Four-Section Inline Hub Unit Tests | Z=0 UNIT_TESTS ]-------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Verifies flat re-exports, `0x07 -> 0x0004` baton commit, fault cards & legacy readiness API.        | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms all 3 bridge leaves converge cleanly and preserve legacy `OMNI_TAPE_AUDITOR_ID`.           | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]` with zero test leakage outside Block 4.                      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section `omni_tape` Hub Unit Suite ([STD]) ]-------------------------------------------------- | || [A.4.1] SUITE   ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    /**
     * Section 1 (`Always Pass`) inline test verifying re-exports, `0x07` mask & `0x0004` commit.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `omni_tape_active_leaf_mask() == 0x07` and Wing-7C baton `0x0004` commits cleanly.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` on capsule rollup drift.
     *
     * # Diagnostic & DAR Codes
     * Confirms clean `+1:PROCEED` `0x0004` baton handoff.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_omni_tape_hub_sec1_always_pass_reexports_and_baton() {                                                   // | || [A.4] T1_FN     ||
        assert_eq!(TAPE_SPINE_KEYWORDS.len(), 5);                                                                    // | || [A.4] T1_A0     ||
        assert_eq!(omni_tape_active_leaf_mask(), OMNI_TAPE_FULL_CHILD_MASK);                                         // | || [A.4] T1_A1     ||
        let card = omni_tape_hub_flight_card();                                                                      // | || [A.4] T1_FC     ||
        assert_eq!(commit_omni_tape_hub_baton(&card), Ok(OMNI_TAPE_CAPSULE_BATON_BIT));                              // | || [A.4] T1_A2     ||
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
     * Verifies `E-OMNI-0304` refusal on partial or forged cards.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_omni_tape_hub_sec2_never_fail_guards_and_fault_cards() {                                                 // | || [A.4] T2_FN     ||
        assert_eq!(eval_omni_tape_hub_status(0, 0x07, 0x07), OmniTapeLeafStatus::Halt);                              // | || [A.4] T2_A1     ||
        assert_eq!(eval_omni_tape_hub_status(5, 0, 0x07), OmniTapeLeafStatus::Rollback);                             // | || [A.4] T2_A2     ||
        assert_eq!(eval_omni_tape_hub_status(5, 0x03, 0x07), OmniTapeLeafStatus::Await);                             // | || [A.4] T2_A3     ||
        let bad = OmniTapeHubFlightCard {                                                                            // | || [A.4] T2_B0     ||
            active_mask: 0x03, expected_mask: 0x07, macro_cpi: 1, micro_si: 0,                                       // | || [A.4] T2_B1     ||
            leaf_count: 3, reserved: 0,                                                                              // | || [A.4] T2_B2     ||
        };                                                                                                           // | || [A.4] T2_BE     ||
        assert!(commit_omni_tape_hub_baton(&bad).is_err());                                                          // | || [A.4] T2_A4     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test verifying unique submodule IDs and hub self-audit.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when all 3 submodule IDs are distinct and `omni_tape_hub_self_audit()` returns `Ok(())`.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_ne!` on roster drift.
     *
     * # Diagnostic & DAR Codes
     * Confirms unique `OMNI_TAPE_SUBMODULE_IDS` with zero `[E-OMNI-0304]` faults.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_omni_tape_hub_sec3_invariants_unique_submodule_ids() {                                                   // | || [A.4] T3_FN     ||
        assert_ne!(OMNI_TAPE_SUBMODULE_IDS[0], OMNI_TAPE_SUBMODULE_IDS[1]);                                          // | || [A.4] T3_A1     ||
        assert_ne!(OMNI_TAPE_SUBMODULE_IDS[1], OMNI_TAPE_SUBMODULE_IDS[2]);                                          // | || [A.4] T3_A2     ||
        assert!(omni_tape_hub_self_audit().is_ok());                                                                 // | || [A.4] T3_A3     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying Proof Sheet, legacy ID, readiness & status.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `omni_tape_hub_proof_sheet` packs `0x0004`, readiness holds, and ID matches legacy.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on Proof Sheet or readiness drift.
     *
     * # Diagnostic & DAR Codes
     * Confirms `+1:PROCEED` `0x0004` capsule baton synthesis and legacy API identity.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_omni_tape_sec4_emergence_self_audit_and_readiness() {                                                    // | || [A.4] T4_FN     ||
        let ps = omni_tape_hub_proof_sheet();                                                                        // | || [A.4] T4_PS     ||
        assert!(omni_tape_self_audit().is_ok());                                                                     // | || [A.4] T4_SA     ||
        assert!(is_omni_tape_auditor_ready());                                                                       // | || [A.4] T4_RD     ||
        assert_eq!(omni_tape_auditor_status(), "READY");                                                             // | || [A.4] T4_ST     ||
        assert_eq!(OMNI_TAPE_AUDITOR_ID, "omnicode.track7.validator.omnicheck.auditors.omni_tape");                  // | || [A.4] T4_ID     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert_eq!(ps.earned_baton >> 16, OMNI_TAPE_CAPSULE_BATON_BIT);                                              // | || [A.4] T4_BT     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Capsule Proof Sheet Synthesizer (1x Rollup) | Z=0 PROOF SYNTHESIS ]-----------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `OmniTapeHubProofSheet` rolling `types|scan|verify` once (`1x`) -> `0x0004`.        | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `omnicode/mod.rs` verify `omni_tape` in O(1) without redundant nested leaf re-audits.          | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `omni_tape_hub_flight_card` and `is_omni_tape_auditor_ready`.                | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Capsule Proof Sheet Synthesizer ([STD]) ]-------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `omni_tape_hub_proof_sheet` & `0x07 -> 0x0004` Relay ] - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates all 3 `omni_tape` leaf Proof Sheets once (`1x`) and synthesizes a 16-byte
 * [`OmniTapeHubProofSheet`] releasing Wing-7C capsule baton `0x0004`.
 *
 * # Arguments
 * None (rolls up `omni_tape_types_proof_sheet`, `omni_tape_scan_proof_sheet`, and verify proof).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`OmniTapeHubProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap rollup over all 3 leaves; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Packs `OMNI_TAPE_CAPSULE_BATON_BIT` (`0x0004`) in high 16 bits strictly when valid and sound.
 * - Sets `escalation_code = 304` (`[E-OMNI-0304 | Tryte5 243/0xF3 Halt]`) on fault.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn omni_tape_hub_proof_sheet() -> OmniTapeHubProofSheet {                                                        // | || [A.5] FN_PS     ||
    let s1: i8 = if OMNI_TAPE_TYPES_SEALED == 1 && OMNI_TAPE_SCAN_SEALED == 1                                        // | || [A.5] PS_S1A    ||
        && OMNI_TAPE_VERIFY_SEALED == 1 && OMNI_TAPE_HUB_INTERFACE_REV == 5                                          // | || [A.5] PS_S1B    ||
    { 1 } else { -2 };                                                                                               // | || [A.5] PS_S1E    ||
    let mut active: u32 = 0;                                                                                         // | || [A.5] PS_A0     ||
    if omni_tape_types_proof_sheet().earned_baton != 0 { active |= OMNI_TAPE_TYPES_BATON_BIT; }                      // | || [A.5] PS_A1     ||
    if omni_tape_scan_proof_sheet().earned_baton != 0 { active |= OMNI_TAPE_SCAN_BATON_BIT; }                        // | || [A.5] PS_A2     ||
    if omni_tape_verify_proof_sheet().earned_baton != 0 {                                                            // | || [A.5] PS_A3A    ||
        active |= OMNI_TAPE_VERIFY_BATON_BIT;                                                                        // | || [A.5] PS_A3B    ||
    }                                                                                                                // | || [A.5] PS_A3E    ||
    let s2: i8 = if active == OMNI_TAPE_FULL_CHILD_MASK { 1 } else if active == 0 { -1 } else { 0 };                 // | || [A.5] PS_S2     ||
    let s3: i8 = if s1 == 1 {                                                                                        // | || [A.5] PS_S3A    ||
        eval_omni_tape_hub_status(                                                                                   // | || [A.5] PS_S3B    ||
            OMNI_TAPE_HUB_INTERFACE_REV, active, OMNI_TAPE_FULL_CHILD_MASK,                                          // | || [A.5] PS_S3C    ||
        ) as i8                                                                                                      // | || [A.5] PS_S3D    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3E    ||
    let s4: i8 = if s1 == 1 && OMNI_TAPE_HUB_SEALED == 1 { s3 } else { -2 };                                         // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let validity: i8 = if s1 == 1 && s2 >= 0 { 1 } else { -2 };                                                      // | || [A.5] PS_VAL    ||
    let soundness: i8 = if t4 >= 1 { 1 } else if t4 == 0 { 0 } else { -1 };                                          // | || [A.5] PS_SND    ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if s1 >= 0 { mask |= 0x0001; }                                                                                   // | || [A.5] PS_M1     ||
    if s2 >= 0 { mask |= 0x0002; }                                                                                   // | || [A.5] PS_M2     ||
    if s3 >= 0 { mask |= 0x0004; }                                                                                   // | || [A.5] PS_M3     ||
    if s4 >= 0 { mask |= 0x0008; }                                                                                   // | || [A.5] PS_M4     ||
    let esc: u16 = if t4 < 0 { 304 } else { 0 };                                                                     // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 1 {                                                                   // | || [A.5] PS_E0     ||
        (OMNI_TAPE_CAPSULE_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                      // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    OmniTapeHubProofSheet {                                                                                          // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RETE   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms the unified `omni_tape` bridge stands verified together before reporting ok.  : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Rolls 3 bridge leaf Proof Sheets once (`1x`) into Wing-7C baton `0x0004`.        : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Wing-7C `rust_audit.mod_hub` certifying `0x07 -> 0x0004`.     : || [A.6] ENGINE    ||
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
// || | - [C.1] [PLAY]    : `OMNI_TAPE_HUB_SEALED = 1`, `is_omni_tape_auditor_ready()` & `omni_tape_auditor_status()`.  | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] : Double-Rail CPI-SI projector (`project_omni_tape_hub_rail`) & Tryte5 trunk mapper.          | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  : 1x `omni_tape_hub_flight_card()` packing Block 4 A.5 Proof Sheet into 12B stack POD.        | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  : Pure `const fn` `can_commit_omni_tape_hub` & `commit_omni_tape_hub_baton` (`0x0004`).       | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] : Tri-Audience WHY, 4 witness states, `@closing_contract` & `@scripture_third_key`.           | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] Capsule Readiness Seal & Health Handshake | Z=0 PLAY ]------------------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Publishes `OMNI_TAPE_HUB_SEALED = 1`, `is_omni_tape_auditor_ready()` & `omni_tape_auditor_status()`.| || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Preserves exact legacy readiness API while rolling up all 3 bridge leaves into `0x0004`.            | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `omni_tape_hub_proof_sheet().earned_baton != 0`.                                          | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `OMNI_TAPE_HUB_SEALED`, `is_omni_tape_auditor_ready` & Status ([MIN/REQ]) ]------------------------ | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: Capsule `0x0004` Seal & Readiness Handshake ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * Compile-time seal pin attesting Wing-7C `omnicode::omni_tape` hub Option A `5/5 +1:STANDARD`.
 *
 * # Value & Invariants
 * Fixed to `1u8`; checked statically by `omnicode/mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0304 | Tryte5 243/0xF3 Halt]`: Unset seal halts Wing-7C hub compilation.
 */                                                                                                                  // | || [C.1] DOC_SL    ||
pub const OMNI_TAPE_HUB_SEALED: u8 = 1;                                                                            // ==| || [SEAL] HUB=1    ||
/**
 * Returns `true` when the `.omni`/`.tape` delegating bridge clears its 16B Hub Proof Sheet.
 *
 * # Arguments
 * None (evaluates [`omni_tape_hub_proof_sheet`] once).
 *
 * # Returns
 * `true` on clean `+1:PROCEED` bridge rollup (`0x0004`), else `false`.
 *
 * # Panics & Invariants
 * Pure read-only readiness probe; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0304 | Tryte5 243/0xF3 Halt]`: Returns `false` if any child leaf fails.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_omni_tape_auditor_ready() -> bool {                                                                        // | || [C.1] FN_RDY    ||
    omni_tape_hub_proof_sheet().earned_baton != 0                                                                  // ==| || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for Track 7 `.omni`/`.tape` auditor health checks.
 *
 * # Arguments
 * None (delegates directly to [`is_omni_tape_auditor_ready`]).
 *
 * # Returns
 * `"READY"` when all 3 bridge leaves clear cleanly, else `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * Never panics.
 *
 * # Diagnostic & DAR Codes
 * Returns `"UNAVAILABLE"` whenever `[E-OMNI-0304]` holds the capsule closed.
 */                                                                                                                  // | || [C.1] DOC_ST    ||
#[must_use]                                                                                                          // | || [C.1] MU_ST     ||
pub fn omni_tape_auditor_status() -> &'static str {                                                                  // | || [C.1] FN_ST     ||
    if is_omni_tape_auditor_ready() { "READY" } else { "UNAVAILABLE" }                                             // ==| || [C.1] ST_RET    ||
}                                                                                                                    // | || [C.1] FN_STE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail CPI-SI & Tryte5 Trunk Projectors | Z=0 PROJECT ]---------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `OmniTapeHubFlightCard` into Double-Rail string & `Tryte5Trunk` sentinel.                  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps safe-stop quad-state diagnostics uniform across Wing-7C capsule hubs.                         | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` match over `(macro_cpi, micro_si)`.                                                 | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: `project_omni_tape_hub_rail` & `project_omni_tape_hub_trunk` ([STD]) ]----------------------------- | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: Double-Rail String & Tryte5 Trunk Mapping ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects an [`OmniTapeHubFlightCard`] onto its Double-Rail CPI-SI status string.
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`OmniTapeHubFlightCard`] to project.
 *
 * # Returns
 * Static posture string (`"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"CLEAR:ROLLBACK"`, or `"HALT:HALT"`).
 *
 * # Panics & Invariants
 * Pure `const fn` with zero allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps `[E-OMNI-0304]` halts strictly onto `"HALT:HALT"`.
 */                                                                                                                  // | || [C.2] DOC_PR    ||
#[must_use]                                                                                                          // | || [C.2] MU_PR     ||
pub const fn project_omni_tape_hub_rail(card: &OmniTapeHubFlightCard) -> &'static str {                              // | || [C.2] FN_PR     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] PR_M0     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] PR_P1     ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] PR_0      ||
        (1, -1) => "CLEAR:ROLLBACK",                                                                                 // | || [C.2] PR_N1     ||
        _ => "HALT:HALT",                                                                                            // | || [C.2] PR_HL     ||
    }                                                                                                              // ==| || [C.2] PR_END    ||
}                                                                                                                    // | || [C.2] FN_PRE    ||
/**
 * Maps an [`OmniTapeHubFlightCard`] onto its Tryte5 sentinel trunk.
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`OmniTapeHubFlightCard`] to classify.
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
pub const fn project_omni_tape_hub_trunk(                                                                            // | || [C.2] FN_PT0    ||
    card: &OmniTapeHubFlightCard,                                                                                    // | || [C.2] FN_PT1    ||
) -> crate::error::Tryte5Trunk {                                                                                     // | || [C.2] FN_PT     ||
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
// || | DOC: WHAT - Synthesizes 12B `OmniTapeHubFlightCard` consuming Block 4 A.5 Proof Sheet once (`1x`).              | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Binds hub telemetry directly to Block 4 A.5 rollup proof without repeating leaf audits.             | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reads `ps.validity`, `ps.t4_verdict` & `omni_tape_active_leaf_mask()` into C-ABI fields.            | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: `omni_tape_hub_flight_card` Proof-Bound Constructor ([MIN/REQ]) ]---------------------------------- | || [C.3.1] CARD    ||
// || | - - [ Group C.3.1.a: `omni_tape_hub_flight_card` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/**
 * Synthesizes a 12-byte [`OmniTapeHubFlightCard`] bound directly to Block 4 A.5 Proof Sheet.
 *
 * # Arguments
 * None (consumes [`omni_tape_hub_proof_sheet`] once).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`OmniTapeHubFlightCard`] capturing observed vs required leaf masks.
 *
 * # Panics & Invariants
 * Stack-only zero-heap constructor; never panics.
 *
 * # Diagnostic & DAR Codes
 * Sets `macro_cpi = -2` whenever Proof Sheet validity fails (`E-OMNI-0304`).
 */                                                                                                                  // | || [C.3] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.3] MU_FC     ||
pub fn omni_tape_hub_flight_card() -> OmniTapeHubFlightCard {                                                        // | || [C.3] FN_FC     ||
    let ps = omni_tape_hub_proof_sheet();                                                                            // | || [C.3] FC_PS     ||
    let active = if ps.earned_baton != 0 {                                                                           // | || [C.3] FC_AC0    ||
        OMNI_TAPE_FULL_CHILD_MASK                                                                                    // | || [C.3] FC_AC1    ||
    } else {                                                                                                         // | || [C.3] FC_AC2    ||
        omni_tape_active_leaf_mask()                                                                                 // | || [C.3] FC_AC3    ||
    };                                                                                                               // | || [C.3] FC_ACE    ||
    let macro_cpi: i8 = if ps.validity > 0 { 1 } else { -2 };                                                        // | || [C.3] FC_MC     ||
    OmniTapeHubFlightCard {                                                                                          // | || [C.3] FC_R0     ||
        active_mask: active, expected_mask: OMNI_TAPE_FULL_CHILD_MASK,                                               // | || [C.3] FC_R1     ||
        macro_cpi, micro_si: ps.t4_verdict, leaf_count: 3, reserved: 0,                                              // | || [C.3] FC_R2     ||
    }                                                                                                              // ==| || [C.3] FC_RE     ||
}                                                                                                                    // | || [C.3] FN_FCE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Capsule Commit Law Gate (`0x0004`) | Z=0 COMMIT ]--------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Verifies Commit Law via `can_commit_omni_tape_hub` & releases Wing-7C baton `0x0004`.               | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses partial or forged cards fail-closed before `omnicode/mod.rs` accepts `0x0004`.              | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` guard checking full `0x07` mask, `macro_cpi == 1` & `micro_si == 1`.                | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: `can_commit_omni_tape_hub` & `commit_omni_tape_hub_baton` ([MIN/REQ]) ]---------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: Atomic `0x0004` Capsule Commit Gate ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Returns `true` iff `card` satisfies Commit Law for Wing-7C `omnicode::omni_tape` (`0x0004`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`OmniTapeHubFlightCard`].
 *
 * # Returns
 * `true` when `expected_mask == 0x07`, `(active_mask & 0x07) == 0x07`, `macro_cpi == 1`, and
 * `micro_si == 1`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Prevents `[E-OMNI-0304]` partial/degraded capsules from committing `0x0004`.
 */                                                                                                                  // | || [C.4] DOC_CC    ||
#[must_use]                                                                                                          // | || [C.4] MU_CC     ||
pub const fn can_commit_omni_tape_hub(card: &OmniTapeHubFlightCard) -> bool {                                        // | || [C.4] FN_CC     ||
    card.expected_mask == OMNI_TAPE_FULL_CHILD_MASK                                                                  // | || [C.4] CC_1      ||
        && (card.active_mask & OMNI_TAPE_FULL_CHILD_MASK) == OMNI_TAPE_FULL_CHILD_MASK                               // | || [C.4] CC_2      ||
        && card.macro_cpi == 1                                                                                       // | || [C.4] CC_3      ||
        && card.micro_si == 1                                                                                      // ==| || [C.4] CC_4      ||
}                                                                                                                    // | || [C.4] FN_CCE    ||
/**
 * Atomically verifies [`can_commit_omni_tape_hub`] before releasing Wing-7C capsule baton `0x0004`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`OmniTapeHubFlightCard`] seeking baton commit.
 *
 * # Returns
 * `Ok(OMNI_TAPE_CAPSULE_BATON_BIT)` (`0x0004`) on clean Commit Law pass.
 *
 * # Errors
 * Returns `Err("E-OMNI-0304")` whenever Commit Law refuses release.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0304 | Tryte5 243/0xF3 Halt]`: Returned on Commit Law refusal.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_omni_tape_hub_baton(                                                                             // | || [C.4] FN_CMT0   ||
    card: &OmniTapeHubFlightCard,                                                                                    // | || [C.4] FN_CMT1   ||
) -> Result<u32, &'static str> {                                                                                     // | || [C.4] FN_CMT    ||
    if can_commit_omni_tape_hub(card) {                                                                              // | || [C.4] CMT_OK    ||
        Ok(OMNI_TAPE_CAPSULE_BATON_BIT)                                                                              // | || [C.4] CMT_Y     ||
    } else { Err("E-OMNI-0304") }                                                                                  // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms the unified `.omni`/`.tape` bridge stands ready with zero breaking changes.   : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `OMNI_TAPE_HUB_SEALED`, legacy helpers & atomic `0x0004` commit gate.  : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Wing-7C hub closing port bridging `0x07 -> 0x0004` cleanly.   : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.mod_hub | archetype=split_orchestrator | t4_state=+1:PROCEED             : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4 | double_rail=true | proof_bound=true | commit_mode=pass_on | no_leak=true  : || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ witness_states=4 | audience=tri | schema_tier=standard | third_key=true                    : || [C.5] CONTR_3   ||
// ||   : @closing_contract+ subsections=4 | groups=4                                                                   : || [C.5] CONTR_4   ||
// ||   : - witness_proceed  (+1:PROCEED)  : `omnicode::omni_tape` verified Sound; committing Wing-7C baton `0x0004`.   : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Bridge rests calmly at equilibrium awaiting partial leaf recovery.         : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk `Closing <-- Audit` localizes failing bridge leaf.            : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : ABI drift or `[E-OMNI-0304]` fault locks `0x0004` promotion closed.        : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Psalms 124:2 (open:WEB) [C66.70[-+0+0]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "if it had not been Yahweh who was on our side, when men rose up against us;"                               : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
