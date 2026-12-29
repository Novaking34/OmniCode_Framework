// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7B TOML Auditor Types Leaf         | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/languages/traditional/toml/types.rs                             | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.languages.traditional.toml.types                    | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.traditional.toml                                   | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7B (`0x0008`) - TOML Auditor Types, Manifest Flavors & DAR Constants (`0x01`)       | || [M.2] LAYER     ||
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
// || | @role          Define TOML Auditor Identity, Manifest Contract Flags, Scan PODs & `DIAG_LANG_TOML_*` Codes      | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7B TOML Types Leaf)                          | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(1) stack POD contracts & `16B` Proof Sheet across `Cargo.toml`, `track.toml` & data tables     | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x01 (types) | IDEAL=Zero-Dep TOML v1 | MAX=All Track TOML Manifests        | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: toml/mod.rs | below: Rungs 1..6 (`0x007F`) | out: toml/scan.rs, toml/verify.rs           | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Strict downward DAG over Rungs 1..6 (`0x007F`); zero external TOML parser crates.             | || [M.6] INVAR 2   ||
// || |                3. Pins `TOML_AUDITOR_ID`, `TomlManifestFlavor`, `TomlScanOutcome`, and `DIAG_LANG_TOML_*`.      | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 2 Kings 7:16                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "And the people went out, and spoiled the tents of the Syrians. So a measure of fine flour was sold for a   : || [Z:-1] KJV_TXT  ||
// ||   :    shekel, and two measures of barley for a shekel, according to the word of the LORD."                       : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Galatians 1:13                                                                                 : || [Z:-1] WEB (+1) ||
// ||   :   "For you have heard of my way of living in time past in the Jews' religion, how that beyond measure I       : || [Z:-1] WEB_TXT  ||
// ||   :    persecuted the assembly of God, and ravaged it."                                                           : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C40.3[---0-]] (2 Kings 7:16) | [C119.153[0++--]] (Galatians 1:13) dual-witness coordinates    : || [Z:-1] ANCHOR   ||
// ||   : @principle     Exact TOML manifest types hold every table key and dependency firewall in honest measure       : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:18ab194dbf5ee38634410a28:561c143ece2a980361e7687f4cedf5ab441e38c9570f4d43      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Names the ledger checklists for `.toml` project and config manifests -- balanced     : || [M.8] HUMAN     ||
// ||   :     table brackets, zero hidden third-party crates, and clear Block 4/5 records.                              : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Centralizes `TOML_AUDITOR_ID`, `TomlManifestKind`, `TomlScanOutcome`, and      : || [M.8] INTERMED  ||
// ||   :     `TomlBlockUnitKind` shared cleanly between `toml::scan` and `toml::verify`.                               : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Wing-7B TOML types leaf (`0x01`) binding `DIAG_LANG_TOML_*`           : || [M.8] ENGINE    ||
// ||   :     (`0401..0404`), 12B FlightCard & 16B ProofSheet PODs strictly downward over Rungs `1..6` (`0x007F`).      : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, TOML contract taxonomy, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.     : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | TOML Types & Manifest Ontology    | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Doc | O.2 Firewall | O.3 Pins | O.4 PODs | O.5 Model | O.6 Gate                 || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & TOML Types Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Wing-7B TOML types leaf (`0x01`) pinning flags, findings & PODs.                  | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc      : Closed inner module rustdoc mapping TOML manifest types & DAR codes. | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Firewall   : Admits Rung 1 `error`, Rung 3 `core`, Rung 6 `FRAMEWORK_SEALED`.     | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable Leaf Pins : Rev 5, leaf baton `0x01`, `TOML_AUDITOR_ID` & `TOML_TYPES_MODULE_ID`.| || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Manifest & POD Types: `TomlLeafStatus`, `TomlManifestFlags`, `TomlScanOutcome`, 12B/16B.   | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Multi-Line Rustdoc Header | Z=0 THRESHOLD ]-----------------------------------------------------+ || [O.1] CRATE_DOC ||
// || | DOC: WHAT - Documents Wing-7B TOML types leaf (`0x01`), manifest flags, scan findings & DAR code bindings.      | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps TOML data contracts cleanly typed before `toml::scan` or `toml::verify` touches lines.        | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A inner module rustdoc before `// | ||` rail (`<= 96` cols, zero rail pollution).     | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: `toml::types` Crate Module Docstring ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Wing-7B TOML types leaf (`0x01`) defining manifest flag aggregates, scan finding kinds,
 * scalar unquoting, semver base helpers, and zero-padding Flight/Proof PODs.
 *
 * # Architectural Role
 * Sits strictly beneath `toml::scan` (`0x02`), `toml::verify` (`0x04`), and `toml/mod.rs`
 * (`0x0008`), grounding native zero-dependency TOML auditing on Rung 1 coded DAR tickets.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0401 | Tryte5 244/0xF4 Rollback]`: `DIAG_LANG_TOML_SYNTAX_OR_KEY`
 * - `[E-LANG-0402 | Tryte5 244/0xF4 Rollback]`: `DIAG_LANG_TOML_CARGO_POLICY`
 * - `[W-LANG-0403 | Tryte5 245/0xF5 Await]`: `DIAG_LANG_TOML_CLASS_DRIFT`
 * - `[E-LANG-0404 | Tryte5 243/0xF3 Halt]`: `DIAG_LANG_TOML_SELF_AUDIT_HALT`
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward Firewall Imports (Rungs 1..6 Only) | Z=0 FIREWALL ]-------------------------------------------+ || [O.2] IMPORTS   ||
// || | DOC: WHAT - Imports `FRAMEWORK_SEALED`, `DataPairIdentity`, `strip_unquoted_hash` & `DIAG_LANG_TOML_*`.         | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Prevents upward or sibling cycles into `scan`, `verify`, `cmake`, or Rung 8 `track`.                | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Named imports strictly from `crate::auditors::framework`, `crate::core`, and `crate::error`.        | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Approved Downward Crate Imports ([MIN/REQ]) ]------------------------------------------------------ | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Rung 1..6 Types & Diagnostic Presets ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use crate::auditors::framework::FRAMEWORK_SEALED;                                                                    // | || [O.2] USE_FW    ||
use crate::core::{DataPairIdentity, strip_unquoted_hash};                                                            // | || [O.2] USE_CORE  ||
pub use crate::error::{                                                                                              // | || [O.2] USE_DIAG0 ||
    DIAG_LANG_TOML_CARGO_POLICY, DIAG_LANG_TOML_CLASS_DRIFT, DIAG_LANG_TOML_SELF_AUDIT_HALT,                         // | || [O.2] USE_DIAG1 ||
    DIAG_LANG_TOML_SYNTAX_OR_KEY, OmniDiagCode, Tryte5Trunk,                                                         // | || [O.2] USE_DIAG2 ||
};                                                                                                                 // ==| || [O.2] USE_DIAGE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Leaf Revision, Baton Bit & Identity Pins | Z=0 PINS ]----------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x01`, `TOML_AUDITOR_ID`, and `TOML_TYPES_MODULE_ID`.                      | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Preserves exact canonical `TOML_AUDITOR_ID` registered in `ACTIVE_AUDITORS` (`18`).                 | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Compile-time constants pinned statically in Block 4 `A.1` calipers.                                 | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Immutable Revision, Leaf Baton & Module Identifiers ([MIN/REQ]) ]---------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Rev 5, Baton `0x01` & Module Identity Constants ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Interface revision pin locked to Rev 5 for Wing-7B `toml::types`.
 *
 * # Value & Invariants
 * Fixed at `5`; mismatched revisions trigger `TomlLeafStatus::Halt` in Block 3.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0404 | Tryte5 243/0xF3 Halt]`: Revision drift halts leaf commit gate.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const TOML_TYPES_INTERFACE_REV: u32 = 5;                                                                       // ==| || [PIN] REV=5     ||
/**
 * Intra-capsule baton bit earned by `toml::types` (`0x01`) within `0x07` TOML closure.
 *
 * # Value & Invariants
 * Bit `0x01` OR-combined with `toml::scan` (`0x02`) and `toml::verify` (`0x04`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0404 | Tryte5 243/0xF3 Halt]`: Withheld whenever Proof Sheet validity drops.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const TOML_TYPES_BATON_BIT: u32 = 0x01;                                                                        // ==| || [PIN] BIT=0x01  ||
