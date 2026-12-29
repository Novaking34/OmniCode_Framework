// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7B TOML Auditor Verify Leaf        | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/languages/traditional/toml/verify.rs                            | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.languages.traditional.toml.verify                   | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.traditional.toml                                   | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7B (`0x0008`) - TOML Manifest Policy Verifier, DAR Emitter & Block-Unit (`0x04`)    | || [M.2] LAYER     ||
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
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck` Wing 7B TOML Capsule)                         | || [M.4] SYSTEM    ||
// || | @role          Enforce TOML Tables, Zero-Dep Cargo Policy, Block 4/5 Contracts & Emit `DIAG_LANG_TOML_*`        | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7B TOML Verify Leaf)                         | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) whole-file, block-unit & directory-bundle TOML audit + `toml_self_audit()` gate             | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x04 (verify) | IDEAL=WholeFile + BlockUnit | MAX=Track 0..7 Manifests      | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: toml/mod.rs | below: toml/types.rs + toml/scan.rs + Rungs 1..6 (`0x007F`)                | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Enforces empty `[dependencies]`/`[dev-dependencies]` and Cargo/Track Block 4/5 tables.        | || [M.6] INVAR 2   ||
// || |                3. Emits coded `DIAG_LANG_TOML_0401..0404` tickets while keeping classic manifests green.        | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 2 Corinthians 12:7                                                                             : || [Z:-1] KJV (0)  ||
// ||   :   "And lest I should be exalted above measure through the abundance of the revelations, there was given to    : || [Z:-1] KJV_TXT  ||
// ||   :    me a thorn in the flesh, the messenger of Satan to buffet me, lest I should be exalted above measure."     : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Ruth 3:17                                                                                      : || [Z:-1] WEB (+1) ||
// ||   :   "She said, These six [measures] of barley gave he me; for he said, \"Don't go empty to your                 : || [Z:-1] WEB_TXT  ||
// ||   :    mother-in-law.\""                                                                                          : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C119.112[00-00]] (2 Corinthians 12:7) | [C29.142[0+-+0]] (Ruth 3:17) dual-witness anchor      : || [Z:-1] ANCHOR   ||
// ||   : @principle     Every TOML manifest is verified full in its required tables yet humbly free of foreign crates  : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:11036dd29b515f644672fbad:4f3f267840126124c51d2c5c3e1c97a0afc54cc3e1b958de      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Verifies `Cargo.toml`, `track.toml`, and workspace data tables so missing brackets,  : || [M.8] HUMAN     ||
// ||   :     accidental dependencies, or incomplete audit tables are caught with plain repair guidance.                : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `audit_toml_content_with_rules`, `audit_toml_file_with_rules`,      : || [M.8] INTERMED  ||
// ||   :     `audit_toml_block_unit_with_rules`, and `toml_self_audit()` backed by `DIAG_LANG_TOML_0401..0404`.        : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Wing-7B TOML verify leaf (`0x04`) completing the 3-leaf capsule DAG   : || [M.8] ENGINE    ||
// ||   :     (`0x01|0x02|0x04 == 0x07`) strictly downward over Rungs `1..6` (`0x007F`).                                : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, TOML verifier contract, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.     : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | TOML Policy Verifier Intake       | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Doc | O.2 Firewall | O.3 Pins | O.4 PODs | O.5 Model | O.6 Gate                 || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & TOML Verify Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Wing-7B TOML verifier leaf (`0x04`) grading manifests, X-parity & 5-Block gates.  | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc      : Closed inner module rustdoc mapping TOML policy & DAR ticket rules.  | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Firewall   : Admits `toml::{types,scan}`, Rung 6 framework & Rung 3/4 core/rules. | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable Leaf Pins : Rev 5, leaf baton `0x04` & canonical `TOML_VERIFY_MODULE_ID`.        | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Leaf Flight & Proof : 12B `TomlVerifyFlightCard` & 16B `TomlVerifyProofSheet` PODs.        | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Multi-Line Rustdoc Header | Z=0 THRESHOLD ]-----------------------------------------------------+ || [O.1] CRATE_DOC ||
// || | DOC: WHAT - Documents Wing-7B TOML verifier leaf (`0x04`), manifest tables, X-parity & 5-Block dispatch.        | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Concentrates all `CheckReport` emissions and coded `DIAG_LANG_TOML_*` tickets into one clean leaf.  | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A inner module rustdoc before `// | ||` rail (`<= 96` cols, zero rail pollution).     | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: `toml::verify` Crate Module Docstring ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Wing-7B TOML verifier leaf (`0x04`) enforcing `[schema]`/`[track]`/`[package]` contract tables,
 * Static Hemisphere `X` parity, zero-dependency Cargo firewalls, and Rung 6 5-Block dispatch.
 *
 * # Architectural Role
 * Consumes `toml::types` (`0x01`) and `toml::scan` (`0x02`) downward, dispatching Rung 6
 * framework auditors (`metadata..closing`) and emitting structured `DIAG_LANG_TOML_*` tickets.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0401 | Tryte5 244/0xF4 Rollback]`: Malformed tables/braces, W^X shebang, schema keys.
 * - `[E-LANG-0402 | Tryte5 244/0xF4 Rollback]`: Forbidden Cargo deps, `python_allowed`, X-parity.
 * - `[W-LANG-0403 | Tryte5 245/0xF5 Await]`: Advisory class/subclass drift.
 * - `[E-LANG-0404 | Tryte5 243/0xF3 Halt]`: Self-audit failure (`toml_self_audit`).
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward Firewall Imports (`toml::{types,scan}` + Rungs 1..6) | Z=0 FIREWALL ]-------------------------+ || [O.2] IMPORTS   ||
// || | DOC: WHAT - Imports Rung 6 framework auditors, `core`, `rules`, `toml::scan`, and `toml::types`.                | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees acyclic downward verification with zero sibling language imports.                        | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Named imports locked by Block 4 `A.1` (`TOML_TYPES_SEALED == 1 && TOML_SCAN_SEALED == 1`).          | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Approved Downward Crate Imports ([MIN/REQ]) ]------------------------------------------------------ | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Downward `toml::{types,scan}` & Rung 6 Framework Imports ] - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PATH  ||
use crate::auditors::audit::audit_audit_scoped;                                                                      // | || [O.2] USE_AUD   ||
use crate::auditors::body::audit_body_scoped;                                                                        // | || [O.2] USE_BDY   ||
use crate::auditors::closing::audit_closing_scoped;                                                                  // | || [O.2] USE_CLS   ||
use crate::auditors::metadata::{ExtractedMetadata, MetadataFileKind, audit_metadata_scoped};                         // | || [O.2] USE_META  ||
use crate::auditors::opening::audit_opening_scoped;                                                                  // | || [O.2] USE_OPN   ||
use crate::core::{                                                                                                   // | || [O.2] USE_COR0  ||
    AuditScope, CheckReport, ScopeMode, T4Verdict, audit_common_hygiene_scoped, detect_audit_scope,                  // | || [O.2] USE_COR1  ||
};                                                                                                                   // | || [O.2] USE_CORE  ||
use crate::rules::RuleSet;                                                                                           // | || [O.2] USE_RULE  ||
use super::scan::{TOML_SCAN_SEALED, scan_toml_outcome};                                                              // | || [O.2] USE_SC    ||
use super::types::{                                                                                                  // | || [O.2] USE_TY0   ||
    DIAG_LANG_TOML_CARGO_POLICY, DIAG_LANG_TOML_SYNTAX_OR_KEY, TOML_TYPES_SEALED, TomlLeafStatus,                    // | || [O.2] USE_TY1   ||
    TomlManifestFlags, TomlScanFindingKind, Tryte5Trunk, semver_base_xyz,                                            // | || [O.2] USE_TY2   ||
};                                                                                                                 // ==| || [O.2] USE_TYE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Leaf Revision, Baton Bit & Identity Pins | Z=0 PINS ]----------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x04`, and canonical `TOML_VERIFY_MODULE_ID`.                              | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Certifies verifier leaf identity and baton bit for `toml/mod.rs` 3-leaf rollup (`0x07`).            | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Pinned statically in Block 4 `A.1` calipers alongside `TOML_TYPES_SEALED` and `TOML_SCAN_SEALED`.   | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Immutable Revision, Leaf Baton & Module Identity ([MIN/REQ]) ]------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Rev 5, Baton `0x04` & Module Identity Constants ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Interface revision pin locked to Rev 5 for Wing-7B `toml::verify`.
 *
 * # Value & Invariants
 * Fixed at `5`; checked by Block 3 status gate and Block 4 static calipers.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0404 | Tryte5 243/0xF3 Halt]`: Revision drift halts leaf baton commit.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const TOML_VERIFY_INTERFACE_REV: u32 = 5;                                                                      // ==| || [PIN] REV=5     ||
/**
 * Intra-capsule baton bit earned by `toml::verify` (`0x04`) within `0x07` TOML closure.
 *
 * # Value & Invariants
 * Bit `0x04` OR-combined with `toml::types` (`0x01`) and `toml::scan` (`0x02`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0404 | Tryte5 243/0xF3 Halt]`: Withheld whenever Proof Sheet validity drops.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const TOML_VERIFY_BATON_BIT: u32 = 0x04;                                                                       // ==| || [PIN] BIT=0x04  ||
/**
 * Canonical module identifier for the Wing-7B TOML verifier leaf.
 *
 * # Value & Invariants
 * Matches Block 1 `@id`; verified non-empty in Block 4 static calipers.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0404 | Tryte5 243/0xF3 Halt]`: Empty identifier fails hub roster audit.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const TOML_VERIFY_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.auditors.toml.verify";                // ==| || [PIN] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Leaf 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]-------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines zero-padding 12B `TomlVerifyFlightCard` and 16B `TomlVerifyProofSheet`.                     | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Gives `toml/mod.rs` O(1) stack-only proof of verifier health without heap allocation.               | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` layouts pinned strictly to `12` and `16` bytes in Block 4 `A.1`.                       | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Exact 12B Flight Card & 16B Proof Sheet Records ([STD]) ]------------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: 12B `TomlVerifyFlightCard` & 16B `TomlVerifyProofSheet` ] - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `toml::verify` leaf readiness.
 *
 * # Fields
 * - `baton_mask`: Earned leaf baton (`0x04` when ready, else `0x00`).
 * - `dar_code`: Escalation subcode (`0` clean, `404` halt).
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `leaf_index` / `reserved`: Leaf ordinal (`3`) and zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0404 | Tryte5 243/0xF3 Halt]`: Emitted on halt card projection.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct TomlVerifyFlightCard {                                                                                    // | || [O.4] FC_DEF    ||
    /**
     * Earned intra-capsule baton bitmask (`0x04` when ready, else `0x00`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub baton_mask: u32,                                                                                             // | || [POD] BATON     ||
    /**
     * DAR diagnostic subcode (`0` when clean, `404` on self-audit halt).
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
     * Leaf ordinal inside the TOML capsule (`3` for `verify`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub leaf_index: u8,                                                                                              // | || [POD] LEAF      ||
    /**
     * Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized in `toml::verify` Block 4.
 *
 * # Fields
 * - `earned_baton`: Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
 * - `criteria_mask`: 4-bit section pass mask (`0x000F` full pass).
 * - `escalation_code`: Zero when clean, else `404` (`E-LANG-0404`).
 * - `sec1_verify..sec4_emerge`: Section 1..4 verdicts (`+1/0/-1/-2`).
 * - `validity` / `soundness` / `t4_verdict` / `reserved`: Formal proof summary and zero pad.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `16` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0404 | Tryte5 243/0xF3 Halt]`: Non-zero `escalation_code = 404`.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct TomlVerifyProofSheet {                                                                                    // | || [O.4] PS_DEF    ||
    /**
     * Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Section 1..Section 4 (`0x000F` full pass).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else DAR escalation subcode `404` (`E-LANG-0404`).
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
     * Section 3 (`Invariants`) verifier triad verdict (`+1/0/-1/-2`).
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
// ||   : For Everyday Builders: Turns TOML manifest scans into clear pass/fail verdicts across Cargo, Track & schemas. : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Enforces `[schema]`/`[track]`/`[package]` tables, Static Hemisphere X parity,    : || [O.5] INTERMED  ||
// ||   :   and Rung 6 5-Block dispatch using coded `DIAG_LANG_TOML_*` DAR tickets (`0401..0404`).                      : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B `rust_opening.lib` (`0x04`) pinning 12B/16B PODs & downward     : || [O.5] ENGINE    ||
// ||   :   `TOML_TYPES_SEALED == 1 && TOML_SCAN_SEALED == 1` interlock inside Static Hemisphere X.                     : || [O.5] ENGINE+   ||
// ||   : @intake_posture class=rust_opening.lib | domain=toolchain | role=verify_leaf | zero_deps=true | no_leak=true  : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | TOML Policy Engine                       | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Chambers: [B.0] Index | [B.1] Table & X-Parity | [B.2] Scoped Audit | [B.3] Wrappers & Gate | [B.4] WHY     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: BODY INDEX (class=rust_body.lib | B.1..B.4 | OPENING --> BODY --> AUDIT) | Z=0 INDEX ]-----------------+ || [REQ] B.0 INDEX ||
// || | - [B.1] [Square]   Tables & Parity : `verify_manifest_tables_scoped`, `check_kv_parity`, `verify_x_hemisphere`. | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Scoped Verifier : `audit_toml_content_scoped` emitting coded `DIAG_LANG_TOML_*` & 5-Block.   | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Wrappers & Gate : `audit_toml_content_with_rules`, `audit_toml_content`, `eval_*_status`.    | || [B.0] ITEM_3    ||
// || | - [B.4] [WHY]      Body Contract   : Tri-Audience WHY & `@body_contract` handoff to Block 4.                    | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Manifest Table & Static Hemisphere X Parity Verifiers | Z=0 PARITY ]--------------------------+ || [B.1] PARITY    ||
// || | DOC: WHAT - Verifies `track.toml`, `Cargo.toml`, `[schema]` contracts, and Block-1 vs Block-2 X-parity.         | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees Block 1 metadata tags and active TOML tables never drift out of synchronization.         | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Emits coded `DIAG_LANG_TOML_SYNTAX_OR_KEY` (`0401`) and `DIAG_LANG_TOML_CARGO_POLICY` (`0402`).     | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Manifest Table, Key-Value Parity & X-Hemisphere Verifiers ([MIN/REQ]) ]---------------------------- | || [B.1.1] PAR_FNS ||
// || | - - [ Group B.1.1.a: Manifest, X-Parity & Cargo Firewall Helpers ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Enforces mandatory Block 2/4/5 contract tables on `track.toml`, `Cargo.toml`, and passive
 * `[schema]` data contracts while respecting block presence under [`AuditScope::BlockUnit`].
 *
 * # Arguments
 * - `path`: Target `.toml` path used to classify `track.toml` and `Cargo.toml`.
 * - `flags`: Extracted [`TomlManifestFlags`] produced by `toml::scan`.
 * - `rules`: Active [`RuleSet`] governing required schema keys, W^X tokens, and T4 states.
 * - `scope`: Detected [`AuditScope`] (`WholeFile` or `BlockUnit`).
 * - `report`: Mutable [`CheckReport`] receiving coded `DIAG_LANG_TOML_*` tickets.
 *
 * # Returns
 * `()` after recording any missing manifest tables or invalid `[schema]`/`[closing.seal]` fields.
 *
 * # Panics & Invariants
 * Never panics; skips checks belonging to blocks absent from a single-block template prefab.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0401 | Tryte5 244/0xF4 Rollback]`: Missing `[schema]` keys, W^X token, or T4 state.
 * - `[E-LANG-0402 | Tryte5 244/0xF4 Rollback]`: Missing `Cargo.toml` or `track.toml` tables.
 */                                                                                                                  // | || [B.1] DOC_VMT   ||
pub fn verify_manifest_tables_scoped(                                                                                // | || [B.1] FN_VMT    ||
    path: &Path, flags: &TomlManifestFlags, rules: &RuleSet, scope: AuditScope,                                      // | || [B.1] VMT_A1    ||
    report: &mut CheckReport,                                                                                        // | || [B.1] VMT_A2    ||
) {                                                                                                                  // | || [B.1] VMT_SIG   ||
    let file_name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");                                         // | || [B.1] VMT_FN    ||
    if file_name == "track.toml" {                                                                                   // | || [B.1] VMT_TR0   ||
        if scope.has_block(4) && !flags.has_audit_table {                                                            // | || [B.1] VMT_TR1   ||
            report.push_coded_error(                                                                                 // | || [B.1] VMT_TR1A  ||
                path, None, DIAG_LANG_TOML_CARGO_POLICY,                                                             // | || [B.1] VMT_TR1B  ||
                "track.toml missing structured [audit.*] tables for Block 4",                                        // | || [B.1] VMT_TR1C  ||
            );                                                                                                       // | || [B.1] VMT_TR1E  ||
        }                                                                                                            // | || [B.1] VMT_TR1X  ||
        if scope.has_block(5) && !flags.has_closing_table {                                                          // | || [B.1] VMT_TR2   ||
            report.push_coded_error(                                                                                 // | || [B.1] VMT_TR2A  ||
                path, None, DIAG_LANG_TOML_CARGO_POLICY,                                                             // | || [B.1] VMT_TR2B  ||
                "track.toml missing structured [closing.*] tables for Block 5",                                      // | || [B.1] VMT_TR2C  ||
            );                                                                                                       // | || [B.1] VMT_TR2E  ||
        }                                                                                                            // | || [B.1] VMT_TR2X  ||
        if scope.has_block(2) && !flags.saw_python_false {                                                           // | || [B.1] VMT_TR3   ||
            report.push_coded_error(                                                                                 // | || [B.1] VMT_TR3A  ||
                path, None, DIAG_LANG_TOML_CARGO_POLICY,                                                             // | || [B.1] VMT_TR3B  ||
                "track.toml missing explicit python_allowed = false",                                                // | || [B.1] VMT_TR3C  ||
            );                                                                                                       // | || [B.1] VMT_TR3E  ||
        }                                                                                                            // | || [B.1] VMT_TR3X  ||
    } else if file_name == "Cargo.toml" {                                                                            // | || [B.1] VMT_CG0   ||
        if scope.has_block(4) && !flags.has_pkg_audit {                                                              // | || [B.1] VMT_CG1   ||
            report.push_coded_error(                                                                                 // | || [B.1] VMT_CG1A  ||
                path, None, DIAG_LANG_TOML_CARGO_POLICY,                                                             // | || [B.1] VMT_CG1B  ||
                "Cargo.toml missing structured [package.metadata.audit] for Block 4",                                // | || [B.1] VMT_CG1C  ||
            );                                                                                                       // | || [B.1] VMT_CG1E  ||
        }                                                                                                            // | || [B.1] VMT_CG1X  ||
        if scope.has_block(5) && !flags.has_pkg_closing {                                                            // | || [B.1] VMT_CG2   ||
            report.push_coded_error(                                                                                 // | || [B.1] VMT_CG2A  ||
                path, None, DIAG_LANG_TOML_CARGO_POLICY,                                                             // | || [B.1] VMT_CG2B  ||
                "Cargo.toml missing structured [package.metadata.closing] for Block 5",                              // | || [B.1] VMT_CG2C  ||
            );                                                                                                       // | || [B.1] VMT_CG2E  ||
        }                                                                                                            // | || [B.1] VMT_CG2X  ||
    }                                                                                                                // | || [B.1] VMT_CGE   ||
    if flags.has_schema_table {                                                                                      // | || [B.1] VMT_SC0   ||
        for req_key in &rules.data_schema_keys {                                                                     // | || [B.1] VMT_SC1   ||
            if flags.schema_val(req_key).is_none_or(|v| v.trim().is_empty()) {                                       // | || [B.1] VMT_SC2   ||
                report.push_coded_error(                                                                             // | || [B.1] VMT_SC3A  ||
                    path, None, DIAG_LANG_TOML_SYNTAX_OR_KEY,                                                        // | || [B.1] VMT_SC3B  ||
                    format!("Passive data contract [schema] missing non-empty '{req_key}'"),                         // | || [B.1] VMT_SC3C  ||
                );                                                                                                   // | || [B.1] VMT_SC3E  ||
            }                                                                                                        // | || [B.1] VMT_SC2E  ||
        }                                                                                                            // | || [B.1] VMT_SC1E  ||
        if let Some(pass) = flags.schema_val("passivity")                                                            // | || [B.1] VMT_WX0   ||
            && !rules.wx_markers.iter().any(|m| pass.contains(m.as_str()))                                           // | || [B.1] VMT_WX1   ||
        {                                                                                                            // | || [B.1] VMT_WX2   ||
            report.push_coded_error(                                                                                 // | || [B.1] VMT_WX3A  ||
                path, None, DIAG_LANG_TOML_SYNTAX_OR_KEY,                                                            // | || [B.1] VMT_WX3B  ||
                "Data contract [schema].passivity missing W^X token ('wx_safe' or 'pure_data')",                     // | || [B.1] VMT_WX3C  ||
            );                                                                                                       // | || [B.1] VMT_WX3E  ||
        }                                                                                                            // | || [B.1] VMT_WXE   ||
        if rules.require_data_audit_closing {                                                                        // | || [B.1] VMT_AC0   ||
            if scope.has_block(4) && !flags.has_audit_table {                                                        // | || [B.1] VMT_AC1   ||
                report.push_coded_error(                                                                             // | || [B.1] VMT_AC1A  ||
                    path, None, DIAG_LANG_TOML_SYNTAX_OR_KEY,                                                        // | || [B.1] VMT_AC1B  ||
                    "Passive data contract missing Block 4 [audit.*] verification table",                            // | || [B.1] VMT_AC1C  ||
                );                                                                                                   // | || [B.1] VMT_AC1E  ||
            }                                                                                                        // | || [B.1] VMT_AC1X  ||
            if scope.has_block(5) && !flags.has_closing_table {                                                      // | || [B.1] VMT_AC2   ||
                report.push_coded_error(                                                                             // | || [B.1] VMT_AC2A  ||
                    path, None, DIAG_LANG_TOML_SYNTAX_OR_KEY,                                                        // | || [B.1] VMT_AC2B  ||
                    "Passive data contract missing Block 5 [closing.*] handoff/seal table",                          // | || [B.1] VMT_AC2C  ||
                );                                                                                                   // | || [B.1] VMT_AC2E  ||
            }                                                                                                        // | || [B.1] VMT_AC2X  ||
        }                                                                                                            // | || [B.1] VMT_ACE   ||
        if let Some(t4) = &flags.seal_t4_state {                                                                     // | || [B.1] VMT_T40   ||
            let valid = [                                                                                            // | || [B.1] VMT_T41   ||
                rules.verdict_proceed.as_str(), rules.verdict_await.as_str(),                                        // | || [B.1] VMT_T42   ||
                rules.verdict_rollback.as_str(), rules.verdict_halt.as_str(),                                        // | || [B.1] VMT_T43   ||
            ];                                                                                                       // | || [B.1] VMT_T44   ||
            if !valid.contains(&t4.as_str()) {                                                                       // | || [B.1] VMT_T45   ||
                report.push_coded_error(                                                                             // | || [B.1] VMT_T46A  ||
                    path, None, DIAG_LANG_TOML_SYNTAX_OR_KEY,                                                        // | || [B.1] VMT_T46B  ||
                    format!("Data contract [closing.seal].t4_state '{t4}' is not a T4 verdict"),                     // | || [B.1] VMT_T46C  ||
                );                                                                                                   // | || [B.1] VMT_T46E  ||
            }                                                                                                        // | || [B.1] VMT_T45E  ||
        }                                                                                                            // | || [B.1] VMT_T4E   ||
    }                                                                                                                // | || [B.1] VMT_SCE   ||
}                                                                                                                    // | || [B.1] FN_VMTE   ||
/**
 * Compares Block 1 `@key` tags against Block 2 TOML table keys and emits coded parity drift.
 *
 * # Arguments
 * - `path`: Target `.toml` path for diagnostic attribution.
 * - `table_name`: Logical TOML table name (`"schema"` or `"track"`).
 * - `keys`: Configured list of parity-enforced key names.
 * - `meta`: Block 1 [`ExtractedMetadata`] tag map.
 * - `report`: Mutable [`CheckReport`] collecting drift errors.
 * - `lookup`: Closure retrieving the Block 2 TOML scalar for each key.
 *
 * # Returns
 * `()` after checking every configured parity key.
 *
 * # Panics & Invariants
 * Skips keys missing or empty on either side; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0402 | Tryte5 244/0xF4 Rollback]`: Static Hemisphere `X` tag/table mismatch.
 */                                                                                                                  // | || [B.1] DOC_CKV   ||