/**
 * Canonical module identifier for the Wing-7B TOML types leaf.
 *
 * # Value & Invariants
 * Matches Block 1 `@id`; verified non-empty in Block 4 static calipers.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0404 | Tryte5 243/0xF3 Halt]`: Empty identifier fails hub roster audit.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const TOML_TYPES_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.auditors.toml.types";                  // ==| || [PIN] MOD_ID    ||
/**
 * Canonical auditor identifier registered in `ACTIVE_AUDITORS` for native TOML auditing.
 *
 * # Value & Invariants
 * Fixed backward-compatible identity string re-exported verbatim by `toml/mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0404 | Tryte5 243/0xF3 Halt]`: Identity mismatch breaks Track 7 registry parity.
 */                                                                                                                  // | || [O.3] DOC_AID   ||
pub const TOML_AUDITOR_ID: &str = "omnicode.track7.validator.omnicheck.auditors.toml";                             // ==| || [PIN] AUD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: TOML Leaf Status, Manifest Flags, Findings & 12B/16B PODs | Z=0 ONTOLOGY ]-----------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `TomlLeafStatus`, `TomlManifestFlags`, `TomlScanOutcome`, 12B Flight & 16B Proof PODs.      | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Gives `toml::scan` a pure read-only carrier separate from `CheckReport` emission in `toml::verify`. | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` PODs locked strictly to `12` and `16` bytes in Block 4 `A.1` calipers.                 | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: T4 Enum, Manifest Aggregate, Scan Finding & POD Records ([STD]) ]---------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Status Enum, Flag Carriers, 12B Card & 16B Proof Sheet ] - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 status enum for Wing-7B `toml` leaf verification (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: All TOML leaf checks passed cleanly.
 * - `Await (0)`: Standby or advisory class-drift state resting calmly.
 * - `Rollback (-1)`: Recoverable TOML manifest or policy violation isolated.
 * - `Halt (-2)`: Revision, framework seal, or self-audit tripwire failed closed.
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` single-byte signed discriminant (`1`, `0`, `-1`, `-2`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0404 | Tryte5 243/0xF3 Halt]`: Maps directly to `Halt (-2)`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum TomlLeafStatus {                                                                                            // | || [O.4] ST_DEF    ||
    /**
     * Positive `+1:PROCEED` leaf verdict: all checks passed cleanly.
     */                                                                                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Balanced `0:AWAIT` leaf verdict: standby or advisory posture resting cleanly.
     */                                                                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Reject `-1:ROLLBACK` leaf verdict: recoverable TOML rule violation isolated.
     */                                                                                                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Fail-closed `NULL:HALT` leaf verdict (`-2`): hard invariant tripwire tripped.
     */                                                                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Observed presence and key-value maps of mandatory Block 1/2/4/5 TOML manifest tables.
 *
 * # Fields
 * - `has_schema_table` / `schema_kv`: `[schema]` presence and ordered `(key, value)` entries.
 * - `has_track_table` / `track_kv`: `[track]` presence and ordered `(key, value)` entries.
 * - `has_package_table` / `pkg_kv`: `[package]` presence and ordered `(key, value)` entries.
 * - `block1_toml_line`: First active non-comment TOML line leaked inside Block 1, if any.
 * - `seal_t4_state`: Optional `t4_state` value extracted from `[closing.seal]`.
 * - `has_audit_table` / `has_closing_table`: `[audit.*]` and `[closing.*]` presence flags.
 * - `has_pkg_audit` / `has_pkg_closing`: Cargo `[package.metadata.{audit,closing}]` flags.
 * - `saw_python_false`: `true` when `[track]` declares `python_allowed = false`.
 * - `explicit_zero_deps_false`: `true` when `@intake_posture` declares `zero_deps=false`.
 *
 * # Invariants
 * Pure read-only observation carrier constructed solely by `toml::scan`.
 *
 * # Diagnostic & DAR Codes
 * Graded by `toml::verify` into `DIAG_LANG_TOML_SYNTAX_OR_KEY`, `DIAG_LANG_TOML_CARGO_POLICY`,
 * and `DIAG_LANG_TOML_CLASS_DRIFT`.
 */                                                                                                                  // | || [O.4] DOC_MF    ||
#[derive(Clone, Debug, Default, PartialEq, Eq)]                                                                      // | || [O.4] MF_DRV    ||
pub struct TomlManifestFlags {                                                                                       // | || [O.4] MF_DEF    ||
    /**
     * `true` when a `[schema]` table header appeared in active TOML content.
     */                                                                                                              // | || [O.4] MF_F1     ||
    pub has_schema_table: bool,                                                                                      // | || [O.4] MF_HS     ||
    /**
     * Ordered `(key, unquoted_value)` entries captured inside `[schema]`.
     */                                                                                                              // | || [O.4] MF_F2     ||
    pub schema_kv: Vec<(String, String)>,                                                                            // | || [O.4] MF_SKV    ||
    /**
     * `true` when a `[track]` table header appeared in active TOML content.
     */                                                                                                              // | || [O.4] MF_F3     ||
    pub has_track_table: bool,                                                                                       // | || [O.4] MF_HT     ||
    /**
     * Ordered `(key, unquoted_value)` entries captured inside `[track]`.
     */                                                                                                              // | || [O.4] MF_F4     ||
    pub track_kv: Vec<(String, String)>,                                                                             // | || [O.4] MF_TKV    ||
    /**
     * `true` when a `[package]` table header appeared in active TOML content.
     */                                                                                                              // | || [O.4] MF_F5     ||
    pub has_package_table: bool,                                                                                     // | || [O.4] MF_HP     ||
    /**
     * Ordered `(key, unquoted_value)` entries captured inside `[package]`.
     */                                                                                                              // | || [O.4] MF_F6     ||
    pub pkg_kv: Vec<(String, String)>,                                                                               // | || [O.4] MF_PKV    ||
    /**
     * First 1-based active TOML line appearing inside Block 1 before Block 2, if any.
     */                                                                                                              // | || [O.4] MF_F7     ||
    pub block1_toml_line: Option<usize>,                                                                             // | || [O.4] MF_B1L    ||
    /**
     * Optional `t4_state` scalar read from `[closing.seal]`.
     */                                                                                                              // | || [O.4] MF_F8     ||
    pub seal_t4_state: Option<String>,                                                                               // | || [O.4] MF_T4     ||
    /**
     * `true` when `[audit]` or `[audit.*]` appeared in active TOML content.
     */                                                                                                              // | || [O.4] MF_F9     ||
    pub has_audit_table: bool,                                                                                       // | || [O.4] MF_HA     ||
    /**
     * `true` when `[closing]` or `[closing.*]` appeared in active TOML content.
     */                                                                                                              // | || [O.4] MF_F10    ||
    pub has_closing_table: bool,                                                                                     // | || [O.4] MF_HC     ||
    /**
     * `true` when `[package.metadata.audit]` appeared in `Cargo.toml`.
     */                                                                                                              // | || [O.4] MF_F11    ||
    pub has_pkg_audit: bool,                                                                                         // | || [O.4] MF_HPA    ||
    /**
     * `true` when `[package.metadata.closing]` appeared in `Cargo.toml`.
     */                                                                                                              // | || [O.4] MF_F12    ||
    pub has_pkg_closing: bool,                                                                                       // | || [O.4] MF_HPC    ||
    /**
     * `true` when `[track]` explicitly declared `python_allowed = false`.
     */                                                                                                              // | || [O.4] MF_F13    ||
    pub saw_python_false: bool,                                                                                      // | || [O.4] MF_PYF    ||
    /**
     * `true` when `@intake_posture` declared `zero_deps=false` on a workspace root manifest.
     */                                                                                                              // | || [O.4] MF_F14    ||
    pub explicit_zero_deps_false: bool,                                                                              // | || [O.4] MF_ZDF    ||
}                                                                                                                    // | || [O.4] MF_END    ||
/**
 * Categorized syntax and dependency-firewall findings captured by `toml::scan`.
 *
 * # Variants
 * - `Shebang`: Line-1 `#!` executable shebang violating W^X passive TOML discipline.
 * - `DuplicateBanner`: Duplicate `BLOCK N:` banner outside multiline strings.
 * - `MalformedArrayBrace`: Unbalanced inline-table braces inside a multiline TOML array.
 * - `MalformedTableHeader`: Unclosed or empty `[table]` / `[[array_table]]` header.
 * - `UnbalancedInlineBrace`: Unbalanced `{` / `}` inline-table braces on a key-value line.
 * - `ForbiddenDep`: External crate entry inside `[dependencies]` or `[dev-dependencies]`.
 * - `PythonAllowedTrue`: `[track]` declared `python_allowed` without `false`.
 *
 * # ABI & Memory Layout
 * `#[repr(u8)]` single-byte discriminant (`0..=6`).
 *
 * # Diagnostic & DAR Codes
 * Mapped by `toml::verify` onto `DIAG_LANG_TOML_SYNTAX_OR_KEY` (`0401`) and
 * `DIAG_LANG_TOML_CARGO_POLICY` (`0402`).
 */                                                                                                                  // | || [O.4] DOC_FK    ||
#[repr(u8)]                                                                                                          // | || [O.4] FK_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FK_DRV    ||
pub enum TomlScanFindingKind {                                                                                       // | || [O.4] FK_DEF    ||
    /**
     * Executable `#!` shebang on line 1 of a passive TOML manifest.
     */                                                                                                              // | || [O.4] FK_D1     ||
    Shebang = 0,                                                                                                     // | || [O.4] FK_1      ||
    /**
     * Duplicate `BLOCK N:` banner detected outside triple-quoted strings.
     */                                                                                                              // | || [O.4] FK_D2     ||
    DuplicateBanner = 1,                                                                                             // | || [O.4] FK_2      ||
    /**
     * Malformed inline-table braces inside an open TOML multiline array.
     */                                                                                                              // | || [O.4] FK_D3     ||
    MalformedArrayBrace = 2,                                                                                         // | || [O.4] FK_3      ||
    /**
     * Malformed `[table]` or `[[array]]` TOML section header.
     */                                                                                                              // | || [O.4] FK_D4     ||
    MalformedTableHeader = 3,                                                                                        // | || [O.4] FK_4      ||
    /**
     * Unbalanced `{` / `}` inline-table braces on an active key-value assignment.
     */                                                                                                              // | || [O.4] FK_D5     ||
    UnbalancedInlineBrace = 4,                                                                                       // | || [O.4] FK_5      ||
    /**
     * Forbidden dependency entry inside `[dependencies]` or `[dev-dependencies]`.
     */                                                                                                              // | || [O.4] FK_D6     ||
    ForbiddenDep = 5,                                                                                                // | || [O.4] FK_6      ||
    /**
     * `[track]` `python_allowed` setting other than `false`.
     */                                                                                                              // | || [O.4] FK_D7     ||
    PythonAllowedTrue = 6,                                                                                           // | || [O.4] FK_7      ||
}                                                                                                                    // | || [O.4] FK_END    ||
/**
 * Single line-located finding produced by `toml::scan` for coded emission by `toml::verify`.
 *
 * # Fields
 * - `line_no`: 1-based line number of the observed TOML defect.
 * - `kind`: Categorized [`TomlScanFindingKind`].
 * - `message`: Human-readable diagnostic explanation preserving exact legacy phrasing.
 *
 * # Invariants
 * Pure observation record with zero side effects on `CheckReport`.
 *
 * # Diagnostic & DAR Codes
 * Routed by `toml::verify` to `DIAG_LANG_TOML_SYNTAX_OR_KEY` or `DIAG_LANG_TOML_CARGO_POLICY`.
 */                                                                                                                  // | || [O.4] DOC_FND   ||
#[derive(Clone, Debug, PartialEq, Eq)]                                                                               // | || [O.4] FND_DRV   ||
pub struct TomlScanFinding {                                                                                         // | || [O.4] FND_DEF   ||
    /**
     * 1-based source line number where the finding occurred.
     */                                                                                                              // | || [O.4] FND_F1    ||
    pub line_no: usize,                                                                                              // | || [O.4] FND_LN    ||
    /**
     * Categorized finding kind determining the coded DAR ticket emitted by `toml::verify`.
     */                                                                                                              // | || [O.4] FND_F2    ||
    pub kind: TomlScanFindingKind,                                                                                   // | || [O.4] FND_KND   ||
    /**
     * Exact human-readable explanation message emitted onto `CheckReport`.
     */                                                                                                              // | || [O.4] FND_F3    ||
    pub message: String,                                                                                             // | || [O.4] FND_MSG   ||
}                                                                                                                    // | || [O.4] FND_END   ||
/**
 * Complete read-only observation bundle returned by `toml::scan`.
 *
 * # Fields
 * - `flags`: Extracted [`TomlManifestFlags`] across all active TOML tables.
 * - `findings`: Ordered list of line-located [`TomlScanFinding`] records.
 *
 * # Invariants
 * Pure read-only output carrier decoupling TOML scanning from report emission.
 *
 * # Diagnostic & DAR Codes
 * Consumed directly by `toml::verify::audit_toml_content_scoped`.
 */                                                                                                                  // | || [O.4] DOC_OUT   ||
#[derive(Clone, Debug, Default, PartialEq, Eq)]                                                                      // | || [O.4] OUT_DRV   ||
pub struct TomlScanOutcome {                                                                                         // | || [O.4] OUT_DEF   ||
    /**
     * Extracted table presence flags and key-value lists across active TOML sections.
     */                                                                                                              // | || [O.4] OUT_F1    ||
    pub flags: TomlManifestFlags,                                                                                    // | || [O.4] OUT_FLG   ||
    /**
     * Ordered list of line-located syntax and firewall findings observed during scan.
     */                                                                                                              // | || [O.4] OUT_F2    ||
    pub findings: Vec<TomlScanFinding>,                                                                              // | || [O.4] OUT_FND   ||
}                                                                                                                    // | || [O.4] OUT_END   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `toml::types` leaf readiness.
 *
 * # Fields
 * - `baton_mask`: Earned leaf baton (`0x01` when ready, else `0x00`).
 * - `dar_code`: Escalation subcode (`0` clean, `404` halt).
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `leaf_index` / `reserved`: Leaf ordinal (`1`) and zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0404 | Tryte5 243/0xF3 Halt]`: Emitted on halt card projection.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct TomlTypesFlightCard {                                                                                     // | || [O.4] FC_DEF    ||
    /**
     * Earned intra-capsule baton bitmask (`0x01` when ready, else `0x00`).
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
     * Leaf ordinal inside the TOML capsule (`1` for `types`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub leaf_index: u8,                                                                                              // | || [POD] LEAF      ||
    /**
     * Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized in `toml::types` Block 4.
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
pub struct TomlTypesProofSheet {                                                                                     // | || [O.4] PS_DEF    ||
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
     * Section 3 (`Invariants`) scalar/status gate verdict (`+1/0/-1/-2`).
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
// ||   : For Everyday Builders: Names every TOML manifest section clearly before any file rules run.                   : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Separates `TomlManifestFlags`, `TomlScanFinding`, and `DIAG_LANG_TOML_*` from    : || [O.5] INTERMED  ||
// ||   :   scanner loops and `CheckReport` emission across `toml/types`, `toml/scan`, and `toml/verify`.               : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B `rust_opening.lib` (`0x01`) pinning 12B/16B PODs, 7 finding     : || [O.5] ENGINE    ||
// ||   :   kinds, and downward `FRAMEWORK_SEALED == 1` interlock inside Static Hemisphere X ahead of Block 3.          : || [O.5] ENGINE+   ||
// ||   : @intake_posture class=rust_opening.lib | domain=toolchain | role=types_leaf | zero_deps=true | no_leak=true   : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | TOML Flag & Scalar Engine                | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Chambers: [B.0] Index | [B.1] Flag Lookups | [B.2] Scalar/Semver | [B.3] Status Gate | [B.4] Contract       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: BODY INDEX (class=rust_body.lib | B.1..B.4 | OPENING --> BODY --> AUDIT) | Z=0 INDEX ]-----------------+ || [REQ] B.0 INDEX ||
// || | - [B.1] [Square]   Flag Lookups    : `TomlManifestFlags::{kv_val,schema_val,track_val,pkg_val,into_identity}`.  | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Scalar & Semver : `unquote_toml_scalar` and `semver_base_xyz` pure helpers.                  | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Leaf Status Gate: `eval_toml_types_status` pure quad-state evaluator.                        | || [B.0] ITEM_3    ||
// || | - [B.4] [WHY]      Body Contract   : Tri-Audience WHY & `@body_contract` handoff to Block 4.                    | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Manifest Flag Key-Value Lookups & Pair Identity | Z=0 LOOKUPS ]-------------------------------+ || [B.1] LOOKUPS   ||
// || | DOC: WHAT - Implements reverse-order key lookups and `DataPairIdentity` conversion on `TomlManifestFlags`.      | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Preserves last-write-wins TOML table semantics and `.toml` <-> `.tablet` cross-pair parity.         | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Zero-mutation slice lookups plus consuming `into_identity` builder.                                 | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `TomlManifestFlags` Lookup & Identity Extraction Methods ([MIN/REQ]) ]----------------------------- | || [B.1.1] IMPL_MF ||
// || | - - [ Group B.1.1.a: `TomlManifestFlags` Key Lookup & `into_identity` ] - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
impl TomlManifestFlags {                                                                                             // | || [B.1] IMPL_0    ||
    /**
     * Looks up the latest unquoted value associated with `key` inside `kvs`.
     *
     * # Arguments
     * - `kvs`: Ordered `(key, value)` pairs captured from a single TOML table section.
     * - `key`: Exact TOML key identifier to search in reverse order.
     *
     * # Returns
     * `Some(&str)` for the most recent matching key, or `None` when absent.
     *
     * # Panics & Invariants
     * Pure read-only reverse slice scan; never panics or allocates.
     *
     * # Diagnostic & DAR Codes
     * - `[E-LANG-0401 | Tryte5 244/0xF4 Rollback]`: Drives required `[schema]` key presence checks.
     */                                                                                                              // | || [B.1] DOC_KV    ||
    #[must_use]                                                                                                      // | || [B.1] MU_KV     ||
    pub fn kv_val<'a>(kvs: &'a [(String, String)], key: &str) -> Option<&'a str> {                                   // | || [B.1] FN_KV     ||
        kvs.iter().rev().find(|(k, _)| k == key).map(|(_, v)| v.as_str())                                          // ==| || [B.1] KV_RET    ||
    }                                                                                                                // | || [B.1] FN_KVE    ||
    /**
     * Looks up the latest value for `key` inside `[schema]`.
     *
     * # Arguments
     * - `key`: Exact key name inside `[schema]` (e.g., `"id"`, `"tablet_pair"`, `"passivity"`).
     *
     * # Returns
     * `Some(&str)` when `[schema]` declared `key`, else `None`.
     *
     * # Panics & Invariants
     * Delegates to [`Self::kv_val`]; never panics.
     *
     * # Diagnostic & DAR Codes
     * - `[E-LANG-0401 | Tryte5 244/0xF4 Rollback]`: Missing required `[schema]` keys.
     */                                                                                                              // | || [B.1] DOC_SV    ||
    #[must_use]                                                                                                      // | || [B.1] MU_SV     ||
    pub fn schema_val(&self, key: &str) -> Option<&str> { Self::kv_val(&self.schema_kv, key) }                     // ==| || [B.1] FN_SV     ||
    /**
     * Looks up the latest value for `key` inside `[track]`.
     *
     * # Arguments
     * - `key`: Exact key name inside `[track]` (e.g., `"version"`, `"interface_rev"`).
     *
     * # Returns
     * `Some(&str)` when `[track]` declared `key`, else `None`.
     *
     * # Panics & Invariants
     * Delegates to [`Self::kv_val`]; never panics.
     *
     * # Diagnostic & DAR Codes
     * - `[E-LANG-0402 | Tryte5 244/0xF4 Rollback]`: `[track]` X-Hemisphere parity drift.
     */                                                                                                              // | || [B.1] DOC_TV    ||
    #[must_use]                                                                                                      // | || [B.1] MU_TV     ||
    pub fn track_val(&self, key: &str) -> Option<&str> { Self::kv_val(&self.track_kv, key) }                       // ==| || [B.1] FN_TV     ||
    /**
     * Looks up the latest value for `key` inside Cargo `[package]`.
     *
     * # Arguments
     * - `key`: Exact key name inside `[package]` (e.g., `"version"`, `"name"`).
     *
     * # Returns
     * `Some(&str)` when `[package]` declared `key`, else `None`.
     *
     * # Panics & Invariants
     * Delegates to [`Self::kv_val`]; never panics.
     *
     * # Diagnostic & DAR Codes
     * - `[E-LANG-0402 | Tryte5 244/0xF4 Rollback]`: Cargo `[package].version` parity drift.
     */                                                                                                              // | || [B.1] DOC_PV    ||
    #[must_use]                                                                                                      // | || [B.1] MU_PV     ||
    pub fn pkg_val(&self, key: &str) -> Option<&str> { Self::kv_val(&self.pkg_kv, key) }                           // ==| || [B.1] FN_PV     ||
    /**
     * Consumes [`TomlManifestFlags`] to build a cross-pair [`DataPairIdentity`] when `[schema]`
     * declares a non-empty `id` or `name`.
     *
     * # Arguments
     * - `self`: Owned [`TomlManifestFlags`] captured during scanning.
     *
     * # Returns
     * `Some(DataPairIdentity)` when `[schema]` is present with non-empty `id` or `name`,
     * else `None`.
     *
     * # Panics & Invariants
     * Pure data projection; never panics.
     *
     * # Diagnostic & DAR Codes
     * - `[E-LANG-0401 | Tryte5 244/0xF4 Rollback]`: Feeds `.toml` <-> `.tablet` identity checks.
     */                                                                                                              // | || [B.1] DOC_II    ||
    #[must_use]                                                                                                      // | || [B.1] MU_II     ||
    pub fn into_identity(self) -> Option<DataPairIdentity> {                                                         // | || [B.1] FN_II     ||
        if !self.has_schema_table { return None; }                                                                   // | || [B.1] II_CHK    ||
        let id = self.schema_val("id").unwrap_or("").trim().to_string();                                             // | || [B.1] II_ID     ||
        let name = self.schema_val("name").unwrap_or("").trim().to_string();                                         // | || [B.1] II_NM     ||
        if id.is_empty() && name.is_empty() { return None; }                                                         // | || [B.1] II_EMP    ||
        let pair_ref = self.schema_val("tablet_pair").unwrap_or("").trim().to_string();                              // | || [B.1] II_PR     ||
        let t4_state = self.seal_t4_state.unwrap_or_default();                                                       // | || [B.1] II_T4     ||
        Some(DataPairIdentity { id, name, pair_ref, t4_state })                                                    // ==| || [B.1] II_RET    ||
    }                                                                                                                // | || [B.1] FN_IIE    ||
}                                                                                                                    // | || [B.1] IMPL_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Pure Scalar Unquoting & Semver Prefix Helpers | Z=0 SCALAR ]--------------------------------+ || [B.2] SCALAR    ||
// || | DOC: WHAT - Exposes `unquote_toml_scalar` and `semver_base_xyz` for `toml::scan` & `toml::verify`.              | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Normalizes single, double, and triple-quoted scalars and Cargo vs Block-1 semver bases uniformly.   | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Strips trailing unquoted `#` comments before peeling matching outer quotes or semver suffixes.      | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Scalar Unquoting & Semver Base Extraction ([MIN/REQ]) ]-------------------------------------------- | || [B.2.1] HELPERS ||
// || | - - [ Group B.2.1.a: `unquote_toml_scalar` & `semver_base_xyz` ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Strips trailing unquoted `#` comments and outer matching TOML quotes from a scalar value.
 *
 * # Arguments
 * - `raw`: Raw right-hand-side scalar slice following `=` on a TOML assignment line.
 *
 * # Returns
 * Unquoted `String` after removing matching triple (`"""`, `'''`) or single (`"`, `'`) quotes.
 *
 * # Panics & Invariants
 * Never panics on empty or unbalanced inputs; falls back to trimmed raw slice.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0401 | Tryte5 244/0xF4 Rollback]`: Normalizes `[schema]` and `[closing.seal]` values.
 */                                                                                                                  // | || [B.2] DOC_UQ    ||
#[must_use]                                                                                                          // | || [B.2] MU_UQ     ||
pub fn unquote_toml_scalar(raw: &str) -> String {                                                                    // | || [B.2] FN_UQ     ||
    let t = strip_unquoted_hash(raw).trim();                                                                         // | || [B.2] UQ_T      ||
    for delim in ["\"\"\"", "'''", "\"", "'"] {                                                                      // | || [B.2] UQ_FOR    ||
        if t.len() >= delim.len() * 2 && t.starts_with(delim) && t.ends_with(delim) {                                // | || [B.2] UQ_CHK    ||
            return t[delim.len()..t.len() - delim.len()].to_string();                                                // | || [B.2] UQ_HIT    ||
        }                                                                                                            // | || [B.2] UQ_CHKE   ||
    }                                                                                                                // | || [B.2] UQ_EFOR   ||
    t.to_string()                                                                                                  // ==| || [B.2] UQ_RET    ||
}                                                                                                                    // | || [B.2] FN_UQE    ||
/**
 * Extracts the core `MAJOR.MINOR.PATCH` semver base prior to `-pre` or `+build` metadata.
 *
 * # Arguments
 * - `raw`: Raw semver string (e.g., `"0.2.0-dev"` or `"0.2.0"`).
 *
 * # Returns
 * Trimmed base slice prior to `-` or `+` (e.g., `"0.2.0"`).
 *
 * # Panics & Invariants
 * Pure slice operation with zero allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0402 | Tryte5 244/0xF4 Rollback]`: Compares Block 1 `@version` vs Cargo `[package]`.
 */                                                                                                                  // | || [B.2] DOC_SVB   ||