fn check_kv_parity<'a>(                                                                                              // | || [B.1] FN_CKV    ||
    path: &Path, table_name: &str, keys: &[String], meta: &ExtractedMetadata,                                        // | || [B.1] CKV_A1    ||
    report: &mut CheckReport, lookup: impl Fn(&str) -> Option<&'a str>,                                              // | || [B.1] CKV_A2    ||
) {                                                                                                                  // | || [B.1] CKV_SIG   ||
    for key in keys {                                                                                                // | || [B.1] CKV_FOR   ||
        if let (Some(b1), Some(b2)) = (meta.tags.get(key.as_str()), lookup(key.as_str())) {                          // | || [B.1] CKV_IF    ||
            let t1 = b1.trim();                                                                                      // | || [B.1] CKV_T1    ||
            let t2 = b2.trim();                                                                                      // | || [B.1] CKV_T2    ||
            if !t1.is_empty() && !t2.is_empty() && t1 != t2 {                                                        // | || [B.1] CKV_DF    ||
                report.push_coded_error(                                                                             // | || [B.1] CKV_ER0   ||
                    path, None, DIAG_LANG_TOML_CARGO_POLICY,                                                         // | || [B.1] CKV_ER1   ||
                    format!(                                                                                         // | || [B.1] CKV_ER2   ||
                        concat!(                                                                                     // | || [B.1] CKV_ER3A  ||
                            "TOML X-Hemisphere parity drift: ",                                                      // | || [B.1] CKV_ER3B  ||
                            "Block 1 @{} ('{}') != [{}].{} ('{}')",                                                  // | || [B.1] CKV_ER3C  ||
                        ),                                                                                           // | || [B.1] CKV_ER3D  ||
                        key, t1, table_name, key, t2,                                                                // | || [B.1] CKV_ER3E  ||
                    ),                                                                                               // | || [B.1] CKV_ER4   ||
                );                                                                                                   // | || [B.1] CKV_ERE   ||
            }                                                                                                        // | || [B.1] CKV_DFE   ||
        }                                                                                                            // | || [B.1] CKV_IFE   ||
    }                                                                                                                // | || [B.1] CKV_EFOR  ||
}                                                                                                                    // | || [B.1] FN_CKVE   ||
/**
 * Enforces Option 1 comment-only Block 1 Vault and Static Hemisphere `X` parity between Block 1
 * `@tags` and Block 2 TOML tables (`[schema]`, `[track]`, `[package]`).
 *
 * # Arguments
 * - `path`: Target `.toml` file path.
 * - `meta`: Block 1 [`ExtractedMetadata`] emitted by Rung 6A `metadata`.
 * - `flags`: Extracted [`TomlManifestFlags`] from `toml::scan`.
 * - `rules`: Active [`RuleSet`] governing Option 1 comment-only and X-parity rules.
 * - `report`: Mutable [`CheckReport`] collecting coded parity errors.
 *
 * # Returns
 * `()` after checking Block 1 purity and all configured X-parity tables.
 *
 * # Panics & Invariants
 * Never panics; respects `toml_block1_comment_only` and `toml_enforce_x_hemisphere_parity`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0401 | Tryte5 244/0xF4 Rollback]`: Active TOML leaked inside comment-only Block 1.
 * - `[E-LANG-0402 | Tryte5 244/0xF4 Rollback]`: Block 1 `@tags` disagree with Block 2 tables.
 */                                                                                                                  // | || [B.1] DOC_VXP   ||
pub fn verify_x_hemisphere_parity(                                                                                   // | || [B.1] FN_VXP    ||
    path: &Path, meta: &ExtractedMetadata, flags: &TomlManifestFlags, rules: &RuleSet,                               // | || [B.1] VXP_A1    ||
    report: &mut CheckReport,                                                                                        // | || [B.1] VXP_A2    ||
) {                                                                                                                  // | || [B.1] VXP_SIG   ||
    if rules.toml_block1_comment_only && let Some(bad_line) = flags.block1_toml_line {                               // | || [B.1] VXP_B1    ||
        report.push_coded_error(                                                                                     // | || [B.1] VXP_B1A   ||
            path, Some(bad_line), DIAG_LANG_TOML_SYNTAX_OR_KEY,                                                      // | || [B.1] VXP_B1B   ||
            concat!(                                                                                                 // | || [B.1] VXP_B1C   ||
                "Option 1 TOML Block 1 must contain pure `#` comments only ",                                        // | || [B.1] VXP_B1D   ||
                "(move active TOML below BLOCK 2:)",                                                                 // | || [B.1] VXP_B1E   ||
            ),                                                                                                       // | || [B.1] VXP_B1F   ||
        );                                                                                                           // | || [B.1] VXP_B1G   ||
    }                                                                                                                // | || [B.1] VXP_B1X   ||
    if !rules.toml_enforce_x_hemisphere_parity { return; }                                                           // | || [B.1] VXP_DIS   ||
    if flags.has_schema_table {                                                                                      // | || [B.1] VXP_SC0   ||
        check_kv_parity(                                                                                             // | || [B.1] VXP_SC1   ||
            path, "schema", &rules.toml_schema_parity_keys, meta, report,                                            // | || [B.1] VXP_SC2   ||
            |k| flags.schema_val(k),                                                                                 // | || [B.1] VXP_SC3   ||
        );                                                                                                           // | || [B.1] VXP_SC4   ||
    }                                                                                                                // | || [B.1] VXP_SCE   ||
    if flags.has_track_table {                                                                                       // | || [B.1] VXP_TR0   ||
        check_kv_parity(                                                                                             // | || [B.1] VXP_TR1   ||
            path, "track", &rules.toml_track_parity_keys, meta, report,                                              // | || [B.1] VXP_TR2   ||
            |k| flags.track_val(k),                                                                                  // | || [B.1] VXP_TR3   ||
        );                                                                                                           // | || [B.1] VXP_TR4   ||
    }                                                                                                                // | || [B.1] VXP_TRE   ||
    if rules.toml_cargo_version_prefix_match && flags.has_package_table                                              // | || [B.1] VXP_CG0   ||
        && let (Some(b1), Some(b2)) = (meta.tags.get("version"), flags.pkg_val("version"))                           // | || [B.1] VXP_CG1   ||
    {                                                                                                                // | || [B.1] VXP_CG2   ||
        let base1 = semver_base_xyz(b1);                                                                             // | || [B.1] VXP_B1V   ||
        let base2 = semver_base_xyz(b2);                                                                             // | || [B.1] VXP_B2V   ||
        if !base1.is_empty() && !base2.is_empty() && base1 != base2 {                                                // | || [B.1] VXP_DF    ||
            report.push_coded_error(                                                                                 // | || [B.1] VXP_ER0   ||
                path, None, DIAG_LANG_TOML_CARGO_POLICY,                                                             // | || [B.1] VXP_ER1   ||
                format!(                                                                                             // | || [B.1] VXP_ER2   ||
                    concat!(                                                                                         // | || [B.1] VXP_ER3A  ||
                        "TOML X-Hemisphere parity drift: Block 1 @version '{}' (base '{}') != ",                     // | || [B.1] VXP_ER3B  ||
                        "[package].version '{}' (base '{}')",                                                        // | || [B.1] VXP_ER3C  ||
                    ),                                                                                               // | || [B.1] VXP_ER3D  ||
                    b1, base1, b2, base2,                                                                            // | || [B.1] VXP_ER3E  ||
                ),                                                                                                   // | || [B.1] VXP_ER4   ||
            );                                                                                                       // | || [B.1] VXP_ERE   ||
        }                                                                                                            // | || [B.1] VXP_DFE   ||
    }                                                                                                                // | || [B.1] VXP_CGE   ||
}                                                                                                                    // | || [B.1] FN_VXPE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Primary Scoped TOML Policy Verifier | Z=0 TOML_VERIFY ]-------------------------------------+ || [B.2] TOML_VER  ||
// || | DOC: WHAT - Audits `.toml` manifests, `Cargo.toml`, `track.toml`, and `[schema]` contracts with `ScopeMode`.    | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Routes scan findings, table checks, X-parity & Rung 6 5-Block gates through one coherent pipeline.  | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Calls common hygiene, `scan_toml_outcome`, emits coded tickets, verifies tables & 5-Block gates.    | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Primary Scoped TOML Content Verifier ([MIN/REQ]) ]------------------------------------------------- | || [B.2.1] VER_FN  ||
// || | - - [ Group B.2.1.a: `audit_toml_content_scoped` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Validates TOML table framing, dependency firewall, `[schema]` standard, X-Hemisphere parity,
 * and Rung 6 5-Block sections using loaded `rules` and explicit [`ScopeMode`].
 *
 * # Arguments
 * - `path`: Target `.toml` file path.
 * - `raw`: Raw file bytes to inspect for UTF-8, ASCII, framing, tables, and dependencies.
 * - `rules`: Active [`RuleSet`] governing TOML policies and column rulers.
 * - `scope_mode`: Explicit [`ScopeMode`] (`Auto`, `Whole`, or `Block`).
 * - `report`: Mutable [`CheckReport`] collecting coded diagnostics and `[toml]` traces.
 *
 * # Returns
 * `()` after incrementing `report.items_checked` and emitting all applicable DAR tickets.
 *
 * # Panics & Invariants
 * Never panics on malformed UTF-8, truncated headers, or unbalanced multiline constructs.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0401 | Tryte5 244/0xF4 Rollback]`: Malformed headers/braces, shebang, schema keys.
 * - `[E-LANG-0402 | Tryte5 244/0xF4 Rollback]`: Cargo dep firewall, `python_allowed`, parity.
 */                                                                                                                  // | || [B.2] DOC_ATS   ||
pub fn audit_toml_content_scoped(                                                                                    // | || [B.2] FN_ATS    ||
    path: &Path, raw: &[u8], rules: &RuleSet, scope_mode: ScopeMode, report: &mut CheckReport,                       // | || [B.2] ATS_A1    ||
) {                                                                                                                  // | || [B.2] ATS_SIG   ||
    report.items_checked += 1;                                                                                       // | || [B.2] ATS_CNT   ||
    let raw_str = std::str::from_utf8(raw).unwrap_or("");                                                            // | || [B.2] ATS_RS    ||
    let scope = detect_audit_scope(path, raw_str, scope_mode);                                                       // | || [B.2] ATS_SC0   ||
    let Some(text) = audit_common_hygiene_scoped(path, raw, true, rules, scope, report) else {                       // | || [B.2] ATS_HYG   ||
        return;                                                                                                      // | || [B.2] ATS_HYGR  ||
    };                                                                                                               // | || [B.2] ATS_HYGE  ||
    let scope = detect_audit_scope(path, &text, scope_mode);                                                         // | || [B.2] ATS_SC1   ||
    let outcome = scan_toml_outcome(&text, Some(path), Some(rules));                                                 // | || [B.2] ATS_OUT   ||
    for f in &outcome.findings {                                                                                     // | || [B.2] ATS_FOR   ||
        let code = match f.kind {                                                                                    // | || [B.2] ATS_CD0   ||
            TomlScanFindingKind::ForbiddenDep | TomlScanFindingKind::PythonAllowedTrue => {                          // | || [B.2] ATS_CD1   ||
                DIAG_LANG_TOML_CARGO_POLICY                                                                          // | || [B.2] ATS_CD2   ||
            }                                                                                                        // | || [B.2] ATS_CD3   ||
            _ => DIAG_LANG_TOML_SYNTAX_OR_KEY,                                                                       // | || [B.2] ATS_CD4   ||
        };                                                                                                           // | || [B.2] ATS_CDE   ||
        report.push_coded_error(path, Some(f.line_no), code, f.message.clone());                                     // | || [B.2] ATS_EM    ||
    }                                                                                                                // | || [B.2] ATS_EFOR  ||
    verify_manifest_tables_scoped(path, &outcome.flags, rules, scope, report);                                       // | || [B.2] ATS_VMT   ||
    if scope.has_block(1) {                                                                                          // | || [B.2] ATS_B1    ||
        let assessment = audit_metadata_scoped(                                                                      // | || [B.2] ATS_B1A   ||
            path, &text, MetadataFileKind::Toml, rules, scope, report,                                               // | || [B.2] ATS_B1B   ||
        );                                                                                                           // | || [B.2] ATS_B1C   ||
        if scope.has_block(2) {                                                                                      // | || [B.2] ATS_B1D   ||
            verify_x_hemisphere_parity(path, &assessment.extracted, &outcome.flags, rules, report);                  // | || [B.2] ATS_B1E   ||
        } else if rules.toml_block1_comment_only                                                                     // | || [B.2] ATS_B1F   ||
            && let Some(bad_line) = outcome.flags.block1_toml_line                                                   // | || [B.2] ATS_B1G   ||
        {                                                                                                            // | || [B.2] ATS_B1H   ||
            report.push_coded_error(                                                                                 // | || [B.2] ATS_B1I   ||
                path, Some(bad_line), DIAG_LANG_TOML_SYNTAX_OR_KEY,                                                  // | || [B.2] ATS_B1J   ||
                "TOML Block 1 must stay strictly comment-only (Option 1)",                                           // | || [B.2] ATS_B1K   ||
            );                                                                                                       // | || [B.2] ATS_B1L   ||
        }                                                                                                            // | || [B.2] ATS_B1M   ||
    }                                                                                                                // | || [B.2] ATS_B1E2  ||
    if scope.has_block(2) {                                                                                          // | || [B.2] ATS_B2    ||
        audit_opening_scoped(path, &text, MetadataFileKind::Toml, rules, scope, report);                             // | || [B.2] ATS_B2C   ||
    }                                                                                                                // | || [B.2] ATS_B2E   ||
    if scope.has_block(3) {                                                                                          // | || [B.2] ATS_B3    ||
        audit_body_scoped(path, &text, MetadataFileKind::Toml, rules, scope, report);                                // | || [B.2] ATS_B3C   ||
    }                                                                                                                // | || [B.2] ATS_B3E   ||
    if scope.has_block(4) {                                                                                          // | || [B.2] ATS_B4    ||
        audit_audit_scoped(path, &text, MetadataFileKind::Toml, rules, scope, report);                               // | || [B.2] ATS_B4C   ||
    }                                                                                                                // | || [B.2] ATS_B4E   ||
    if scope.has_block(5) {                                                                                          // | || [B.2] ATS_B5    ||
        audit_closing_scoped(path, &text, MetadataFileKind::Toml, rules, scope, report);                             // | || [B.2] ATS_B5C   ||
    }                                                                                                                // | || [B.2] ATS_B5E   ||
    let kind = path.file_name().and_then(|s| s.to_str()).unwrap_or("toml");                                          // | || [B.2] ATS_KND   ||
    report.push_trace(                                                                                               // | || [B.2] ATS_TR0   ||
        "toml", path,                                                                                                // | || [B.2] ATS_TR1   ||
        format!(                                                                                                     // | || [B.2] ATS_TR2   ||
            "{} lines; 5-Block + [tables] + zero-deps ({kind}, mask=0x{:02X})",                                      // | || [B.2] ATS_TR3   ||
            text.lines().count(), scope.present_mask(),                                                              // | || [B.2] ATS_TR4   ||
        ),                                                                                                           // | || [B.2] ATS_TR5   ||
    );                                                                                                               // | || [B.2] ATS_TRE   ||
}                                                                                                                    // | || [B.2] FN_ATSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Convenience Wrappers & Leaf Status Gate | Z=0 WRAPPERS ]--------------------------------------+ || [B.3] WRAPPERS  ||
// || | DOC: WHAT - Exposes `audit_toml_content_with_rules`, `audit_toml_content`, and `eval_toml_verify_status`.       | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Preserves 100% of existing caller signatures across CLI, `track`, rules loader, and tests.          | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Thin wrappers delegating cleanly into `audit_toml_content_scoped` with `ScopeMode::Auto`.           | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Public TOML Audit Wrappers & Pure Verifier Status Gate ([STD]) ]----------------------------------- | || [B.3.1] WRP_FNS ||
// || | - - [ Group B.3.1.a: `audit_toml_content*` & `eval_toml_verify_status` ] - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Validates TOML content using explicit `rules` and [`ScopeMode::Auto`].
 *
 * # Arguments
 * - `path`: Target `.toml` file path.
 * - `raw`: Raw file bytes to inspect.
 * - `rules`: Active [`RuleSet`] governing TOML policies.
 * - `report`: Mutable [`CheckReport`] collecting coded diagnostics and traces.
 *
 * # Returns
 * `()` after delegating cleanly to [`audit_toml_content_scoped`].
 *
 * # Panics & Invariants
 * Never panics; auto-detects single-block template prefabs vs full 5-Block manifests.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0401]` and `[E-LANG-0402]` emitted via [`audit_toml_content_scoped`].
 */                                                                                                                  // | || [B.3] DOC_ATR   ||
pub fn audit_toml_content_with_rules(                                                                                // | || [B.3] FN_ATR    ||
    path: &Path, raw: &[u8], rules: &RuleSet, report: &mut CheckReport,                                              // | || [B.3] ATR_A1    ||
) {                                                                                                                  // | || [B.3] ATR_SIG   ||
    audit_toml_content_scoped(path, raw, rules, ScopeMode::Auto, report);                                            // | || [B.3] ATR_CL    ||
}                                                                                                                    // | || [B.3] FN_ATRE   ||
/**
 * Validates TOML content against compiled Rev 5 default rules.
 *
 * # Arguments
 * - `path`: Target `.toml` file path.
 * - `raw`: Raw file bytes to inspect.
 * - `report`: Mutable [`CheckReport`] collecting coded diagnostics and traces.
 *
 * # Returns
 * `()` after loading `RuleSet::builtin_rev5()` and delegating to
 * [`audit_toml_content_with_rules`].
 *
 * # Panics & Invariants
 * Never panics; pure convenience entrypoint matching all Wing-7B sibling auditors.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0401]` and `[E-LANG-0402]` emitted via [`audit_toml_content_scoped`].
 */                                                                                                                  // | || [B.3] DOC_AT    ||
pub fn audit_toml_content(path: &Path, raw: &[u8], report: &mut CheckReport) {                                       // | || [B.3] FN_AT     ||
    let defaults = RuleSet::builtin_rev5();                                                                          // | || [B.3] AT_DEF    ||
    audit_toml_content_with_rules(path, raw, &defaults, report);                                                     // | || [B.3] AT_CL     ||
}                                                                                                                    // | || [B.3] FN_ATE    ||
/**
 * Evaluates [`TomlLeafStatus`] for `toml::verify` from ABI revision and self-audit readiness.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 * - `ready`: `true` when downward seals and `toml_self_audit()` hold cleanly.
 *
 * # Returns
 * - [`TomlLeafStatus::Halt`] (`-2`) if lower seals fail or `rev != 5`.
 * - [`TomlLeafStatus::Rollback`] (`-1`) if `ready` is `false`.
 * - [`TomlLeafStatus::Proceed`] (`+1`) otherwise.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0404 | Tryte5 243/0xF3 Halt]`: Maps directly to `Halt (-2)`.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_toml_verify_status(rev: u32, ready: bool) -> TomlLeafStatus {                                      // | || [B.3] FN_EV     ||
    if TOML_TYPES_SEALED != 1 || TOML_SCAN_SEALED != 1 || rev != TOML_VERIFY_INTERFACE_REV {                         // | || [B.3] EV_H0     ||
        TomlLeafStatus::Halt                                                                                         // | || [B.3] EV_H1     ||
    } else if !ready { TomlLeafStatus::Rollback }                                                                    // | || [B.3] EV_R      ||
    else { TomlLeafStatus::Proceed }                                                                               // ==| || [B.3] EV_P      ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: [WHY] Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [B.4] WHY       ||
// ||   : For Everyday Builders: Reports exact TOML errors across Cargo, Track, and passive data contracts cleanly.     : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Routes `scan_toml_outcome`, manifest tables, X-parity & Rung 6 5-Block checks    : || [B.4] INTERMED  ||
// ||   :   onto structured `DIAG_LANG_TOML_*` DAR codes while preserving every legacy public entrypoint verbatim.      : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B `rust_body.lib` (`0x04`) downward-interlocked on                : || [B.4] ENGINE    ||
// ||   :   `TOML_TYPES_SEALED == 1 && TOML_SCAN_SEALED == 1` ahead of Block 4 self-audit and 16B Proof Sheet.          : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | domain=toolchain | pure=false | no_leak=true | audience=tri              : || [B.4] CONTRACT  ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT BLOCK | [Y-SPACE] VERIFY->VALIDATE->TRIAD->UNIT->PROOF | BODY --> AUDIT --> CLOSING | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Chambers: [A.0] Index | [A.1] Static | [A.2] Self-Audit | [A.3] DAR | [A.4] Tests | [A.5] Proof | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: AUDIT INDEX (class=rust_audit.lib | A.1..A.6 | BODY --> AUDIT --> CLOSING) | Z=0 INDEX ]---------------+ || [REQ] A.0 INDEX ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 compile-time calipers locking `TOML_TYPES_SEALED`, `SCAN_SEALED` & PODs.   | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `toml_self_audit()` verifying Track, Cargo firewall & `[schema]` contracts.  | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    DAR Matrix  : `toml_verify_triad_gate(rev)` + 4-row Tryte5 DAR escalation ledger.          | || [A.0] ITEM_3    ||
// || | - [A.4]   [UNIT]     Tests (1..4): Inline `#[cfg(test)]` suite proving TOML tables, X-parity & `0x04` commit.   | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable 16B `toml_verify_proof_sheet()` (1x eval -> `0x04` baton).        | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` handoff to Block 5 Closing.             | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 STATIC ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks `TOML_TYPES_SEALED == 1`, `TOML_SCAN_SEALED == 1`, Rev 5, baton `0x04`, DAR & 12B/16B PODs.   | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops compilation immediately if any lower TOML seal or POD size drifts.                            | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Zero-cost `const _: () = assert!(...)` assertions verified by `rustc`.                              | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static ABI & Downward Interlock Calipers ([MIN/REQ]) ]--------------------------------------------- | || [A.1.1] CALIPER ||
// || | - - [ Group A.1.1.a: Seven Zero-Cost Compile-Time TOML Verify Calipers ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(TOML_TYPES_SEALED == 1 && TOML_SCAN_SEALED == 1);                                            // ==| || [A.1] LOW_PIN   ||
const _: () = assert!(TOML_VERIFY_INTERFACE_REV == 5 && TOML_VERIFY_BATON_BIT == 0x04);                            // ==| || [A.1] REV_PIN   ||
const _: () = assert!(!TOML_VERIFY_MODULE_ID.is_empty());                                                          // ==| || [A.1] ID_PIN    ||
const _: () = assert!(DIAG_LANG_TOML_SYNTAX_OR_KEY.subcode == 401);                                                // ==| || [A.1] DAR_PIN1  ||
const _: () = assert!(DIAG_LANG_TOML_CARGO_POLICY.subcode == 402);                                                 // ==| || [A.1] DAR_PIN2  ||
const _: () = assert!(core::mem::size_of::<TomlVerifyFlightCard>() == 12);                                         // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<TomlVerifyProofSheet>() == 16);                                         // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Internal TOML Verifier Self-Audit) | Z=0 RUNTIME PROBE ]------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Executes O(1) pure in-memory preflight checks over `track.toml`, `Cargo.toml`, and `[schema]`.      | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Certifies nominal acceptance and fault rejection before `toml/mod.rs` publishes `"READY"`.          | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Preserves exact public `toml_self_audit() -> Result<(), &'static str>` contract.                    | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Public `toml_self_audit` Probe ([MIN/REQ]) ]------------------------------------------------------- | || [A.2.1] SELF_FN ||
// || | - - [ Group A.2.1.a: `toml_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Executes O(1) pure in-memory preflight checks over the native TOML auditor.
 *
 * # Arguments
 * None (evaluates nominal `track.toml`/`[schema]` fixtures and fault injections in memory).
 *
 * # Returns
 * `Ok(())` when clean manifests proceed and Cargo deps, `python_allowed`, and missing schema
 * keys trigger `T4Verdict::Rollback`.
 *
 * # Errors
 * Returns a static diagnostic string if nominal fixtures fail or fault injections escape.
 *
 * # Panics & Invariants
 * Never panics or writes disk; invoked by `ACTIVE_AUDITORS` and `toml::is_toml_auditor_ready`.
 *
 * # Diagnostic & DAR Codes
 * - Exercises `[E-LANG-0401]`, `[E-LANG-0402]`, and escalates failure under `[E-LANG-0404]`.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn toml_self_audit() -> Result<(), &'static str> {                                                               // | || [A.2] FN_SA     ||
    let valid_track = concat!(                                                                                       // | || [A.2] SA_VT0    ||
        "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n",                                                                      // | || [A.2] SA_VT1    ||
        "[track]\npython_allowed = false\n[audit.gate]\n[closing.seal]\n",                                           // | || [A.2] SA_VT2    ||
        "# BLOCK 4:\n# BLOCK 5:\n",                                                                                  // | || [A.2] SA_VT3    ||
    );                                                                                                               // | || [A.2] SA_VTE    ||
    let mut ok_report = CheckReport::default();                                                                      // | || [A.2] SA_OKR    ||
    audit_toml_content(Path::new("track.toml"), valid_track.as_bytes(), &mut ok_report);                             // | || [A.2] SA_OKC    ||
    if ok_report.verdict() != T4Verdict::Proceed {                                                                   // | || [A.2] SA_OK0    ||
        return Err("toml self-audit failed: valid track.toml rejected");                                             // | || [A.2] SA_OK1    ||
    }                                                                                                                // | || [A.2] SA_OKE    ||
    let bad_cargo = concat!(                                                                                         // | || [A.2] SA_BC0    ||
        "# BLOCK 1:\n# BLOCK 2:\n[dependencies]\nanyhow = \"1\"\n",                                                  // | || [A.2] SA_BC1    ||
        "# BLOCK 3:\n# BLOCK 4:\n[package.metadata.audit]\n",                                                        // | || [A.2] SA_BC2    ||
        "# BLOCK 5:\n[package.metadata.closing]\n",                                                                  // | || [A.2] SA_BC3    ||
    );                                                                                                               // | || [A.2] SA_BCE    ||
    let mut dep_report = CheckReport::default();                                                                     // | || [A.2] SA_DPR    ||
    audit_toml_content(Path::new("Cargo.toml"), bad_cargo.as_bytes(), &mut dep_report);                              // | || [A.2] SA_DPC    ||
    if dep_report.verdict() != T4Verdict::Rollback {                                                                 // | || [A.2] SA_DP0    ||
        return Err("toml self-audit failed: Cargo dependency firewall breached");                                    // | || [A.2] SA_DP1    ||
    }                                                                                                                // | || [A.2] SA_DPE    ||
    let bad_py = concat!(                                                                                            // | || [A.2] SA_BP0    ||
        "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n",                                                                      // | || [A.2] SA_BP1    ||
        "[track]\npython_allowed = true\n[audit.gate]\n[closing.seal]\n",                                            // | || [A.2] SA_BP2    ||
        "# BLOCK 4:\n# BLOCK 5:\n",                                                                                  // | || [A.2] SA_BP3    ||
    );                                                                                                               // | || [A.2] SA_BPE    ||
    let mut py_report = CheckReport::default();                                                                      // | || [A.2] SA_PYR    ||
    audit_toml_content(Path::new("track.toml"), bad_py.as_bytes(), &mut py_report);                                  // | || [A.2] SA_PYC    ||
    if py_report.verdict() != T4Verdict::Rollback {                                                                  // | || [A.2] SA_PY0    ||
        return Err("toml self-audit failed: python_allowed = true escaped");                                         // | || [A.2] SA_PY1    ||
    }                                                                                                                // | || [A.2] SA_PYE    ||
    let valid_schema = concat!(                                                                                      // | || [A.2] SA_VS0    ||
        "# BLOCK 1:\n# BLOCK 2:\n[schema]\nid = \"omnicode.demo\"\nname = \"demo\"\n",                               // | || [A.2] SA_VS1    ||
        "version = \"0.1.3-dev\"\ninterface_rev = \"Rev 5\"\n",                                                      // | || [A.2] SA_VS2    ||
        "passivity = \"wx_safe\"\ntablet_pair = \"demo.tablet\"\n",                                                  // | || [A.2] SA_VS3    ||
        "# BLOCK 3:\n# BLOCK 4:\n[audit.invariants]\n",                                                              // | || [A.2] SA_VS4    ||
        "# BLOCK 5:\n[closing.seal]\nt4_state = \"+1:PROCEED\"\n",                                                   // | || [A.2] SA_VS5    ||
    );                                                                                                               // | || [A.2] SA_VSE    ||
    let mut sch_ok = CheckReport::default();                                                                         // | || [A.2] SA_SOR    ||
    audit_toml_content(Path::new("demo.toml"), valid_schema.as_bytes(), &mut sch_ok);                                // | || [A.2] SA_SOC    ||
    if sch_ok.verdict() != T4Verdict::Proceed {                                                                      // | || [A.2] SA_SO0    ||
        return Err("toml self-audit failed: valid [schema] contract rejected");                                      // | || [A.2] SA_SO1    ||
    }                                                                                                                // | || [A.2] SA_SOE    ||
    let bad_schema = valid_schema.replacen("tablet_pair = \"demo.tablet\"\n", "", 1);                                // | || [A.2] SA_BS     ||
    let mut sch_err = CheckReport::default();                                                                        // | || [A.2] SA_SER    ||
    audit_toml_content(Path::new("demo.toml"), bad_schema.as_bytes(), &mut sch_err);                                 // | || [A.2] SA_SEC    ||
    if sch_err.verdict() != T4Verdict::Rollback {                                                                    // | || [A.2] SA_SE0    ||
        return Err("toml self-audit failed: missing [schema].tablet_pair escaped");                                  // | || [A.2] SA_SE1    ||
    }                                                                                                                // | || [A.2] SA_SEE    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OKF    ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Triad Gate & Tryte5 DAR Ledger | Z=0 TRIAD ]---------------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Exposes `toml_verify_triad_gate` & documents the 4-row `DIAG_LANG_TOML_*` DAR escalation table.     | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 assertions in explicit Tryte5 (`243..246`) and T4 quad-state semantics.             | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Thin `const fn` delegating to `eval_toml_verify_status` paired with canonical DAR rows.             | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Triad Gate & 4-Row DAR Escalation Table ([STD]) ]-------------------------------------------------- | || [A.3.1] DAR_TBL ||
// || | - - [ Group A.3.1.a: `toml_verify_triad_gate` & O(1) `DAR_MAP` ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// || | DAR_MAP  : A.1=O.3_pins_12B@R20 | A.2=toml_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5              | || [A.3] DAR_MAP   ||
// || | - [E-LANG-0401 | Tryte5 244/0xF4 Rollback] : Malformed TOML header/brace, shebang, banner, or schema keys.      | || [A.3] DAR_1     ||
// || | - [E-LANG-0402 | Tryte5 244/0xF4 Rollback] : Cargo dep firewall, `python_allowed = true`, or X-parity drift.    | || [A.3] DAR_2     ||
// || | - [W-LANG-0403 | Tryte5 245/0xF5 Await]    : Advisory TOML class/subclass alignment warning.                    | || [A.3] DAR_3     ||
// || | - [E-LANG-0404 | Tryte5 243/0xF3 Halt]     : Verifier self-audit failure or Commit Law refusal.                 | || [A.3] DAR_4     ||
/**
 * Pure `const` Triad Gate verifying `toml::verify` ABI revision and downward seals.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 *
 * # Returns
 * [`TomlLeafStatus::Proceed`] when `rev == 5` and lower seals hold, else `Halt`.
 *
 * # Panics & Invariants
 * Pure `const fn` delegating to [`eval_toml_verify_status`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0404 | Tryte5 243/0xF3 Halt]`: Returned on any revision mismatch.
 */                                                                                                                  // | || [A.3] DOC_TR    ||