#[must_use]                                                                                                          // | || [B.2] MU_SVB    ||
pub fn semver_base_xyz(raw: &str) -> &str {                                                                          // | || [B.2] FN_SVB    ||
    let t = raw.trim();                                                                                              // | || [B.2] SVB_T     ||
    let no_pre = t.split('-').next().unwrap_or(t);                                                                   // | || [B.2] SVB_NP    ||
    no_pre.split('+').next().unwrap_or(no_pre).trim()                                                              // ==| || [B.2] SVB_RET   ||
}                                                                                                                    // | || [B.2] FN_SVBE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Leaf Status Evaluator | Z=0 GATE ]--------------------------------------------+ || [B.3] GATE      ||
// || | DOC: WHAT - Exposes `eval_toml_types_status` evaluating Rev 5 and readiness into `TomlLeafStatus`.              | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 Section 3 assertions and 16B Proof Sheet synthesis on one pure `const fn`.          | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Checks `FRAMEWORK_SEALED == 1`, `rev == 5`, and `ready` with zero heap allocation.                  | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Pure `const fn` Quad-State Status Evaluator ([MIN/REQ]) ]------------------------------------------ | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_toml_types_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Evaluates [`TomlLeafStatus`] for `toml::types` from ABI revision and readiness flag.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 * - `ready`: `true` when manifest flags and scalar helpers passed self-check.
 *
 * # Returns
 * - [`TomlLeafStatus::Halt`] (`-2`) if `FRAMEWORK_SEALED != 1` or `rev != 5`.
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
pub const fn eval_toml_types_status(rev: u32, ready: bool) -> TomlLeafStatus {                                       // | || [B.3] FN_EV     ||
    if FRAMEWORK_SEALED != 1 || rev != TOML_TYPES_INTERFACE_REV { TomlLeafStatus::Halt }                             // | || [B.3] EV_H      ||
    else if !ready { TomlLeafStatus::Rollback }                                                                      // | || [B.3] EV_R      ||
    else { TomlLeafStatus::Proceed }                                                                               // ==| || [B.3] EV_P      ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: [WHY] Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [B.4] WHY       ||
// ||   : For Everyday Builders: Keeps TOML key lookups and quote peeling clean so manifest checks read accurately.     : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Centralizes `TomlManifestFlags` lookups, `unquote_toml_scalar`, and              : || [B.4] INTERMED  ||
// ||   :   `semver_base_xyz` with full docstrings and `DIAG_LANG_TOML_*` mappings.                                     : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dependency Wing-7B `rust_body.lib` (`0x01`) handing pure helpers   : || [B.4] ENGINE    ||
// ||   :   to `toml::scan` and `toml::verify` with zero report mutation (`no_leak=true`).                              : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | domain=toolchain | pure=true | no_leak=true | audience=tri               : || [B.4] CONTRACT  ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT BLOCK | [Y-SPACE] VERIFY->VALIDATE->TRIAD->UNIT->PROOF | BODY --> AUDIT --> CLOSING | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Chambers: [A.0] Index | [A.1] Static | [A.2] Self-Audit | [A.3] DAR | [A.4] Tests | [A.5] Proof | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: AUDIT INDEX (class=rust_audit.lib | A.1..A.6 | BODY --> AUDIT --> CLOSING) | Z=0 INDEX ]---------------+ || [REQ] A.0 INDEX ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 compile-time calipers locking `FRAMEWORK_SEALED`, Rev 5, `0x01` & PODs.    | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `toml_types_self_audit()` verifying lookups, scalar unquoting & semver.      | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    DAR Matrix  : `toml_types_triad_gate(rev)` + 4-row Tryte5 DAR escalation ledger.           | || [A.0] ITEM_3    ||
// || | - [A.4]   [UNIT]     Tests (1..4): Four-section inline `#[cfg(test)]` suite proving flags, helpers & `0x01`.    | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable 16B `toml_types_proof_sheet()` (1x eval -> `0x01` baton).         | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` handoff to Block 5 Closing.             | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 STATIC ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks `FRAMEWORK_SEALED == 1`, Rev 5, baton `0x01`, IDs, enum sizes & exact 12B/16B POD sizes.      | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Any ABI or downward seal drift stops compilation before tests or audits ever run.                   | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Zero-cost `const _: () = assert!(...)` assertions verified by `rustc`.                              | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static ABI & Downward Interlock Calipers ([MIN/REQ]) ]--------------------------------------------- | || [A.1.1] CALIPER ||
// || | - - [ Group A.1.1.a: Seven Zero-Cost Compile-Time TOML Types Calipers ] - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(FRAMEWORK_SEALED == 1);                                                                      // ==| || [A.1] FW_PIN    ||
const _: () = assert!(TOML_TYPES_INTERFACE_REV == 5 && TOML_TYPES_BATON_BIT == 0x01);                              // ==| || [A.1] REV_PIN   ||
const _: () = assert!(!TOML_TYPES_MODULE_ID.is_empty() && !TOML_AUDITOR_ID.is_empty());                            // ==| || [A.1] ID_PIN    ||
const _: () = assert!(core::mem::size_of::<TomlLeafStatus>() == 1);                                                // ==| || [A.1] ENM_PIN1  ||
const _: () = assert!(core::mem::size_of::<TomlScanFindingKind>() == 1);                                           // ==| || [A.1] ENM_PIN2  ||
const _: () = assert!(core::mem::size_of::<TomlTypesFlightCard>() == 12);                                          // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<TomlTypesProofSheet>() == 16);                                          // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Internal Leaf Self-Audit) | Z=0 RUNTIME PROBE ]---------------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Executes O(1) in-memory self-check of scalar unquoting, semver base & `DataPairIdentity` builder.   | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Certifies `toml::types` contract before `toml::scan` or `toml::verify` consumes any helper.         | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure read-only check returning `Result<(), &'static str>` with `[E-LANG-0404]` escalation text.     | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Live Self-Audit Probe ([MIN/REQ]) ]---------------------------------------------------------------- | || [A.2.1] SELF_FN ||
// || | - - [ Group A.2.1.a: `toml_types_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Executes an O(1) pure in-memory preflight audit over `toml::types` helpers and DAR codes.
 *
 * # Arguments
 * None (evaluates compiled helpers, flags, and `DIAG_LANG_TOML_*` pins in memory).
 *
 * # Returns
 * `Ok(())` when unquoting, semver base extraction, identity projection, and DAR codes hold.
 *
 * # Errors
 * Returns `Err("[E-LANG-0404] ...")` if any helper or DAR subcode drifts.
 *
 * # Panics & Invariants
 * Never panics or touches disk; safe for repeated readiness probes.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0404 | Tryte5 243/0xF3 Halt]`: Returned on any self-audit failure.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn toml_types_self_audit() -> Result<(), &'static str> {                                                         // | || [A.2] FN_SA     ||
    if unquote_toml_scalar("\"hello\" # note") != "hello"                                                            // | || [A.2] SA_1A     ||
        || unquote_toml_scalar("'wx_safe'") != "wx_safe"                                                             // | || [A.2] SA_1B     ||
        || semver_base_xyz("0.2.0-dev+meta") != "0.2.0"                                                              // | || [A.2] SA_1C     ||
        || DIAG_LANG_TOML_SYNTAX_OR_KEY.subcode != 401                                                               // | || [A.2] SA_1D     ||
        || DIAG_LANG_TOML_SELF_AUDIT_HALT.subcode != 404                                                             // | || [A.2] SA_1E     ||
    {                                                                                                                // | || [A.2] SA_ERR0   ||
        return Err("[E-LANG-0404] toml::types self-audit failed: helper or DAR code drifted");                       // | || [A.2] SA_ERR1   ||
    }                                                                                                                // | || [A.2] SA_ERRE   ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Triad Gate & Tryte5 DAR Ledger | Z=0 TRIAD ]---------------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Exposes `toml_types_triad_gate` & documents the 4-row `DIAG_LANG_TOML_*` DAR escalation table.      | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 assertions in explicit Tryte5 (`243..246`) and T4 quad-state semantics.             | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Thin `const fn` delegating to `eval_toml_types_status` paired with canonical DAR rows.              | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Triad Gate & 4-Row DAR Escalation Table ([STD]) ]-------------------------------------------------- | || [A.3.1] DAR_TBL ||
// || | - - [ Group A.3.1.a: `toml_types_triad_gate` & O(1) `DAR_MAP` ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
// || | DAR_MAP  : A.1=O.3_pins_12B@R20 | A.2=types_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5             | || [A.3] DAR_MAP   ||
// || | - [E-LANG-0401 | Tryte5 244/0xF4 Rollback] : Malformed TOML header/brace, W^X shebang, or missing schema key.   | || [A.3] DAR_1     ||
// || | - [E-LANG-0402 | Tryte5 244/0xF4 Rollback] : Forbidden Cargo dep, `python_allowed = true`, or X-parity drift.   | || [A.3] DAR_2     ||
// || | - [W-LANG-0403 | Tryte5 245/0xF5 Await]    : Advisory TOML class/subclass alignment warning.                    | || [A.3] DAR_3     ||
// || | - [E-LANG-0404 | Tryte5 243/0xF3 Halt]     : Leaf or hub self-audit halt or Commit Law refusal.                 | || [A.3] DAR_4     ||
/**
 * Pure `const` Triad Gate verifying `toml::types` ABI revision integrity.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 *
 * # Returns
 * [`TomlLeafStatus::Proceed`] when `rev == 5` and `FRAMEWORK_SEALED == 1`, else `Halt`.
 *
 * # Panics & Invariants
 * Pure `const fn` delegating to [`eval_toml_types_status`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0404 | Tryte5 243/0xF3 Halt]`: Returned on any revision mismatch.
 */                                                                                                                  // | || [A.3] DOC_TR    ||