#[must_use]                                                                                                          // | || [A.3] MU_TR     ||
pub const fn toml_verify_triad_gate(rev: u32) -> TomlLeafStatus {                                                    // | || [A.3] FN_TR     ||
    eval_toml_verify_status(rev, true)                                                                             // ==| || [A.3] TR_RET    ||
}                                                                                                                    // | || [A.3] FN_TRE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [UNIT] Four-Section Inline Unit Test Suite | Z=0 UNIT_TESTS ]------------------------------------------+ || [A.4] UNIT      ||
// || | DOC: WHAT - Runs all migrated TOML verifier tests plus Proof Sheet & `0x04` commit verification.                | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms manifest tables, native TOML constructs, X-parity, banner dedup & coded DAR tickets.       | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test leakage outside Block 4.                          | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Migrated TOML Verifier Inline Unit Tests ([STD]) ]------------------------------------------------- | || [A.4.1] TESTS   ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    /**
     * Wraps a TOML body inside minimal 5-Block banners for concise inline fixture tests.
     *
     * # Arguments
     * - `body`: Active TOML tables and key-value lines placed inside Block 3.
     *
     * # Returns
     * Owned `String` containing all five `# BLOCK N:` banners wrapping `body`.
     *
     * # Panics & Invariants
     * Test-only pure formatter; never panics.
     */                                                                                                              // | || [A.4] DOC_SMP   ||
    fn sample_toml(body: &str) -> String {                                                                           // | || [A.4] FN_SMP    ||
        format!("# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n{body}\n# BLOCK 4:\n# BLOCK 5:\n")                            // ==| || [A.4] SMP_RET   ||
    }                                                                                                                // | || [A.4] FN_SMPE   ||
    /**
     * Section 1 (`Always Pass`) inline test verifying clean `track.toml` approval.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when a clean `track.toml` fixture clears with `T4Verdict::Proceed`.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if a clean manifest triggers rollback.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` with zero `DIAG_LANG_TOML_*` errors.
     */                                                                                                              // | || [A.4] DOC_T1A   ||
    #[test]                                                                                                          // | || [A.4] T1A_AT    ||
    fn test_toml_sec1_always_pass_valid_track_manifest() {                                                           // | || [A.4] T1A_FN    ||
        let mut r = CheckReport::default();                                                                          // | || [A.4] T1A_R     ||
        let body = concat!(                                                                                          // | || [A.4] T1A_B0    ||
            "[track]\npython_allowed = false\n",                                                                     // | || [A.4] T1A_B1    ||
            "[audit.invariants]\n[closing.seal]\nstatus=\"OK\"",                                                     // | || [A.4] T1A_B2    ||
        );                                                                                                           // | || [A.4] T1A_BE    ||
        let good = sample_toml(body);                                                                                // | || [A.4] T1A_G     ||
        audit_toml_content(Path::new("track.toml"), good.as_bytes(), &mut r);                                        // | || [A.4] T1A_CL    ||
        assert_eq!(r.verdict(), T4Verdict::Proceed);                                                                 // | || [A.4] T1A_A1    ||
    }                                                                                                                // | || [A.4] T1A_END   ||
    /**
     * Section 1 (`Always Pass`) inline test verifying X-Hemisphere parity across 3 manifest types.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when aligned `[schema]`, `[track]`, and `Cargo.toml` `[package]` manifests proceed.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if matching Block 1/Block 2 fields fail parity.
     *
     * # Diagnostic & DAR Codes
     * Verifies clean Static Hemisphere `X` agreement without `[E-LANG-0402]`.
     */                                                                                                              // | || [A.4] DOC_T1B   ||
    #[test]                                                                                                          // | || [A.4] T1B_AT    ||
    fn test_toml_sec1_x_hemisphere_parity_schema_track_and_cargo_pass() {                                            // | || [A.4] T1B_FN    ||
        let ok_schema = concat!(                                                                                     // | || [A.4] T1B_S0    ||
            "# BLOCK 1:\n# @id            omnicode.demo.contract\n",                                                 // | || [A.4] T1B_S1    ||
            "# @version       0.1.3-dev\n# @coordinate    13% of Cycle 0 toward 1.0.0\n",                            // | || [A.4] T1B_S2    ||
            "# @interface_rev Rev 5\n# BLOCK 2:\n[schema]\nid = \"omnicode.demo.contract\"\n",                       // | || [A.4] T1B_S3    ||
            "name = \"demo\"\nversion = \"0.1.3-dev\"\n",                                                            // | || [A.4] T1B_S4    ||
            "coordinate = \"13% of Cycle 0 toward 1.0.0\"\ninterface_rev = \"Rev 5\"\n",                             // | || [A.4] T1B_S5    ||
            "passivity = \"wx_safe\"\ntablet_pair = \"demo.tablet\"\n",                                              // | || [A.4] T1B_S6    ||
            "# BLOCK 3:\n# BLOCK 4:\n[audit.invariants]\n",                                                          // | || [A.4] T1B_S7    ||
            "# BLOCK 5:\n[closing.seal]\nt4_state = \"+1:PROCEED\"\n",                                               // | || [A.4] T1B_S8    ||
        );                                                                                                           // | || [A.4] T1B_SE    ||
        let mut r_schema = CheckReport::default();                                                                   // | || [A.4] T1B_RS    ||
        audit_toml_content(Path::new("demo.toml"), ok_schema.as_bytes(), &mut r_schema);                             // | || [A.4] T1B_CS    ||
        assert_eq!(r_schema.verdict(), T4Verdict::Proceed, "{:?}", r_schema.issues);                                 // | || [A.4] T1B_AS    ||
        let ok_track = concat!(                                                                                      // | || [A.4] T1B_T0    ||
            "# BLOCK 1:\n# @id            omnicode.track7.manifest\n",                                               // | || [A.4] T1B_T1    ||
            "# @version       0.1.3-dev\n# @coordinate    13% of Cycle 0 toward 1.0.0\n",                            // | || [A.4] T1B_T2    ||
            "# @interface_rev Rev 5\n# BLOCK 2:\n[track]\nid = \"track_7\"\n",                                       // | || [A.4] T1B_T3    ||
            "version = \"0.1.3-dev\"\ncoordinate = \"13% of Cycle 0 toward 1.0.0\"\n",                               // | || [A.4] T1B_T4    ||
            "interface_rev = \"Rev 5\"\npython_allowed = false\n",                                                   // | || [A.4] T1B_T5    ||
            "# BLOCK 3:\n# BLOCK 4:\n[audit.invariants]\n# BLOCK 5:\n[closing.seal]\n",                              // | || [A.4] T1B_T6    ||
        );                                                                                                           // | || [A.4] T1B_TE    ||
        let mut r_track = CheckReport::default();                                                                    // | || [A.4] T1B_RT    ||
        audit_toml_content(Path::new("track.toml"), ok_track.as_bytes(), &mut r_track);                              // | || [A.4] T1B_CT    ||
        assert_eq!(r_track.verdict(), T4Verdict::Proceed, "{:?}", r_track.issues);                                   // | || [A.4] T1B_AT1   ||
        let ok_cargo = concat!(                                                                                      // | || [A.4] T1B_C0    ||
            "# BLOCK 1:\n# @id            omnicode.track7.validator.omnicheck\n",                                    // | || [A.4] T1B_C1    ||
            "# @version       0.1.3-dev\n# BLOCK 2:\n[package]\nname = \"omnicheck\"\n",                             // | || [A.4] T1B_C2    ||
            "version = \"0.1.3\"\n# BLOCK 3:\n# BLOCK 4:\n[package.metadata.audit]\n",                               // | || [A.4] T1B_C3    ||
            "# BLOCK 5:\n[package.metadata.closing]\n",                                                              // | || [A.4] T1B_C4    ||
        );                                                                                                           // | || [A.4] T1B_CE    ||
        let mut r_cargo = CheckReport::default();                                                                    // | || [A.4] T1B_RC    ||
        audit_toml_content(Path::new("Cargo.toml"), ok_cargo.as_bytes(), &mut r_cargo);                              // | || [A.4] T1B_CC    ||
        assert_eq!(r_cargo.verdict(), T4Verdict::Proceed, "{:?}", r_cargo.issues);                                   // | || [A.4] T1B_AC    ||
    }                                                                                                                // | || [A.4] T1B_END   ||
    /**
     * Section 2 (`Never Fail`) inline test rejecting malformed headers and Cargo dependencies.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when malformed headers, deps, and missing Cargo metadata emit `>= 4` coded errors.
     *
     * # Panics & Invariants
     * Panics via `assert!` if error count drops or DAR codes are omitted.
     *
     * # Diagnostic & DAR Codes
     * Locks `[E-LANG-0401]` (`SYNTAX_OR_KEY`) and `[E-LANG-0402]` (`CARGO_POLICY`).
     */                                                                                                              // | || [A.4] DOC_T2A   ||
    #[test]                                                                                                          // | || [A.4] T2A_AT    ||
    fn test_toml_sec2_never_fail_rejects_malformed_headers_and_deps() {                                              // | || [A.4] T2A_FN    ||
        let mut r = CheckReport::default();                                                                          // | || [A.4] T2A_R     ||
        let bad = sample_toml("[broken\n[dependencies]\nserde = \"1\"");                                             // | || [A.4] T2A_B     ||
        audit_toml_content(Path::new("Cargo.toml"), bad.as_bytes(), &mut r);                                         // | || [A.4] T2A_CL    ||
        assert!(r.error_count() >= 4);                                                                               // | || [A.4] T2A_A1    ||
        assert!(r.issues.iter().any(|i| i.diag_code == Some(DIAG_LANG_TOML_SYNTAX_OR_KEY)));                         // | || [A.4] T2A_A2    ||
        assert!(r.issues.iter().any(|i| i.diag_code == Some(DIAG_LANG_TOML_CARGO_POLICY)));                          // | || [A.4] T2A_A3    ||
    }                                                                                                                // | || [A.4] T2A_END   ||
    /**
     * Section 2 (`Never Fail`) inline test rejecting X-Hemisphere drift, Block 1 TOML & deps.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when parity drift, active Block 1 TOML, and `<TRACK N>`/`[dev-dependencies]` rollback.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on any policy bypass.
     *
     * # Diagnostic & DAR Codes
     * Locks `[E-LANG-0401]` and `[E-LANG-0402]` across root vs `<TRACK N>` Cargo policy.
     */                                                                                                              // | || [A.4] DOC_T2B   ||
    #[test]                                                                                                          // | || [A.4] T2B_AT    ||
    fn test_toml_sec2_never_fail_rejects_x_hemisphere_drift_and_block1_toml() {                                      // | || [A.4] T2B_FN    ||
        let bad_schema = concat!(                                                                                    // | || [A.4] T2B_S0    ||
            "# BLOCK 1:\n# @id            omnicode.demo.contract\n# @version       0.1.3-dev\n",                     // | || [A.4] T2B_S1    ||
            "# BLOCK 2:\n[schema]\nid = \"omnicode.demo.drifted\"\nname = \"demo\"\n",                               // | || [A.4] T2B_S2    ||
            "version = \"0.1.9-dev\"\ninterface_rev = \"Rev 5\"\n",                                                  // | || [A.4] T2B_S3    ||
            "passivity = \"wx_safe\"\ntablet_pair = \"demo.tablet\"\n",                                              // | || [A.4] T2B_S4    ||
            "# BLOCK 3:\n# BLOCK 4:\n[audit.invariants]\n",                                                          // | || [A.4] T2B_S5    ||
            "# BLOCK 5:\n[closing.seal]\nt4_state = \"+1:PROCEED\"\n",                                               // | || [A.4] T2B_S6    ||
        );                                                                                                           // | || [A.4] T2B_SE    ||
        let mut r_s = CheckReport::default();                                                                        // | || [A.4] T2B_RS    ||
        audit_toml_content(Path::new("bad_schema.toml"), bad_schema.as_bytes(), &mut r_s);                           // | || [A.4] T2B_CS    ||
        assert_eq!(r_s.verdict(), T4Verdict::Rollback);                                                              // | || [A.4] T2B_AS1   ||
        assert!(r_s.issues.iter().any(|i| i.message.contains("X-Hemisphere parity drift")));                         // | || [A.4] T2B_AS2   ||
        let bad_track = concat!(                                                                                     // | || [A.4] T2B_T0    ||
            "# BLOCK 1:\n# @version       0.1.3-dev\n# BLOCK 2:\n[track]\nid = \"track_7\"\n",                       // | || [A.4] T2B_T1    ||
            "version = \"0.9.9-dev\"\npython_allowed = false\n",                                                     // | || [A.4] T2B_T2    ||
            "# BLOCK 3:\n# BLOCK 4:\n[audit.invariants]\n# BLOCK 5:\n[closing.seal]\n",                              // | || [A.4] T2B_T3    ||
        );                                                                                                           // | || [A.4] T2B_TE    ||
        let mut r_t = CheckReport::default();                                                                        // | || [A.4] T2B_RT    ||
        audit_toml_content(Path::new("track.toml"), bad_track.as_bytes(), &mut r_t);                                 // | || [A.4] T2B_CT    ||
        assert_eq!(r_t.verdict(), T4Verdict::Rollback);                                                              // | || [A.4] T2B_AT1   ||
        let bad_cargo = concat!(                                                                                     // | || [A.4] T2B_C0    ||
            "# BLOCK 1:\n# @version       0.2.0-dev\n# BLOCK 2:\n[package]\n",                                       // | || [A.4] T2B_C1    ||
            "name = \"omnicheck\"\nversion = \"0.1.3\"\n# BLOCK 3:\n",                                               // | || [A.4] T2B_C2    ||
            "# BLOCK 4:\n[package.metadata.audit]\n# BLOCK 5:\n[package.metadata.closing]\n",                        // | || [A.4] T2B_C3    ||
        );                                                                                                           // | || [A.4] T2B_CE    ||
        let mut r_c = CheckReport::default();                                                                        // | || [A.4] T2B_RC    ||
        audit_toml_content(Path::new("Cargo.toml"), bad_cargo.as_bytes(), &mut r_c);                                 // | || [A.4] T2B_CC    ||
        assert_eq!(r_c.verdict(), T4Verdict::Rollback);                                                              // | || [A.4] T2B_AC    ||
        let bad_b1 = concat!(                                                                                        // | || [A.4] T2B_B0    ||
            "# BLOCK 1:\n[schema]\nid = \"omnicode.demo\"\nname = \"demo\"\n",                                       // | || [A.4] T2B_B1    ||
            "version = \"0.1.3-dev\"\ninterface_rev = \"Rev 5\"\n",                                                  // | || [A.4] T2B_B2    ||
            "passivity = \"wx_safe\"\ntablet_pair = \"demo.tablet\"\n",                                              // | || [A.4] T2B_B3    ||
            "# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n[audit.invariants]\n# BLOCK 5:\n[closing.seal]\n",                  // | || [A.4] T2B_B4    ||
        );                                                                                                           // | || [A.4] T2B_BE    ||
        let mut r_b1 = CheckReport::default();                                                                       // | || [A.4] T2B_RB    ||
        audit_toml_content(Path::new("b1_leak.toml"), bad_b1.as_bytes(), &mut r_b1);                                 // | || [A.4] T2B_CB    ||
        assert_eq!(r_b1.verdict(), T4Verdict::Rollback);                                                             // | || [A.4] T2B_AB1   ||
        assert!(r_b1.issues.iter().any(|i| i.message.contains("pure `#` comments only")));                           // | || [A.4] T2B_AB2   ||
        let root_deps = concat!(                                                                                     // | || [A.4] T2B_R0    ||
            "# BLOCK 1:\n# @version       0.1.3-dev\n# BLOCK 2:\n",                                                  // | || [A.4] T2B_R1    ||
            "# @intake_posture deps=Workspace+Crate(rustyline@18.0.1) | zero_deps=false\n",                          // | || [A.4] T2B_R2    ||
            "[package]\nname = \"omnicode_workspace\"\nversion = \"0.1.3\"\n",                                       // | || [A.4] T2B_R3    ||
            "[dependencies]\nrustyline = \"18.0.1\"\n# BLOCK 3:\n",                                                  // | || [A.4] T2B_R4    ||
            "# BLOCK 4:\n[package.metadata.audit]\n# BLOCK 5:\n[package.metadata.closing]\n",                        // | || [A.4] T2B_R5    ||
        );                                                                                                           // | || [A.4] T2B_RE    ||
        let mut r_rok = CheckReport::default();                                                                      // | || [A.4] T2B_ROK   ||
        audit_toml_content(Path::new("Cargo.toml"), root_deps.as_bytes(), &mut r_rok);                               // | || [A.4] T2B_CROK  ||
        assert!(!r_rok.issues.iter().any(|i| i.message.contains("Forbidden dependency entry")));                     // | || [A.4] T2B_AROK  ||
        let mut r_td = CheckReport::default();                                                                       // | || [A.4] T2B_RTD   ||
        let trk_p = Path::new("omnicode/<TRACK 0> : {Substrate}/Cargo.toml");                                        // | || [A.4] T2B_TP    ||
        audit_toml_content(trk_p, root_deps.as_bytes(), &mut r_td);                                                  // | || [A.4] T2B_CTD   ||
        assert!(r_td.issues.iter().any(|i| i.message.contains("Forbidden dependency entry")));                       // | || [A.4] T2B_ATD   ||
        let und = root_deps.replace("zero_deps=false", "zero_deps=true");                                            // | || [A.4] T2B_UND   ||
        let mut r_un = CheckReport::default();                                                                       // | || [A.4] T2B_RUN   ||
        audit_toml_content(Path::new("Cargo.toml"), und.as_bytes(), &mut r_un);                                      // | || [A.4] T2B_CUN   ||
        assert!(r_un.issues.iter().any(|i| i.message.contains("Forbidden dependency entry")));                       // | || [A.4] T2B_AUN   ||
        let dev = format!("{root_deps}\n[dev-dependencies]\nfoo = \"1.0\"\n");                                       // | || [A.4] T2B_DEV   ||
        let mut r_dv = CheckReport::default();                                                                       // | || [A.4] T2B_RDV   ||
        audit_toml_content(Path::new("Cargo.toml"), dev.as_bytes(), &mut r_dv);                                      // | || [A.4] T2B_CDV   ||
        assert!(r_dv.issues.iter().any(|i| i.message.contains("inside [dev-dependencies]")));                        // | || [A.4] T2B_ADV   ||
    }                                                                                                                // | || [A.4] T2B_END   ||
    /**
     * Section 2 (`Never Fail`) inline test rejecting duplicate `BLOCK N:` outside strings.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when active duplicate banners rollback while banners inside `"""..."""` pass cleanly.
     *
     * # Panics & Invariants
     * Panics via `assert!` if duplicate banner detection leaks or false-positives in strings.
     *
     * # Diagnostic & DAR Codes
     * Locks `[E-LANG-0401 | Tryte5 244/0xF4 Rollback]` duplicate structural banner guard.
     */                                                                                                              // | || [A.4] DOC_T2C   ||
    #[test]                                                                                                          // | || [A.4] T2C_AT    ||
    fn test_toml_sec2_rejects_duplicate_block_banners_outside_multiline() {                                          // | || [A.4] T2C_FN    ||
        let dup_b3 = concat!(                                                                                        // | || [A.4] T2C_S0    ||
            "# BLOCK 1:\n# @project OmniCode\n# @author CreativeWorkzStudio\n",                                      // | || [A.4] T2C_S1    ||
            "# @version 0.1.3-dev\n# @interface_rev Rev 5\n# BLOCK 2:\n[schema]\n",                                  // | || [A.4] T2C_S2    ||
            "id = \"omnicode.test.dup\"\nname = \"dup\"\nlayer = \"data\"\nrank = 0\n",                              // | || [A.4] T2C_S3    ||
            "version = \"0.1.3-dev\"\ninterface_rev = \"Rev 5\"\n# BLOCK 3:\n# BLOCK 3:\n",                          // | || [A.4] T2C_S4    ||
            "note = \"\"\"\n# BLOCK 3:\n\"\"\"\n# BLOCK 4:\n[audit.invariants]\n",                                   // | || [A.4] T2C_S5    ||
            "zero_deps = true\n# BLOCK 5:\n[closing.seal]\nt4_state = \"+1:PROCEED\"\n",                             // | || [A.4] T2C_S6    ||
        );                                                                                                           // | || [A.4] T2C_SE    ||
        let mut r_dup = CheckReport::default();                                                                      // | || [A.4] T2C_RD    ||
        audit_toml_content(Path::new("dup.toml"), dup_b3.as_bytes(), &mut r_dup);                                    // | || [A.4] T2C_CD    ||
        assert!(r_dup.issues.iter().any(|i| i.message.contains("Duplicate structural banner")));                     // | || [A.4] T2C_AD    ||
        let clean = dup_b3.replacen("# BLOCK 3:\n# BLOCK 3:\n", "# BLOCK 3:\n", 1);                                  // | || [A.4] T2C_CL    ||
        let mut r_ok = CheckReport::default();                                                                       // | || [A.4] T2C_RO    ||
        audit_toml_content(Path::new("ok.toml"), clean.as_bytes(), &mut r_ok);                                       // | || [A.4] T2C_CO    ||
        assert!(!r_ok.issues.iter().any(|i| i.message.contains("Duplicate structural banner")));                     // | || [A.4] T2C_AO    ||
    }                                                                                                                // | || [A.4] T2C_END   ||
    /**
     * Section 3 (`Invariants`) inline test checking rich native TOML constructs & bad braces.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when nested arrays, inline tables, and multiline strings pass while bad braces fail.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on any delimiter regression.
     *
     * # Diagnostic & DAR Codes
     * Locks `[E-LANG-0401 | Tryte5 244/0xF4 Rollback]` on unbalanced inline table braces.
     */                                                                                                              // | || [A.4] DOC_T3A   ||
    #[test]                                                                                                          // | || [A.4] T3A_AT    ||
    fn test_toml_sec3_invariants_full_native_toml_constructs_and_bad_inline_table() {                                // | || [A.4] T3A_FN    ||
        let rich = sample_toml(concat!(                                                                              // | || [A.4] T3A_R0    ||
            "[schema]\nid = 'omnicode.v020.rich'\nname = 'rich_native_#0'\n",                                        // | || [A.4] T3A_R1    ||
            "version = '0.2.0-dev'\ninterface_rev = 'Rev 5'\npassivity = 'wx_safe'\n",                               // | || [A.4] T3A_R2    ||
            "tablet_pair = 'rich.tablet'\nnotes = '''\n[dependencies]\nserde = \"1\"\n'''\n",                        // | || [A.4] T3A_R3    ||
            "[opening.envelope]\nbudget_bytes = 1_048_576\nlimb_mask = 0x0000_FFFF\n",                               // | || [A.4] T3A_R4    ||
            "flag_bits = 0b0000_1111\ncorridor = { min = 16, ideal = 64, max = 256 }\n",                             // | || [A.4] T3A_R5    ||
            "matrix = [\n  [1, 2],\n  [3, 4],\n]\ninline_rows = [\n",                                                // | || [A.4] T3A_R6    ||
            "  { tier = 'min', cap = 16 },\n  { tier = 'max', cap = 256 },\n]\n",                                    // | || [A.4] T3A_R7    ||
            "[audit.invariants]\n[closing.seal]\nt4_state = '+1:PROCEED'",                                           // | || [A.4] T3A_R8    ||
        ));                                                                                                          // | || [A.4] T3A_RE    ||
        let mut r_ok = CheckReport::default();                                                                       // | || [A.4] T3A_RO    ||
        audit_toml_content(Path::new("rich.toml"), rich.as_bytes(), &mut r_ok);                                      // | || [A.4] T3A_CO    ||
        assert_eq!(r_ok.verdict(), T4Verdict::Proceed, "{:?}", r_ok.issues);                                         // | || [A.4] T3A_AO    ||
        let bad_in = sample_toml("[opening.envelope]\ncorridor = { min = 16, max = 256");                            // | || [A.4] T3A_BI    ||
        let mut r_bad = CheckReport::default();                                                                      // | || [A.4] T3A_RB    ||
        audit_toml_content(Path::new("bad_inline.toml"), bad_in.as_bytes(), &mut r_bad);                             // | || [A.4] T3A_CB    ||
        assert_eq!(r_bad.verdict(), T4Verdict::Rollback);                                                            // | || [A.4] T3A_AB1   ||
        assert!(r_bad.issues.iter().any(|i| i.message.contains("inline table braces")));                             // | || [A.4] T3A_AB2   ||
    }                                                                                                                // | || [A.4] T3A_END   ||
    /**
     * Section 3 (`Invariants`) inline test proving multiline strings do not leak `[dependencies]`.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `"""` multiline string hides `[dependencies]` cleanly on `Cargo.toml`.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if string shielding fails.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` with zero false `[E-LANG-0402]` dependency errors.
     */                                                                                                              // | || [A.4] DOC_T3B   ||
    #[test]                                                                                                          // | || [A.4] T3B_AT    ||
    fn test_toml_sec3_invariants_multiline_string_does_not_leak_deps() {                                             // | || [A.4] T3B_FN    ||
        let mut r = CheckReport::default();                                                                          // | || [A.4] T3B_R     ||
        let body = concat!(                                                                                          // | || [A.4] T3B_B0    ||
            "[package]\ndesc = \"\"\"\\\n[dependencies]\nline2\"\"\"\n",                                             // | || [A.4] T3B_B1    ||
            "[dependencies]\n[package.metadata.audit]\n[package.metadata.closing]",                                  // | || [A.4] T3B_B2    ||
        );                                                                                                           // | || [A.4] T3B_BE    ||
        let ok = sample_toml(body);                                                                                  // | || [A.4] T3B_OK    ||
        audit_toml_content(Path::new("Cargo.toml"), ok.as_bytes(), &mut r);                                          // | || [A.4] T3B_CL    ||
        assert_eq!(r.verdict(), T4Verdict::Proceed);                                                                 // | || [A.4] T3B_A1    ||
    }                                                                                                                // | || [A.4] T3B_END   ||
    /**
     * Section 4 (`Emergence`) inline test verifying `python_allowed = true`, Proof & `0x04`.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `python_allowed = true` rolls back, self-audit passes, and `0x04` commits cleanly.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on any guard or Commit Law regression.
     *
     * # Diagnostic & DAR Codes
     * Verifies `[E-LANG-0402]` rollback and clean `+1:PROCEED` `0x04` baton release.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_toml_sec4_emergence_python_allowed_and_proof_commit() {                                                  // | || [A.4] T4_FN     ||
        let mut r = CheckReport::default();                                                                          // | || [A.4] T4_R      ||
        let bad = sample_toml("[track]\npython_allowed = true\n[audit.invariants]\n[closing.seal]");                 // | || [A.4] T4_B      ||
        audit_toml_content(Path::new("track.toml"), bad.as_bytes(), &mut r);                                         // | || [A.4] T4_CL     ||
        assert_eq!(r.verdict(), T4Verdict::Rollback);                                                                // | || [A.4] T4_A1     ||
        assert!(toml_self_audit().is_ok());                                                                          // | || [A.4] T4_SA     ||
        let ps = toml_verify_proof_sheet();                                                                          // | || [A.4] T4_PS     ||
        let card = toml_verify_flight_card();                                                                        // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_toml_verify_ready());                                                                             // | || [A.4] T4_RD     ||
        assert_eq!(commit_toml_verify_baton(&card), Ok(TOML_VERIFY_BATON_BIT));                                      // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `TomlVerifyProofSheet` evaluating Sec 1..Sec 4 once (`1x`) & releasing `0x04`.      | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `toml/mod.rs` verify `toml::verify` in O(1) without cascading re-evaluations.                  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `toml_verify_flight_card` and `is_toml_verify_ready`.                        | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `toml_verify_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `toml::verify` criteria once (`1x`) and synthesizes a 16-byte [`TomlVerifyProofSheet`].
 *
 * # Arguments
 * None (evaluates downward seals and [`toml_self_audit`] in a single pass).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`TomlVerifyProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x04` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 404` (`[E-LANG-0404 | Tryte5 243/0xF3 Halt]`) on failure.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn toml_verify_proof_sheet() -> TomlVerifyProofSheet {                                                           // | || [A.5] FN_PS     ||
    let s1: i8 = if TOML_TYPES_SEALED == 1 && TOML_SCAN_SEALED == 1                                                  // | || [A.5] PS_S1A    ||
        && TOML_VERIFY_INTERFACE_REV == 5                                                                            // | || [A.5] PS_S1B    ||
    { 1 } else { -2 };                                                                                               // | || [A.5] PS_S1E    ||
    let s2: i8 = if toml_self_audit().is_ok() { 1 } else { -2 };                                                     // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 {                                                                                        // | || [A.5] PS_S3A    ||
        eval_toml_verify_status(TOML_VERIFY_INTERFACE_REV, true) as i8                                               // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3E    ||
    let s4: i8 = if s1 == 1 && s2 == 1 && TOML_VERIFY_SEALED == 1 { s3 } else { -2 };                                // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let validity: i8 = if s1 == 1 && s2 == 1 { 1 } else { -2 };                                                      // | || [A.5] PS_VAL    ||
    let soundness: i8 = if t4 >= 1 { 1 } else if t4 == 0 { 0 } else { -1 };                                          // | || [A.5] PS_SND    ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if s1 >= 0 { mask |= 0x0001; }                                                                                   // | || [A.5] PS_M1     ||
    if s2 >= 0 { mask |= 0x0002; }                                                                                   // | || [A.5] PS_M2     ||
    if s3 >= 0 { mask |= 0x0004; }                                                                                   // | || [A.5] PS_M3     ||
    if s4 >= 0 { mask |= 0x0008; }                                                                                   // | || [A.5] PS_M4     ||
    let esc: u16 = if t4 < 0 { 404 } else { 0 };                                                                     // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_E0     ||
        (TOML_VERIFY_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                            // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    TomlVerifyProofSheet {                                                                                           // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RETE   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Proves every TOML table, firewall & parity check works honestly before release.        : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks 7 compile-time calipers, `toml_self_audit`, 8 inline tests & 16B Proof.    : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B TOML verify leaf (`0x04`) `rust_audit.lib` bench releasing      : || [A.6] ENGINE    ||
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
// || | - [C.1] [PLAY]    Readiness & Card : `toml_verify_flight_card` & `is_toml_verify_ready`.                        | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] Double-Rail/T5   : `project_toml_verify_rail` & `project_toml_verify_tryte5`.                 | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  Earned Baton     : `TOML_VERIFY_SEALED = 1` & Proof Card reconciliation (`0x04`).             | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  Commit Gate      : `can_commit_toml_verify` & `commit_toml_verify_baton`.                     | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] 4 States & 3rd   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live Readiness & 12B Flight Card Synthesizer | Z=0 PLAY ]--------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12B `TomlVerifyFlightCard` via 1x `toml_verify_proof_sheet` & exposes leaf readiness.   | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero double-eval: Flight Card reads `ProofSheet` once (`1x`) and maps its verdict onto both rails.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only constructors returning exact 12B POD and boolean readiness predicate.                    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `toml_verify_flight_card` & `is_toml_verify_ready` ([MIN/REQ]) ]----------------------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: 1x Flight Card & Readiness Predicate ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes the 12-byte [`TomlVerifyFlightCard`] by evaluating [`toml_verify_proof_sheet`]
 * once (`1x`).
 *
 * # Arguments
 * None (evaluates Block 4 `toml_verify_proof_sheet()` once cleanly).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`TomlVerifyFlightCard`] carrying `baton_mask`, `dar_code`,
 * CPI-/SI rails, `leaf_index = 3`, and zero `reserved`.
 *
 * # Panics & Invariants
 * Single-pass zero-heap synthesis avoiding double evaluation of Block 4 checks; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Valid proof -> `baton_mask = 0x04`, `dar_code = 0`, `macro_cpi = +1`, `micro_si = +1`
 * - Self-audit halt -> `dar_code = 404` (`[E-LANG-0404 | Tryte5 243/0xF3 Halt]`)
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn toml_verify_flight_card() -> TomlVerifyFlightCard {                                                           // | || [C.1] FN_FC     ||
    let ps = toml_verify_proof_sheet();                                                                              // | || [C.1] FC_PS     ||
    TomlVerifyFlightCard {                                                                                           // | || [C.1] FC_0      ||
        baton_mask: if ps.earned_baton != 0 { TOML_VERIFY_BATON_BIT } else { 0 },                                    // | || [C.1] FC_1      ||
        dar_code: u32::from(ps.escalation_code),                                                                     // | || [C.1] FC_2      ||
        macro_cpi: if ps.validity > 0 { 1 } else { -2 },                                                             // | || [C.1] FC_3      ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_4      ||
        leaf_index: 3,                                                                                               // | || [C.1] FC_5      ||
        reserved: 0,                                                                                                 // | || [C.1] FC_6      ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `toml::verify` earns its `0x04` leaf baton cleanly.
 *
 * # Arguments
 * None (evaluates `toml_verify_proof_sheet()` once).
 *
 * # Returns
 * `true` when `earned_baton != 0`, else `false`.
 *
 * # Panics & Invariants
 * Non-destructive readiness check; never panics or writes disk.
 *
 * # Diagnostic & DAR Codes
 * Returns `false` whenever `[E-LANG-0404 | Tryte5 243/0xF3 Halt]` trips in Block 4.
 */                                                                                                                  // | || [C.1] DOC_RD    ||
#[must_use]                                                                                                          // | || [C.1] MU_RD     ||
pub fn is_toml_verify_ready() -> bool { toml_verify_proof_sheet().earned_baton != 0 }                              // ==| || [C.1] FN_RD     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail Label & Tryte5 Sentinel Projectors | Z=0 PROJECT ]-------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `TomlVerifyFlightCard` onto CPI-/SI Double-Rail labels & Tryte5 sentinel bytes.            | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Wing-7B TOML verifier telemetry aligned with Track 0 Tryte5 (`243..246`) & Double-Rail.       | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` matchers reverse-walking `Closing <-- Audit` over `(macro_cpi, micro_si)`.          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail & Tryte5 Projection Functions ([STD]) ]------------------------------------------------ | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: `project_toml_verify_rail` & `project_toml_verify_tryte5` ] - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects [`TomlVerifyFlightCard`] onto its CPI-/SI Double-Rail status label.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`TomlVerifyFlightCard`].
 *
 * # Returns
 * `"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"THROW:ROLLBACK"`, or `"TRIPWIRE:HALT"`.
 *
 * # Panics & Invariants
 * Pure `const fn` matching `(card.macro_cpi, card.micro_si)`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps `-2` -> `[E-LANG-0404 | Tryte5 243/0xF3 Halt]`, `-1` ->
 * `[E-LANG-0401 | Tryte5 244/0xF4 Rollback]`, `0` -> `[W-LANG-0403 | Tryte5 245/0xF5 Await]`.
 */                                                                                                                  // | || [C.2] DOC_RL    ||