#[must_use]                                                                                                          // | || [A.3] MU_TR     ||
pub const fn toml_types_triad_gate(rev: u32) -> TomlLeafStatus {                                                     // | || [A.3] FN_TR     ||
    eval_toml_types_status(rev, true)                                                                              // ==| || [A.3] TR_RET    ||
}                                                                                                                    // | || [A.3] FN_TRE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [UNIT] Four-Section Inline Unit Test Suite | Z=0 UNIT_TESTS ]------------------------------------------+ || [A.4] UNIT      ||
// || | DOC: WHAT - Runs 4 inline tests covering Always Pass, Never Fail, Invariants & Emergence for `toml::types`.     | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms scalar unquoting, identity extraction, DAR subcodes & `0x01` commit stay sound.            | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test leakage outside Block 4.                          | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline Unit Tests ([STD]) ]----------------------------------------------------------- | || [A.4.1] TESTS   ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    /**
     * Section 1 (`Always Pass`) inline test verifying unquoting, semver base & identity builder.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when unquoting, semver trimming, and `into_identity` return exact expected values.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if any helper drifts.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` baseline helpers supporting `[E-LANG-0401]` / `[E-LANG-0402]`.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_toml_types_sec1_always_pass_helpers_and_identity() {                                                     // | || [A.4] T1_FN     ||
        assert_eq!(unquote_toml_scalar("\"\"\"abc\"\"\""), "abc");                                                   // | || [A.4] T1_1      ||
        assert_eq!(semver_base_xyz("0.2.0-dev"), "0.2.0");                                                           // | || [A.4] T1_2      ||
        let flags = TomlManifestFlags {                                                                              // | || [A.4] T1_FL0    ||
            has_schema_table: true,                                                                                  // | || [A.4] T1_FL1    ||
            schema_kv: vec![                                                                                         // | || [A.4] T1_FL2    ||
                ("id".to_string(), "omnicode.demo".to_string()),                                                     // | || [A.4] T1_FL3    ||
                ("name".to_string(), "demo".to_string()),                                                            // | || [A.4] T1_FL4    ||
                ("tablet_pair".to_string(), "demo.tablet".to_string()),                                              // | || [A.4] T1_FL5    ||
            ],                                                                                                       // | || [A.4] T1_FL6    ||
            seal_t4_state: Some("+1:PROCEED".to_string()),                                                           // | || [A.4] T1_FL7    ||
            ..Default::default()                                                                                     // | || [A.4] T1_FL8    ||
        };                                                                                                           // | || [A.4] T1_FLE    ||
        let id = flags.into_identity().expect("schema identity");                                                    // | || [A.4] T1_ID     ||
        assert_eq!(id.id, "omnicode.demo");                                                                          // | || [A.4] T1_3      ||
        assert_eq!(id.pair_ref, "demo.tablet");                                                                      // | || [A.4] T1_4      ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test verifying fail-closed revision and empty schema guards.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when bad revisions halt, unready state rolls back, and empty flags return `None`.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` if any negative guard leaks.
     *
     * # Diagnostic & DAR Codes
     * Verifies `[E-LANG-0404 | Tryte5 243/0xF3 Halt]` on bad ABI revision.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_toml_types_sec2_never_fail_bad_rev_and_empty_schema() {                                                  // | || [A.4] T2_FN     ||
        assert_eq!(toml_types_triad_gate(0), TomlLeafStatus::Halt);                                                  // | || [A.4] T2_1      ||
        let rb = eval_toml_types_status(TOML_TYPES_INTERFACE_REV, false);                                            // | || [A.4] T2_2A     ||
        assert_eq!(rb, TomlLeafStatus::Rollback);                                                                    // | || [A.4] T2_2B     ||
        assert!(TomlManifestFlags::default().into_identity().is_none());                                             // | || [A.4] T2_3      ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test verifying all 4 `DIAG_LANG_TOML_*` DAR subcodes.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when subcodes `401..=404` and last-write-wins `kv_val` hold cleanly.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if any DAR subcode or lookup order drifts.
     *
     * # Diagnostic & DAR Codes
     * Locks `401..=404` (`DIAG_LANG_TOML_SYNTAX_OR_KEY..DIAG_LANG_TOML_SELF_AUDIT_HALT`).
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_toml_types_sec3_invariants_diag_codes_and_last_write_wins() {                                            // | || [A.4] T3_FN     ||
        assert_eq!(DIAG_LANG_TOML_SYNTAX_OR_KEY.subcode, 401);                                                       // | || [A.4] T3_1      ||
        assert_eq!(DIAG_LANG_TOML_CARGO_POLICY.subcode, 402);                                                        // | || [A.4] T3_2      ||
        assert_eq!(DIAG_LANG_TOML_CLASS_DRIFT.subcode, 403);                                                         // | || [A.4] T3_3      ||
        assert_eq!(DIAG_LANG_TOML_SELF_AUDIT_HALT.subcode, 404);                                                     // | || [A.4] T3_4      ||
        let kvs = vec![                                                                                              // | || [A.4] T3_KV0    ||
            ("k".to_string(), "old".to_string()), ("k".to_string(), "new".to_string()),                              // | || [A.4] T3_KV1    ||
        ];                                                                                                           // | || [A.4] T3_KVE    ||
        assert_eq!(TomlManifestFlags::kv_val(&kvs, "k"), Some("new"));                                               // | || [A.4] T3_5      ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying 16B Proof Sheet and `0x01` commit gate.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `toml_types_proof_sheet` sets `0x000F`, readiness holds, and commit clears.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` if Proof Sheet baton or Commit Law fails.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x01` release without `[E-LANG-0404 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_toml_types_sec4_emergence_proof_sheet_and_commit() {                                                     // | || [A.4] T4_FN     ||
        let ps = toml_types_proof_sheet();                                                                           // | || [A.4] T4_PS     ||
        let card = toml_types_flight_card();                                                                         // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_toml_types_ready());                                                                              // | || [A.4] T4_RD     ||
        assert_eq!(commit_toml_types_baton(&card), Ok(TOML_TYPES_BATON_BIT));                                        // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `TomlTypesProofSheet` evaluating Sec 1..Sec 4 once (`1x`) & releasing `0x01`.       | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `toml/mod.rs` verify `toml::types` in O(1) without cascading re-evaluations.                   | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `toml_types_flight_card` and `is_toml_types_ready`.                          | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `toml_types_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `toml::types` criteria once (`1x`) and synthesizes a 16-byte [`TomlTypesProofSheet`].
 *
 * # Arguments
 * None (evaluates compiled static pins and [`toml_types_self_audit`] in a single pass).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`TomlTypesProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x01` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 404` (`[E-LANG-0404 | Tryte5 243/0xF3 Halt]`) on failure.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn toml_types_proof_sheet() -> TomlTypesProofSheet {                                                             // | || [A.5] FN_PS     ||
    let s1: i8 = if FRAMEWORK_SEALED == 1 && TOML_TYPES_INTERFACE_REV == 5 { 1 } else { -2 };                        // | || [A.5] PS_S1     ||
    let s2: i8 = if toml_types_self_audit().is_ok() { 1 } else { -2 };                                               // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 {                                                                                        // | || [A.5] PS_S3A    ||
        eval_toml_types_status(TOML_TYPES_INTERFACE_REV, true) as i8                                                 // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3E    ||
    let s4: i8 = if s1 == 1 && s2 == 1 && TOML_TYPES_SEALED == 1 { s3 } else { -2 };                                 // | || [A.5] PS_S4     ||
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
        (TOML_TYPES_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                             // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    TomlTypesProofSheet {                                                                                            // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RETE   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms TOML scalar helpers and schema types work accurately before scanning starts.  : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks 7 compile-time calipers, self-audit, 4 unit tests & 16B Proof Sheet.       : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B TOML types leaf (`0x01`) `rust_audit.lib` bench releasing       : || [A.6] ENGINE    ||
// ||   :   `0x01` strictly when all helpers & 4 `DIAG_LANG_TOML_*` codes hold (`no_leak=true`).                        : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    Readiness & Card : `toml_types_flight_card` & `is_toml_types_ready`.                          | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] Double-Rail/T5   : `project_toml_types_rail` & `project_toml_types_tryte5`.                   | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  Earned Baton     : `TOML_TYPES_SEALED = 1` & Proof Card reconciliation (`0x01`).              | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  Commit Gate      : `can_commit_toml_types` & `commit_toml_types_baton`.                       | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] 4 States & 3rd   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live Readiness & 12B Flight Card Synthesizer | Z=0 PLAY ]--------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12B `TomlTypesFlightCard` via 1x `toml_types_proof_sheet` & exposes leaf readiness.     | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero double-eval: Flight Card reads `ProofSheet` once (`1x`) and maps its verdict onto both rails.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only constructors returning exact 12B POD and boolean readiness predicate.                    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `toml_types_flight_card` & `is_toml_types_ready` ([MIN/REQ]) ]------------------------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: 1x Flight Card & Readiness Predicate ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes the 12-byte [`TomlTypesFlightCard`] by evaluating [`toml_types_proof_sheet`] once.
 *
 * # Arguments
 * None (evaluates Block 4 `toml_types_proof_sheet()` once cleanly).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`TomlTypesFlightCard`] carrying `baton_mask`, `dar_code`,
 * CPI-/SI rails, `leaf_index = 1`, and zero `reserved`.
 *
 * # Panics & Invariants
 * Single-pass zero-heap synthesis avoiding double evaluation of Block 4 checks; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Valid proof -> `baton_mask = 0x01`, `dar_code = 0`, `macro_cpi = +1`, `micro_si = +1`
 * - Self-audit halt -> `dar_code = 404` (`[E-LANG-0404 | Tryte5 243/0xF3 Halt]`)
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn toml_types_flight_card() -> TomlTypesFlightCard {                                                             // | || [C.1] FN_FC     ||
    let ps = toml_types_proof_sheet();                                                                               // | || [C.1] FC_PS     ||
    TomlTypesFlightCard {                                                                                            // | || [C.1] FC_0      ||
        baton_mask: if ps.earned_baton != 0 { TOML_TYPES_BATON_BIT } else { 0 },                                     // | || [C.1] FC_1      ||
        dar_code: u32::from(ps.escalation_code),                                                                     // | || [C.1] FC_2      ||
        macro_cpi: if ps.validity > 0 { 1 } else { -2 },                                                             // | || [C.1] FC_3      ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_4      ||
        leaf_index: 1,                                                                                               // | || [C.1] FC_5      ||
        reserved: 0,                                                                                                 // | || [C.1] FC_6      ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `toml::types` earns its `0x01` leaf baton cleanly.
 *
 * # Arguments
 * None (evaluates `toml_types_proof_sheet()` once).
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
pub fn is_toml_types_ready() -> bool { toml_types_proof_sheet().earned_baton != 0 }                                // ==| || [C.1] FN_RD     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail Label & Tryte5 Sentinel Projectors | Z=0 PROJECT ]-------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `TomlTypesFlightCard` onto CPI-/SI Double-Rail labels & Tryte5 sentinel bytes.             | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Wing-7B TOML telemetry aligned with Track 0 Tryte5 (`243..246`) & CPI-SI Double-Rail labels.  | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` matchers reverse-walking `Closing <-- Audit` over `(macro_cpi, micro_si)`.          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail & Tryte5 Projection Functions ([STD]) ]------------------------------------------------ | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: `project_toml_types_rail` & `project_toml_types_tryte5` ] - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects [`TomlTypesFlightCard`] onto its CPI-/SI Double-Rail status label.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`TomlTypesFlightCard`].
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
pub const fn project_toml_types_rail(card: &TomlTypesFlightCard) -> &'static str {                                   // | || [C.2] FN_RL     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] RL_MT     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] RL_1      ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] RL_2      ||
        (_, -1) => "THROW:ROLLBACK",                                                                                 // | || [C.2] RL_3      ||
        _ => "TRIPWIRE:HALT",                                                                                        // | || [C.2] RL_4      ||
    }                                                                                                                // | || [C.2] RL_MTE    ||
}                                                                                                                    // | || [C.2] FN_RLE    ||
/**
 * Projects [`TomlTypesFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`TomlTypesFlightCard`].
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
pub const fn project_toml_types_tryte5(card: &TomlTypesFlightCard) -> u8 {                                           // | || [C.2] FN_T5     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { Tryte5Trunk::Halt.as_u8() }                                      // | || [C.2] T5_H      ||
    else if card.micro_si == -1 { Tryte5Trunk::Rollback.as_u8() }                                                    // | || [C.2] T5_R      ||
    else if card.micro_si == 0 { Tryte5Trunk::Await.as_u8() }                                                        // | || [C.2] T5_A      ||
    else { Tryte5Trunk::Proceed.as_u8() }                                                                          // ==| || [C.2] T5_P      ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Earned Leaf Baton Seal (`0x01`) | Z=0 RECORD ]------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes compile-time sealed baton `TOML_TYPES_SEALED = 1` consumed by `scan`, `verify` & hub.     | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Enables O(1) earned-baton interlocking across Wing-7B `toml/` without recursive runtime audits.     | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Single `pub const u32` locked by Block 4 `A.5` and verified by `toml::scan` `A.1`.                  | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Compile-Time Earned Baton Lock ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] BATON   ||
// || | - - [ Group C.3.1.a: `TOML_TYPES_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/**
 * Compile-time earned baton seal confirming Wing-7B `toml::types` (`0x01`) stands sealed.
 *
 * # Value & Invariants
 * Fixed at `1` after Block 4 static calipers verify manifest flags, scalar helpers, and 12B/16B
 * PODs; read by `toml::scan`, `toml::verify`, and `toml/mod.rs` in O(1).
 *
 * # Diagnostic & DAR Codes
 * Any non-`1` drift halts downstream compile-time assertions and
 * `[E-LANG-0404 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_SL    ||
pub const TOML_TYPES_SEALED: u32 = 1;                                                                              // ==| || [PIN] SEALED=1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate | Z=0 COMMIT ]---------------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Releases `TOML_TYPES_BATON_BIT` (`0x01`) strictly when `card` clears Commit Law invariants.         | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses to release a baton when padding, leaf ordinal, or T4 state drifts (`-1`/`-2`).              | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_toml_types` pure predicate gating `commit_toml_types_baton`.                            | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Release ([MIN/REQ]) ]------------------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: `can_commit_toml_types` & `commit_toml_types_baton` ] - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release baton `0x01`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`TomlTypesFlightCard`].
 *
 * # Returns
 * `true` strictly when `baton_mask == 0x01`, `dar_code == 0`, `macro_cpi > 0`,
 * `micro_si >= 0`, `leaf_index == 1`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Pure `const fn` gating [`commit_toml_types_baton`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal maps to `[E-LANG-0404 | Tryte5 243/0xF3 Halt]` in [`commit_toml_types_baton`].
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_toml_types(card: &TomlTypesFlightCard) -> bool {                                             // | || [C.4] FN_CAN    ||
    TOML_TYPES_SEALED == 1 && card.baton_mask == TOML_TYPES_BATON_BIT && card.dar_code == 0                          // | || [C.4] CAN_1     ||
        && card.macro_cpi > 0 && card.micro_si >= 0 && card.leaf_index == 1 && card.reserved == 0                  // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_toml_types`] before releasing `TOML_TYPES_BATON_BIT` (`0x01`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`TomlTypesFlightCard`] seeking leaf baton release.
 *
 * # Returns
 * `Ok(TOML_TYPES_BATON_BIT)` (`0x01`) when all Commit Law invariants pass cleanly.
 *
 * # Errors
 * Returns `Err("E-LANG-0404")` whenever [`can_commit_toml_types`] returns `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal emits `[E-LANG-0404 | Tryte5 243/0xF3 Halt]` (`DIAG_LANG_TOML_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_toml_types_baton(card: &TomlTypesFlightCard) -> Result<u32, &'static str> {                      // | || [C.4] FN_CMT    ||
    if can_commit_toml_types(card) { Ok(TOML_TYPES_BATON_BIT) } else { Err("E-LANG-0404") }                        // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes TOML manifest type labels cleanly so every schema file starts on solid ground.  : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Exposes `TomlManifestFlags`, scalar helpers, 4 DAR codes & `0x01` baton seal.    : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B TOML types (`0x01`) leaf closing with 12B/16B PODs & witness.   : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=operational | t4_state=+1:PROCEED | t4_positions=4       : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ double_rail=true | proof_bound=true | commit_mode=pass_on | witness_states=4 | no_leak=true: || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ audience=tri | schema_tier=standard | third_key=true | subsections=4 | groups=4            : || [C.5] CONTR_3   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Manifest flags, scalar helpers & 4 DAR codes clear `0x01` baton cleanly.   : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Advisory TOML class posture resting calmly at `0:AWAIT`.                   : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Helper or flag invariant mismatch isolated before scanning runs.           : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Rung-6 interlock or self-audit trip stops fail-closed (`E-LANG-0404`).     : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key 1 Chronicles 5:13 (open:WEB) [C42.237[+++0-]]                                            : || [C.5] 3RD_KEY   ||
// ||   :   "Their brothers of their fathers' houses: Michael, and Meshullam, and Sheba, and Jorai, and Jacan, and      : || [C.5] 3RD_TXT   ||
// ||   :    Zia, and Eber, seven."                                                                                     : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