#[must_use]                                                                                                          // | || [C.2] MU_RL     ||
pub const fn project_toml_verify_rail(card: &TomlVerifyFlightCard) -> &'static str {                                 // | || [C.2] FN_RL     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] RL_MT     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] RL_1      ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] RL_2      ||
        (_, -1) => "THROW:ROLLBACK",                                                                                 // | || [C.2] RL_3      ||
        _ => "TRIPWIRE:HALT",                                                                                        // | || [C.2] RL_4      ||
    }                                                                                                                // | || [C.2] RL_MTE    ||
}                                                                                                                    // | || [C.2] FN_RLE    ||
/**
 * Projects [`TomlVerifyFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`TomlVerifyFlightCard`].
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
pub const fn project_toml_verify_tryte5(card: &TomlVerifyFlightCard) -> u8 {                                         // | || [C.2] FN_T5     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { Tryte5Trunk::Halt.as_u8() }                                      // | || [C.2] T5_H      ||
    else if card.micro_si == -1 { Tryte5Trunk::Rollback.as_u8() }                                                    // | || [C.2] T5_R      ||
    else if card.micro_si == 0 { Tryte5Trunk::Await.as_u8() }                                                        // | || [C.2] T5_A      ||
    else { Tryte5Trunk::Proceed.as_u8() }                                                                          // ==| || [C.2] T5_P      ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Earned Leaf Baton Seal (`0x04`) | Z=0 RECORD ]------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes compile-time sealed baton `TOML_VERIFY_SEALED = 1` consumed by `toml/mod.rs`.             | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Enables O(1) earned-baton interlocking across Wing-7B `toml/` without recursive runtime audits.     | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Single `pub const u32` locked by Block 4 `A.5` and verified by `toml/mod.rs` `A.1`.                 | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Compile-Time Earned Baton Lock ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] BATON   ||
// || | - - [ Group C.3.1.a: `TOML_VERIFY_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Compile-time earned baton seal confirming Wing-7B `toml::verify` (`0x04`) stands sealed.
 *
 * # Value & Invariants
 * Fixed at `1` after Block 4 static calipers verify downward `TOML_TYPES_SEALED == 1`,
 * `TOML_SCAN_SEALED == 1`, and 12B/16B PODs; read by `toml/mod.rs` in O(1).
 *
 * # Diagnostic & DAR Codes
 * Any non-`1` drift halts downstream compile-time assertions and
 * `[E-LANG-0404 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_SL    ||
pub const TOML_VERIFY_SEALED: u32 = 1;                                                                             // ==| || [PIN] SEALED=1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate | Z=0 COMMIT ]---------------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Releases `TOML_VERIFY_BATON_BIT` (`0x04`) strictly when `card` clears Commit Law invariants.        | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses to release a baton when padding, leaf ordinal, or T4 state drifts (`-1`/`-2`).              | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_toml_verify` pure predicate gating `commit_toml_verify_baton`.                          | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Release ([MIN/REQ]) ]------------------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: `can_commit_toml_verify` & `commit_toml_verify_baton` ] - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release baton `0x04`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`TomlVerifyFlightCard`].
 *
 * # Returns
 * `true` strictly when `baton_mask == 0x04`, `dar_code == 0`, `macro_cpi > 0`,
 * `micro_si >= 0`, `leaf_index == 3`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Pure `const fn` gating [`commit_toml_verify_baton`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal maps to `[E-LANG-0404 | Tryte5 243/0xF3 Halt]` in [`commit_toml_verify_baton`].
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_toml_verify(card: &TomlVerifyFlightCard) -> bool {                                           // | || [C.4] FN_CAN    ||
    TOML_VERIFY_SEALED == 1 && card.baton_mask == TOML_VERIFY_BATON_BIT && card.dar_code == 0                        // | || [C.4] CAN_1     ||
        && card.macro_cpi > 0 && card.micro_si >= 0 && card.leaf_index == 3 && card.reserved == 0                  // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_toml_verify`] before releasing `TOML_VERIFY_BATON_BIT`
 * (`0x04`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`TomlVerifyFlightCard`] seeking leaf baton release.
 *
 * # Returns
 * `Ok(TOML_VERIFY_BATON_BIT)` (`0x04`) when all Commit Law invariants pass cleanly.
 *
 * # Errors
 * Returns `Err("E-LANG-0404")` whenever [`can_commit_toml_verify`] returns `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal emits `[E-LANG-0404 | Tryte5 243/0xF3 Halt]` (`DIAG_LANG_TOML_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_toml_verify_baton(card: &TomlVerifyFlightCard) -> Result<u32, &'static str> {                    // | || [C.4] FN_CMT    ||
    if can_commit_toml_verify(card) { Ok(TOML_VERIFY_BATON_BIT) } else { Err("E-LANG-0404") }                      // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes TOML verification cleanly so Cargo, Track & schema contracts stay trustworthy.  : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Exposes `audit_toml_content*`, X-parity, `toml_self_audit` & `0x04` baton seal.  : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B TOML verify (`0x04`) leaf closing with 12B/16B PODs & witness.  : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=operational | t4_state=+1:PROCEED | t4_positions=4       : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ double_rail=true | proof_bound=true | commit_mode=pass_on | witness_states=4 | no_leak=true: || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ audience=tri | schema_tier=standard | third_key=true | subsections=4 | groups=4            : || [C.5] CONTR_3   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Manifest tables, firewall & X-parity clear `0x04` baton cleanly.           : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Advisory TOML class posture resting calmly at `0:AWAIT`.                   : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : TOML schema, dep firewall, or parity defect isolated cleanly.              : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Lower seal or self-audit trip stops fail-closed (`E-LANG-0404`).           : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Song of Solomon 1:1 (open:WEB) [C72.46[-0+-0]]                                           : || [C.5] 3RD_KEY   ||
// ||   :   "The Song of songs, which is Solomon's. Beloved"                                                            : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
