// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7B TOML Auditor Scan Leaf          | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/languages/traditional/toml/scan.rs                              | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.languages.traditional.toml.scan                     | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.traditional.toml                                   | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7B (`0x0008`) - TOML Multiline String/Array FSM, Header & Dep Scanner (`0x02`)      | || [M.2] LAYER     ||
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
// || | @role          Scan TOML Manifests With Multiline String/Array FSM, Table Headers, Keys & Dep Entries           | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7B TOML Scan Leaf)                           | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) single-pass byte scanner over `.toml` files with zero external TOML parser crates           | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x02 (scan) | IDEAL=O(N) Multiline FSM | MAX=Track 0..7 TOML Registries     | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: toml/mod.rs | below: toml/types.rs + Rungs 1..6 (`0x007F`) | out: toml/verify.rs         | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Tracks triple-quoted strings (`"""`/`'''`) & bracket arrays (`[...]`) before `[table]` parse. | || [M.6] INVAR 2   ||
// || |                3. Isolates `# | || ... ||` Option A gutters cleanly before reading active TOML keys and values. | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 1 Kings 5:11                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "And Solomon gave Hiram twenty thousand measures of wheat for food to his household, and twenty measures    : || [Z:-1] KJV_TXT  ||
// ||   :    of pure oil: thus gave Solomon to Hiram year by year."                                                     : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Ezekiel 41:4                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "He measured the length of it, twenty cubits, and the breadth, twenty cubits, before the temple: and he     : || [Z:-1] WEB_TXT  ||
// ||   :    said to me, This is the most holy place."                                                                  : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C36.141[0+-+-]] (1 Kings 5:11) | [C88.146[0+0-+]] (Ezekiel 41:4) dual-witness coordinates     : || [Z:-1] ANCHOR   ||
// ||   : @principle     State-aware TOML scanning counts every table, key, and array bracket without parsing illusion  : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:36f170ea0f76241de5250b03:b53bdd3bcedb7fbbf86eff0a6559a45c214d4eaeadee5d92      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Reads `.toml` manifests line by line without external parser libraries, telling real : || [M.8] HUMAN     ||
// ||   :     table headings apart from multiline descriptions or bracketed lists cleanly.                              : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `scan_toml_content()` populating `TomlScanOutcome` with parsed      : || [M.8] INTERMED  ||
// ||   :     table names, dependency entries, key-value lines, unclosed strings/arrays, and Option A class metadata.   : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Wing-7B TOML scan leaf (`0x02`) strictly downward over `toml::types`  : || [M.8] ENGINE    ||
// ||   :     (`0x01`) and Rungs `1..6` (`0x007F`), feeding pure structural observations into `toml::verify` (`0x04`).  : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, TOML scanner FSM contract, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.  : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | TOML Line & Delim Scanner Intake  | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Doc | O.2 Firewall | O.3 Pins | O.4 PODs | O.5 Model | O.6 Gate                 || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & TOML Scan Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Wing-7B TOML scanner leaf (`0x02`) parsing tables, delims & dependency entries.   | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc      : Closed inner module rustdoc mapping state-aware TOML scanning.       | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Firewall   : Admits `toml::types` (`0x01`), `core`, `rules`.                      | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable Leaf Pins : Rev 5, leaf baton `0x02` & canonical `TOML_SCAN_MODULE_ID`.          | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Leaf Flight & Proof : 12B `TomlScanFlightCard` & 16B `TomlScanProofSheet` PODs.            | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Multi-Line Rustdoc Header | Z=0 THRESHOLD ]-----------------------------------------------------+ || [O.1] CRATE_DOC ||
// || | DOC: WHAT - Documents Wing-7B TOML scanner leaf (`0x02`), triple-quote FSM, brace scanner & identity extractor. | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps pure read-only scanning cleanly decoupled from `CheckReport` emission inside `toml::verify`.  | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A inner module rustdoc before `// | ||` rail (`<= 96` cols, zero rail pollution).     | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: `toml::scan` Crate Module Docstring ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Wing-7B TOML scanner leaf (`0x02`) performing zero-dependency multiline string, inline-table,
 * section header, dependency firewall, and `[schema]` identity scanning.
 *
 * # Architectural Role
 * Consumes `toml::types` (`0x01`) and supplies pure read-only [`TomlScanOutcome`] records to
 * `toml::verify` (`0x04`) and `extract_toml_data_identity` consumers without mutating reports.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0401 | Tryte5 244/0xF4 Rollback]`: Malformed headers, braces, banners, shebangs.
 * - `[E-LANG-0402 | Tryte5 244/0xF4 Rollback]`: Forbidden dependencies & `python_allowed`.
 * - `[E-LANG-0404 | Tryte5 243/0xF3 Halt]`: Scanner self-audit failure (`toml_scan_self_audit`).
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward Firewall Imports (Rung 7B `toml::types` + Core/Rules) | Z=0 FIREWALL ]------------------------+ || [O.2] IMPORTS   ||
// || | DOC: WHAT - Imports `Path`, `core` banner/hash helpers, `RuleSet`, and `toml::types` symbols.                   | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves strict downward DAG (`types -> scan -> verify -> mod`) with zero `CheckReport` coupling.  | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Named imports strictly from `std::path`, `crate::core`, `crate::rules`, and `super::types`.         | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Approved Downward Crate Imports ([MIN/REQ]) ]------------------------------------------------------ | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Downward `toml::types` & RuleSet Imports ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PATH  ||
use crate::core::{DataPairIdentity, is_block_banner_line, strip_unquoted_hash};                                      // | || [O.2] USE_CORE  ||
use crate::rules::RuleSet;                                                                                           // | || [O.2] USE_RULE  ||
use super::types::{                                                                                                  // | || [O.2] USE_TY0   ||
    TOML_TYPES_SEALED, TomlLeafStatus, TomlManifestFlags, TomlScanFinding, TomlScanFindingKind,                      // | || [O.2] USE_TY1   ||
    TomlScanOutcome, Tryte5Trunk, unquote_toml_scalar,                                                               // | || [O.2] USE_TY2   ||
};                                                                                                                 // ==| || [O.2] USE_TYE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Leaf Revision, Baton Bit & Identity Pins | Z=0 PINS ]----------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x02`, and canonical `TOML_SCAN_MODULE_ID`.                                | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Certifies scanner leaf identity and baton bit for `toml/mod.rs` 3-leaf rollup (`0x07`).             | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Pinned statically in Block 4 `A.1` calipers alongside `TOML_TYPES_SEALED == 1`.                     | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Immutable Revision, Leaf Baton & Module Identity ([MIN/REQ]) ]------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Rev 5, Baton `0x02` & Module Identity Constants ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Interface revision pin locked to Rev 5 for Wing-7B `toml::scan`.
 *
 * # Value & Invariants
 * Fixed at `5`; checked by Block 3 status gate and Block 4 static calipers.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0404 | Tryte5 243/0xF3 Halt]`: Revision drift halts leaf baton commit.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const TOML_SCAN_INTERFACE_REV: u32 = 5;                                                                        // ==| || [PIN] REV=5     ||
/**
 * Intra-capsule baton bit earned by `toml::scan` (`0x02`) within `0x07` TOML closure.
 *
 * # Value & Invariants
 * Bit `0x02` OR-combined with `toml::types` (`0x01`) and `toml::verify` (`0x04`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0404 | Tryte5 243/0xF3 Halt]`: Withheld whenever Proof Sheet validity drops.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const TOML_SCAN_BATON_BIT: u32 = 0x02;                                                                         // ==| || [PIN] BIT=0x02  ||
/**
 * Canonical module identifier for the Wing-7B TOML scanner leaf.
 *
 * # Value & Invariants
 * Matches Block 1 `@id`; verified non-empty in Block 4 static calipers.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0404 | Tryte5 243/0xF3 Halt]`: Empty identifier fails hub roster audit.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const TOML_SCAN_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.auditors.toml.scan";                    // ==| || [PIN] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Leaf 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]-------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines zero-padding 12B `TomlScanFlightCard` and 16B `TomlScanProofSheet`.                         | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Gives `toml/mod.rs` O(1) stack-only proof of scanner health without heap allocation.                | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` layouts pinned strictly to `12` and `16` bytes in Block 4 `A.1`.                       | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Exact 12B Flight Card & 16B Proof Sheet Records ([STD]) ]------------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: 12B `TomlScanFlightCard` & 16B `TomlScanProofSheet` ] - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `toml::scan` leaf readiness.
 *
 * # Fields
 * - `baton_mask`: Earned leaf baton (`0x02` when ready, else `0x00`).
 * - `dar_code`: Escalation subcode (`0` clean, `404` halt).
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `leaf_index` / `reserved`: Leaf ordinal (`2`) and zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0404 | Tryte5 243/0xF3 Halt]`: Emitted on halt card projection.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct TomlScanFlightCard {                                                                                      // | || [O.4] FC_DEF    ||
    /**
     * Earned intra-capsule baton bitmask (`0x02` when ready, else `0x00`).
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
     * Leaf ordinal inside the TOML capsule (`2` for `scan`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub leaf_index: u8,                                                                                              // | || [POD] LEAF      ||
    /**
     * Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized in `toml::scan` Block 4.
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
pub struct TomlScanProofSheet {                                                                                      // | || [O.4] PS_DEF    ||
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
     * Section 3 (`Invariants`) scanner triad verdict (`+1/0/-1/-2`).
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
// ||   : For Everyday Builders: Reads `.toml` tables and strings honestly so quoted text never trips false errors.     : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Supplies `scan_toml_outcome`, `scan_toml_delims`, `detect_unclosed_triple_delim` : || [O.5] INTERMED  ||
// ||   :   & `extract_toml_data_identity` cleanly ahead of `toml::verify`.                                             : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B `rust_opening.lib` (`0x02`) pinning 12B/16B PODs & downward     : || [O.5] ENGINE    ||
// ||   :   `TOML_TYPES_SEALED == 1` interlock inside Static Hemisphere X ahead of Block 3 scanners.                    : || [O.5] ENGINE+   ||
// ||   : @intake_posture class=rust_opening.lib | domain=toolchain | role=scan_leaf | zero_deps=true | no_leak=true    : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | TOML Pure Scanner Engine                 | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Chambers: [B.0] Index | [B.1] Delims & Quotes | [B.2] Structure Scan | [B.3] Identity & Gate | [B.4] WHY    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: BODY INDEX (class=rust_body.lib | B.1..B.4 | OPENING --> BODY --> AUDIT) | Z=0 INDEX ]-----------------+ || [REQ] B.0 INDEX ||
// || | - [B.1] [Square]   Quotes & Delims : `detect_unclosed_triple_delim` & `scan_toml_delims` byte scanners.         | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Full TOML Scan  : `scan_toml_outcome` pure read-only table, banner & dependency scanner.     | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Identity & Gate : `extract_toml_data_identity` & `eval_toml_scan_status`.                    | || [B.0] ITEM_3    ||
// || | - [B.4] [WHY]      Body Contract   : Tri-Audience WHY & `@body_contract` handoff to Block 4.                    | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Multiline String & Bracket/Brace Delimiter Scanners | Z=0 LEX ]-------------------------------+ || [B.1] LEX       ||
// || | DOC: WHAT - Detects unclosed triple-quoted strings and tracks unquoted `[]` / `{}` nesting deltas per line.     | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents `[dependencies]` inside multiline docstrings from tripping the Cargo dependency firewall.  | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Byte-indexed finite state machines respecting `\` escapes in basic strings and literal `'...'`.     | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Triple-Quote & Inline-Table Delimiter Scanners ([MIN/REQ]) ]--------------------------------------- | || [B.1.1] LEX_FNS ||
// || | - - [ Group B.1.1.a: `detect_unclosed_triple_delim` & `scan_toml_delims` ] - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Detects whether an active TOML line leaves a triple-quoted multiline string (`"""` or `'''`)
 * open across line boundaries.
 *
 * # Arguments
 * - `line`: Comment-stripped active TOML line slice.
 *
 * # Returns
 * `Some("\"\"\"")` or `Some("'''")` when a multiline string remains unclosed at EOL, else `None`.
 *
 * # Panics & Invariants
 * Byte-safe ASCII/UTF-8 scan respecting `\` escapes inside `"""..."""` and `"..."`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0401 | Tryte5 244/0xF4 Rollback]`: Shields banner & dep scanners from strings.
 */                                                                                                                  // | || [B.1] DOC_TR    ||
#[must_use]                                                                                                          // | || [B.1] MU_TR     ||
pub fn detect_unclosed_triple_delim(line: &str) -> Option<&'static str> {                                            // | || [B.1] FN_TR     ||
    let bytes = line.as_bytes();                                                                                     // | || [B.1] TR_BY     ||
    let mut active: Option<&'static str> = None;                                                                     // | || [B.1] TR_ACT    ||
    let mut in_double = false;                                                                                       // | || [B.1] TR_DQ     ||
    let mut in_single = false;                                                                                       // | || [B.1] TR_SQ     ||
    let mut escaped = false;                                                                                         // | || [B.1] TR_ESC    ||
    let mut i = 0usize;                                                                                              // | || [B.1] TR_I      ||
    while i < bytes.len() {                                                                                          // | || [B.1] TR_WH     ||
        if let Some(delim) = active {                                                                                // | || [B.1] TR_A0     ||
            if delim == "\"\"\"" && escaped { escaped = false; i += 1; continue; }                                   // | || [B.1] TR_A1     ||
            if delim == "\"\"\"" && bytes[i] == b'\\' { escaped = true; i += 1; continue; }                          // | || [B.1] TR_A2     ||
            if line[i..].starts_with(delim) { active = None; i += 3; continue; }                                     // | || [B.1] TR_A3     ||
            i += 1;                                                                                                  // | || [B.1] TR_A4     ||
            continue;                                                                                                // | || [B.1] TR_A5     ||
        }                                                                                                            // | || [B.1] TR_AE     ||
        if in_double {                                                                                               // | || [B.1] TR_D0     ||
            if escaped { escaped = false; }                                                                          // | || [B.1] TR_D1     ||
            else if bytes[i] == b'\\' { escaped = true; }                                                            // | || [B.1] TR_D2     ||
            else if bytes[i] == b'"' { in_double = false; }                                                          // | || [B.1] TR_D3     ||
            i += 1;                                                                                                  // | || [B.1] TR_D4     ||
        } else if in_single {                                                                                        // | || [B.1] TR_S0     ||
            if bytes[i] == b'\'' { in_single = false; }                                                              // | || [B.1] TR_S1     ||
            i += 1;                                                                                                  // | || [B.1] TR_S2     ||
        } else if line[i..].starts_with("\"\"\"") {                                                                  // | || [B.1] TR_O1     ||
            active = Some("\"\"\""); i += 3;                                                                         // | || [B.1] TR_O1B    ||
        } else if line[i..].starts_with("'''") {                                                                     // | || [B.1] TR_O2     ||
            active = Some("'''"); i += 3;                                                                            // | || [B.1] TR_O2B    ||
        } else if bytes[i] == b'"' { in_double = true; i += 1; }                                                     // | || [B.1] TR_O3     ||
        else if bytes[i] == b'\'' { in_single = true; i += 1; }                                                      // | || [B.1] TR_O4     ||
        else { i += 1; }                                                                                             // | || [B.1] TR_O5     ||
    }                                                                                                                // | || [B.1] TR_EWH    ||
    active                                                                                                         // ==| || [B.1] TR_RET    ||
}                                                                                                                    // | || [B.1] FN_TRE    ||
/**
 * Scans unquoted `[`/`]` array and `{`/`}` inline-table depth deltas on one active TOML line.
 *
 * # Arguments
 * - `line`: Comment-stripped active TOML slice.
 *
 * # Returns
 * Tuple `(bracket_delta, brace_delta, brace_underflow)` where `brace_underflow` signals an
 * unmatched `}` closing brace.
 *
 * # Panics & Invariants
 * Respects single and double-quoted string literals; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0401 | Tryte5 244/0xF4 Rollback]`: Non-zero `brace_delta` or `brace_underflow`.
 */                                                                                                                  // | || [B.1] DOC_DL    ||
#[must_use]                                                                                                          // | || [B.1] MU_DL     ||
pub fn scan_toml_delims(line: &str) -> (i32, i32, bool) {                                                            // | || [B.1] FN_DL     ||
    let bytes = line.as_bytes();                                                                                     // | || [B.1] DL_BY     ||
    let mut in_double = false;                                                                                       // | || [B.1] DL_DQ     ||
    let mut in_single = false;                                                                                       // | || [B.1] DL_SQ     ||
    let mut escaped = false;                                                                                         // | || [B.1] DL_ESC    ||
    let mut bracket_delta = 0i32;                                                                                    // | || [B.1] DL_BD     ||
    let mut brace_delta = 0i32;                                                                                      // | || [B.1] DL_BRD    ||
    let mut brace_underflow = false;                                                                                 // | || [B.1] DL_BU     ||
    for &b in bytes {                                                                                                // | || [B.1] DL_FOR    ||
        if in_double {                                                                                               // | || [B.1] DL_D0     ||
            if escaped { escaped = false; }                                                                          // | || [B.1] DL_D1     ||
            else if b == b'\\' { escaped = true; }                                                                   // | || [B.1] DL_D2     ||
            else if b == b'"' { in_double = false; }                                                                 // | || [B.1] DL_D3     ||
        } else if in_single {                                                                                        // | || [B.1] DL_S0     ||
            if b == b'\'' { in_single = false; }                                                                     // | || [B.1] DL_S1     ||
        } else {                                                                                                     // | || [B.1] DL_N0     ||
            match b {                                                                                                // | || [B.1] DL_MT     ||
                b'"' => in_double = true,                                                                            // | || [B.1] DL_M1     ||
                b'\'' => in_single = true,                                                                           // | || [B.1] DL_M2     ||
                b'[' => bracket_delta += 1,                                                                          // | || [B.1] DL_M3     ||
                b']' => bracket_delta -= 1,                                                                          // | || [B.1] DL_M4     ||
                b'{' => brace_delta += 1,                                                                            // | || [B.1] DL_M5     ||
                b'}' => {                                                                                            // | || [B.1] DL_M6     ||
                    brace_delta -= 1;                                                                                // | || [B.1] DL_M6A    ||
                    if brace_delta < 0 { brace_underflow = true; }                                                   // | || [B.1] DL_M6B    ||
                }                                                                                                    // | || [B.1] DL_M6E    ||
                _ => {}                                                                                              // | || [B.1] DL_M7     ||
            }                                                                                                        // | || [B.1] DL_MTE    ||
        }                                                                                                            // | || [B.1] DL_NE     ||
    }                                                                                                                // | || [B.1] DL_EFOR   ||
    (bracket_delta, brace_delta, brace_underflow)                                                                  // ==| || [B.1] DL_RET    ||
}                                                                                                                    // | || [B.1] FN_DLE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> State-Aware TOML Table & Dependency Firewall Scanner | Z=0 SCAN ]---------------------------+ || [B.2] SCAN      ||
// || | DOC: WHAT - Scans TOML text into `TomlScanOutcome` capturing table flags and line-located findings.             | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves 100% of legacy scanner precision while decoupling scanning from `CheckReport`.            | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Single linear pass tracking multiline strings, multiline arrays, sections & firewall rules.         | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Primary Read-Only TOML Structure Scanner ([MIN/REQ]) ]--------------------------------------------- | || [B.2.1] SCAN_FN ||
// || | - - [ Group B.2.1.a: `scan_toml_outcome` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Scans TOML text into a pure read-only [`TomlScanOutcome`] capturing manifest flags and all
 * line-located syntax, banner, and dependency-firewall findings.
 *
 * # Arguments
 * - `text`: UTF-8 TOML source text.
 * - `path`: Optional target file path (used to check `<TRACK N>` root-dep exemption).
 * - `rules`: Optional active [`RuleSet`] enabling shebang, banner, and dependency findings.
 *
 * # Returns
 * [`TomlScanOutcome`] pairing [`TomlManifestFlags`] with ordered [`TomlScanFinding`] entries.
 *
 * # Panics & Invariants
 * Pure read-only scanner with zero side effects on `CheckReport` or disk; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0401]`: `Shebang`, `DuplicateBanner`, `MalformedTableHeader`, brace defects.
 * - `[E-LANG-0402]`: `ForbiddenDep` and `PythonAllowedTrue` firewall hits.
 */                                                                                                                  // | || [B.2] DOC_SC    ||
#[must_use]                                                                                                          // | || [B.2] MU_SC     ||
pub fn scan_toml_outcome(                                                                                            // | || [B.2] FN_SC     ||
    text: &str, path: Option<&Path>, rules: Option<&RuleSet>,                                                        // | || [B.2] SC_ARGS   ||
) -> TomlScanOutcome {                                                                                               // | || [B.2] SC_SIG    ||
    let mut current_section = String::new();                                                                         // | || [B.2] SC_SEC    ||
    let mut multiline_delim: Option<&'static str> = None;                                                            // | || [B.2] SC_ML     ||
    let mut array_depth = 0i32;                                                                                      // | || [B.2] SC_AD     ||
    let mut saw_block1 = false;                                                                                      // | || [B.2] SC_B1     ||
    let mut saw_block2 = false;                                                                                      // | || [B.2] SC_B2     ||
    let mut seen_blocks: [Option<usize>; 5] = [None; 5];                                                             // | || [B.2] SC_SB     ||
    let declared_zero_deps_false = text                                                                              // | || [B.2] SC_ZD0    ||
        .lines()                                                                                                     // | || [B.2] SC_ZD1    ||
        .any(|l| l.contains("@intake_posture") && l.contains("zero_deps=false"));                                    // | || [B.2] SC_ZD2    ||
    let mut flags = TomlManifestFlags {                                                                              // | || [B.2] SC_FL0    ||
        explicit_zero_deps_false: declared_zero_deps_false, ..Default::default()                                     // | || [B.2] SC_FL1    ||
    };                                                                                                               // | || [B.2] SC_FLE    ||
    let mut findings: Vec<TomlScanFinding> = Vec::new();                                                             // | || [B.2] SC_FND    ||
    for (idx, line) in text.lines().enumerate() {                                                                    // | || [B.2] SC_FOR    ||
        let line_no = idx + 1;                                                                                       // | || [B.2] SC_LN     ||
        let raw_trimmed = line.trim();                                                                               // | || [B.2] SC_RT     ||
        if line_no == 1 && raw_trimmed.starts_with("#!")                                                             // | || [B.2] SC_SH0A   ||
            && rules.is_some_and(|r| r.forbid_shebang)                                                               // | || [B.2] SC_SH0B   ||
        {                                                                                                            // | || [B.2] SC_SH0    ||
            findings.push(TomlScanFinding {                                                                          // | || [B.2] SC_SH1    ||
                line_no: 1, kind: TomlScanFindingKind::Shebang,                                                      // | || [B.2] SC_SH2    ||
                message: "TOML contract must remain W^X passive (executable `#!` shebang forbidden)"                 // | || [B.2] SC_SH3    ||
                    .to_string(),                                                                                    // | || [B.2] SC_SH4    ||
            });                                                                                                      // | || [B.2] SC_SH5    ||
        }                                                                                                            // | || [B.2] SC_SHE    ||
        if let Some(delim) = multiline_delim {                                                                       // | || [B.2] SC_ML0    ||
            let active_seg = strip_unquoted_hash(line).trim();                                                       // | || [B.2] SC_ML1    ||
            if active_seg.contains(delim) || raw_trimmed.ends_with(delim) {                                          // | || [B.2] SC_ML2A   ||
                multiline_delim = None;                                                                              // | || [B.2] SC_ML2B   ||
            }                                                                                                        // | || [B.2] SC_ML2    ||
            continue;                                                                                                // | || [B.2] SC_ML3    ||
        }                                                                                                            // | || [B.2] SC_MLE    ||
        if raw_trimmed.starts_with('#') {                                                                            // | || [B.2] SC_CM0    ||
            if raw_trimmed.contains("BLOCK 1:") { saw_block1 = true; }                                               // | || [B.2] SC_CM1    ||
            if raw_trimmed.contains("BLOCK 2:") { saw_block2 = true; }                                               // | || [B.2] SC_CM2    ||
            if let Some(rl) = rules && rl.require_5block {                                                           // | || [B.2] SC_CM3    ||
                for (b_idx, marker) in rl.required_blocks.iter().enumerate() {                                       // | || [B.2] SC_CM4    ||
                    if b_idx < seen_blocks.len() && is_block_banner_line(line, marker) {                             // | || [B.2] SC_CM5    ||
                        if let Some(first_line) = seen_blocks[b_idx] {                                               // | || [B.2] SC_CM6    ||
                            let msg = format!(                                                                       // | || [B.2] SC_CM7A   ||
                                "Duplicate structural banner '{}' (first seen at line {})",                          // | || [B.2] SC_CM7B   ||
                                marker, first_line,                                                                  // | || [B.2] SC_CM7C   ||
                            );                                                                                       // | || [B.2] SC_CM7D   ||
                            findings.push(TomlScanFinding {                                                          // | || [B.2] SC_CM8A   ||
                                line_no, kind: TomlScanFindingKind::DuplicateBanner, message: msg,                   // | || [B.2] SC_CM8B   ||
                            });                                                                                      // | || [B.2] SC_CM8E   ||
                        } else { seen_blocks[b_idx] = Some(line_no); }                                               // | || [B.2] SC_CM9    ||
                    }                                                                                                // | || [B.2] SC_CM5E   ||
                }                                                                                                    // | || [B.2] SC_CM4E   ||
            }                                                                                                        // | || [B.2] SC_CM3E   ||
        }                                                                                                            // | || [B.2] SC_CME    ||
        let trimmed = strip_unquoted_hash(line).trim();                                                              // | || [B.2] SC_TR     ||
        if trimmed.is_empty() { continue; }                                                                          // | || [B.2] SC_EMP    ||
        if array_depth > 0 {                                                                                         // | || [B.2] SC_AR0    ||
            let (b_delta, br_delta, br_under) = scan_toml_delims(trimmed);                                           // | || [B.2] SC_AR1    ||
            array_depth = (array_depth + b_delta).max(0);                                                            // | || [B.2] SC_AR2    ||
            if br_delta != 0 || br_under {                                                                           // | || [B.2] SC_AR3    ||
                findings.push(TomlScanFinding {                                                                      // | || [B.2] SC_AR4A   ||
                    line_no, kind: TomlScanFindingKind::MalformedArrayBrace,                                         // | || [B.2] SC_AR4B   ||
                    message: format!("Malformed inline table braces inside array: '{trimmed}'"),                     // | || [B.2] SC_AR4C   ||
                });                                                                                                  // | || [B.2] SC_AR4E   ||
            }                                                                                                        // | || [B.2] SC_AR3E   ||
            continue;                                                                                                // | || [B.2] SC_AR5    ||
        }                                                                                                            // | || [B.2] SC_ARE    ||
        if saw_block1 && !saw_block2 && flags.block1_toml_line.is_none() {                                           // | || [B.2] SC_B1L0   ||
            flags.block1_toml_line = Some(line_no);                                                                  // | || [B.2] SC_B1L1   ||
        }                                                                                                            // | || [B.2] SC_B1LE   ||
        if trimmed.starts_with('[') {                                                                                // | || [B.2] SC_TB0    ||
            let valid = if trimmed.starts_with("[[") {                                                               // | || [B.2] SC_TB1    ||
                trimmed.ends_with("]]") && trimmed.len() > 4                                                         // | || [B.2] SC_TB2    ||
            } else { trimmed.ends_with(']') && trimmed.len() > 2 };                                                  // | || [B.2] SC_TB3    ||
            if !valid {                                                                                              // | || [B.2] SC_TB4    ||
                findings.push(TomlScanFinding {                                                                      // | || [B.2] SC_TB5A   ||
                    line_no, kind: TomlScanFindingKind::MalformedTableHeader,                                        // | || [B.2] SC_TB5B   ||
                    message: format!("Malformed TOML table header '{trimmed}'"),                                     // | || [B.2] SC_TB5C   ||
                });                                                                                                  // | || [B.2] SC_TB5E   ||
                continue;                                                                                            // | || [B.2] SC_TB6    ||
            }                                                                                                        // | || [B.2] SC_TB4E   ||
            let inner = trimmed.trim_start_matches('[').trim_end_matches(']').trim();                                // | || [B.2] SC_TB7    ||
            current_section = inner.to_string();                                                                     // | || [B.2] SC_TB8    ||
            if current_section == "schema" { flags.has_schema_table = true; }                                        // | || [B.2] SC_S1     ||
            else if current_section == "track" { flags.has_track_table = true; }                                     // | || [B.2] SC_S2     ||
            else if current_section == "package" { flags.has_package_table = true; }                                 // | || [B.2] SC_S3     ||
            else if current_section.starts_with("audit.") || current_section == "audit" {                            // | || [B.2] SC_S4     ||
                flags.has_audit_table = true;                                                                        // | || [B.2] SC_S4B    ||
            } else if current_section.starts_with("closing.") || current_section == "closing" {                      // | || [B.2] SC_S5     ||
                flags.has_closing_table = true;                                                                      // | || [B.2] SC_S5B    ||
            } else if current_section == "package.metadata.audit" { flags.has_pkg_audit = true; }                    // | || [B.2] SC_S6     ||
            else if current_section == "package.metadata.closing" { flags.has_pkg_closing = true; }                  // | || [B.2] SC_S7     ||
            continue;                                                                                                // | || [B.2] SC_TB9    ||
        }                                                                                                            // | || [B.2] SC_TBE    ||
        if let Some(delim) = detect_unclosed_triple_delim(trimmed) {                                                 // | || [B.2] SC_KV0    ||
            multiline_delim = Some(delim);                                                                           // | || [B.2] SC_KV1    ||
        } else if let Some((lhs, rhs)) = trimmed.split_once('=') {                                                   // | || [B.2] SC_KV2    ||
            let rhs_t = rhs.trim();                                                                                  // | || [B.2] SC_KV3    ||
            let (b_delta, br_delta, br_under) = scan_toml_delims(rhs_t);                                             // | || [B.2] SC_KV4    ||
            if b_delta > 0 { array_depth += b_delta; }                                                               // | || [B.2] SC_KV5    ||
            if br_delta != 0 || br_under {                                                                           // | || [B.2] SC_KV6    ||
                findings.push(TomlScanFinding {                                                                      // | || [B.2] SC_KV7A   ||
                    line_no, kind: TomlScanFindingKind::UnbalancedInlineBrace,                                       // | || [B.2] SC_KV7B   ||
                    message: format!("Unbalanced TOML inline table braces on '{trimmed}'"),                          // | || [B.2] SC_KV7C   ||
                });                                                                                                  // | || [B.2] SC_KV7E   ||
            }                                                                                                        // | || [B.2] SC_KV6E   ||
            let key = lhs.trim();                                                                                    // | || [B.2] SC_KV8    ||
            if current_section == "schema" && !key.is_empty() {                                                      // | || [B.2] SC_KVS0   ||
                flags.schema_kv.push((key.to_string(), unquote_toml_scalar(rhs_t)));                                 // | || [B.2] SC_KVS1   ||
            } else if current_section == "track" && !key.is_empty() {                                                // | || [B.2] SC_KVT0   ||
                flags.track_kv.push((key.to_string(), unquote_toml_scalar(rhs_t)));                                  // | || [B.2] SC_KVT1   ||
            } else if current_section == "package" && !key.is_empty() {                                              // | || [B.2] SC_KVP0   ||
                flags.pkg_kv.push((key.to_string(), unquote_toml_scalar(rhs_t)));                                    // | || [B.2] SC_KVP1   ||
            } else if current_section == "closing.seal" && key == "t4_state" {                                       // | || [B.2] SC_KVC0   ||
                flags.seal_t4_state = Some(unquote_toml_scalar(rhs_t));                                              // | || [B.2] SC_KVC1   ||
            }                                                                                                        // | || [B.2] SC_KVE    ||
        }                                                                                                            // | || [B.2] SC_KVEE   ||
        if let Some(rl) = rules {                                                                                    // | || [B.2] SC_FW0    ||
            let allow_root = declared_zero_deps_false && current_section == "dependencies"                           // | || [B.2] SC_FW1    ||
                && path.is_none_or(|p| p.to_str().is_none_or(|s| !s.contains("<TRACK ")));                           // | || [B.2] SC_FW2    ||
            let allow_internal = current_section == "dependencies"                                                   // | || [B.2] SC_FWI0   ||
                && is_local_path_only_toml_dep(trimmed);                                                             // | || [B.2] SC_FWI1   ||
            let is_dep_sec = current_section == "dependencies"                                                       // | || [B.2] SC_FW3A   ||
                || current_section == "dev-dependencies";                                                            // | || [B.2] SC_FW3B   ||
            if rl.max_external_deps == 0 && !allow_root && !allow_internal && is_dep_sec {                           // | || [B.2] SC_FW4    ||
                let msg = format!(                                                                                   // | || [B.2] SC_FW5A   ||
                    "Forbidden dependency entry inside [{current_section}]: {trimmed}",                              // | || [B.2] SC_FW5B   ||
                );                                                                                                   // | || [B.2] SC_FW5    ||
                findings.push(TomlScanFinding {                                                                      // | || [B.2] SC_FW6A   ||
                    line_no, kind: TomlScanFindingKind::ForbiddenDep, message: msg,                                  // | || [B.2] SC_FW6B   ||
                });                                                                                                  // | || [B.2] SC_FW6E   ||
            }                                                                                                        // | || [B.2] SC_FW4E   ||
            if current_section == "track" && trimmed.starts_with("python_allowed") {                                 // | || [B.2] SC_PY0    ||
                if trimmed.ends_with("false") { flags.saw_python_false = true; }                                     // | || [B.2] SC_PY1    ||
                else {                                                                                               // | || [B.2] SC_PY2    ||
                    findings.push(TomlScanFinding {                                                                  // | || [B.2] SC_PY3A   ||
                        line_no, kind: TomlScanFindingKind::PythonAllowedTrue,                                       // | || [B.2] SC_PY3B   ||
                        message: "track.toml must keep python_allowed = false".to_string(),                          // | || [B.2] SC_PY3C   ||
                    });                                                                                              // | || [B.2] SC_PY3E   ||
                }                                                                                                    // | || [B.2] SC_PY2E   ||
            }                                                                                                        // | || [B.2] SC_PYE    ||
        }                                                                                                            // | || [B.2] SC_FWE    ||
    }                                                                                                                // | || [B.2] SC_EFOR   ||
    TomlScanOutcome { flags, findings }                                                                            // ==| || [B.2] SC_RET    ||
}                                                                                                                    // | || [B.2] FN_SCE    ||
/**
 * Checks whether a TOML `[dependencies]` entry binds strictly a relative local workspace crate
 * (`name = { path = "../crate" }`) with zero third-party registry, SemVer, or git fields.
 *
 * # Arguments
 * - `trimmed`: Comment-stripped trimmed TOML assignment line inside `[dependencies]`.
 *
 * # Returns
 * `true` strictly for single-key `{ path = "../..." }` or `{ path = "./..." }` sibling crates.
 *
 * # Panics & Invariants
 * Pure ASCII check; never panics; rejects SemVer, git, comma-separated, or absolute paths.
 *
 * # Diagnostic & DAR Codes
 * Preserves `[E-LANG-0403 | Tryte5 243/0xF3 Halt]` for every external third-party dependency.
 */                                                                                                                  // | || [B.2] DOC_LPD   ||
fn is_local_path_only_toml_dep(trimmed: &str) -> bool {                                                              // | || [B.2] FN_LPD    ||
    let Some((lhs, rhs)) = trimmed.split_once('=') else { return false; };                                           // | || [B.2] LPD_1     ||
    let key = lhs.trim();                                                                                            // | || [B.2] LPD_2     ||
    if key.is_empty() || !key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-') {                 // | || [B.2] LPD_3A    ||
        return false;                                                                                                // | || [B.2] LPD_3B    ||
    }                                                                                                                // | || [B.2] LPD_3E    ||
    let Some(inner) = rhs.trim().strip_prefix('{').and_then(|s| s.strip_suffix('}')) else {                          // | || [B.2] LPD_4A    ||
        return false;                                                                                                // | || [B.2] LPD_4B    ||
    };                                                                                                               // | || [B.2] LPD_4E    ||
    let inner = inner.trim();                                                                                        // | || [B.2] LPD_5     ||
    if inner.contains(',') || inner.contains("://") { return false; }                                                // | || [B.2] LPD_6     ||
    let Some((k, v)) = inner.split_once('=') else { return false; };                                                 // | || [B.2] LPD_7     ||
    if k.trim() != "path" { return false; }                                                                          // | || [B.2] LPD_8     ||
    let raw = v.trim();                                                                                              // | || [B.2] LPD_9     ||
    let val = raw.strip_prefix('"').and_then(|s| s.strip_suffix('"'))                                                // | || [B.2] LPD_AA    ||
        .or_else(|| raw.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')));                                      // | || [B.2] LPD_AB    ||
    val.is_some_and(|p| (p.starts_with("../") || p.starts_with("./")) && p.len() > 3)                                // | || [B.2] LPD_AC    ||
}                                                                                                                    // | || [B.2] FN_LPDE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Cross-Pair Identity Extractor & Leaf Status Gate | Z=0 IDENTITY ]-----------------------------+ || [B.3] IDENTITY  ||
// || | DOC: WHAT - Exposes `extract_toml_data_identity` and `eval_toml_scan_status`.                                   | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Track 7 cross-pair `.toml` <-> `.tablet` verification a pure read-only identity reader.       | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `scan_toml_outcome` with `None` path/rules and projects `[schema]` into `DataPairIdentity`.   | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Public Identity Extractor & Pure Status Gate ([MIN/REQ]) ]----------------------------------------- | || [B.3.1] ID_FNS  ||
// || | - - [ Group B.3.1.a: `extract_toml_data_identity` & `eval_toml_scan_status` ] - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Extracts `[schema]` and `[closing.seal]` identity metadata from a raw `.toml` data contract
 * buffer for cross-pair `.toml` <-> `.tablet` parity checks.
 *
 * # Arguments
 * - `raw`: Raw UTF-8 bytes of a `.toml` data contract file.
 *
 * # Returns
 * `Some(DataPairIdentity)` when `[schema]` declares a non-empty `id` or `name`, else `None`.
 *
 * # Panics & Invariants
 * Never panics on invalid UTF-8 or non-schema TOML files.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0401 | Tryte5 244/0xF4 Rollback]`: Feeds cross-pair `.toml`/`.tablet` audits.
 */                                                                                                                  // | || [B.3] DOC_EX    ||
#[must_use]                                                                                                          // | || [B.3] MU_EX     ||
pub fn extract_toml_data_identity(raw: &[u8]) -> Option<DataPairIdentity> {                                          // | || [B.3] FN_EX     ||
    let text = std::str::from_utf8(raw).ok()?;                                                                       // | || [B.3] EX_UTF    ||
    scan_toml_outcome(text, None, None).flags.into_identity()                                                      // ==| || [B.3] EX_RET    ||
}                                                                                                                    // | || [B.3] FN_EXE    ||
/**
 * Evaluates [`TomlLeafStatus`] for `toml::scan` from ABI revision and scanner self-check state.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 * - `ready`: `true` when downward `TOML_TYPES_SEALED` and scanner probes hold cleanly.
 *
 * # Returns
 * - [`TomlLeafStatus::Halt`] (`-2`) if `TOML_TYPES_SEALED != 1` or `rev != 5`.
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
pub const fn eval_toml_scan_status(rev: u32, ready: bool) -> TomlLeafStatus {                                        // | || [B.3] FN_EV     ||
    if TOML_TYPES_SEALED != 1 || rev != TOML_SCAN_INTERFACE_REV { TomlLeafStatus::Halt }                             // | || [B.3] EV_H      ||
    else if !ready { TomlLeafStatus::Rollback }                                                                      // | || [B.3] EV_R      ||
    else { TomlLeafStatus::Proceed }                                                                               // ==| || [B.3] EV_P      ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: [WHY] Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [B.4] WHY       ||
// ||   : For Everyday Builders: Keeps TOML scanning exact across multiline strings, arrays, and inline tables.         : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Separates `scan_toml_outcome` & `extract_toml_data_identity` cleanly from        : || [B.4] INTERMED  ||
// ||   :   `CheckReport` emission so `toml::scan` stays pure and reusable across `verify` and Track 7 pairs.           : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B `rust_body.lib` (`0x02`) downward-interlocked on                : || [B.4] ENGINE    ||
// ||   :   `TOML_TYPES_SEALED == 1` with zero side effects (`no_leak=true`).                                           : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | domain=toolchain | pure=true | no_leak=true | audience=tri               : || [B.4] CONTRACT  ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT BLOCK | [Y-SPACE] VERIFY->VALIDATE->TRIAD->UNIT->PROOF | BODY --> AUDIT --> CLOSING | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Chambers: [A.0] Index | [A.1] Static | [A.2] Self-Audit | [A.3] DAR | [A.4] Tests | [A.5] Proof | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: AUDIT INDEX (class=rust_audit.lib | A.1..A.6 | BODY --> AUDIT --> CLOSING) | Z=0 INDEX ]---------------+ || [REQ] A.0 INDEX ||
// || | - [A.1]   [VERIFY]   Always Pass : 5 compile-time calipers locking `TOML_TYPES_SEALED`, Rev 5, `0x02` & PODs.   | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `toml_scan_self_audit()` probing multiline strings, delims & firewall hits.  | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    DAR Matrix  : `toml_scan_triad_gate(rev)` + 4-row Tryte5 DAR escalation ledger.            | || [A.0] ITEM_3    ||
// || | - [A.4]   [UNIT]     Tests (1..4): Four-section inline `#[cfg(test)]` suite proving scanners & `0x02` commit.   | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable 16B `toml_scan_proof_sheet()` (1x eval -> `0x02` baton).          | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` handoff to Block 5 Closing.             | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 STATIC ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks `TOML_TYPES_SEALED == 1`, Rev 5, baton `0x02`, non-empty ID & exact 12B/16B POD sizes.        | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Any downward seal or ABI drift fails compilation before tests or verification ever execute.         | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Zero-cost `const _: () = assert!(...)` assertions verified by `rustc`.                              | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static ABI & Downward Interlock Calipers ([MIN/REQ]) ]--------------------------------------------- | || [A.1.1] CALIPER ||
// || | - - [ Group A.1.1.a: Five Zero-Cost Compile-Time TOML Scan Calipers ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(TOML_TYPES_SEALED == 1);                                                                     // ==| || [A.1] TY_PIN    ||
const _: () = assert!(TOML_SCAN_INTERFACE_REV == 5 && TOML_SCAN_BATON_BIT == 0x02);                                // ==| || [A.1] REV_PIN   ||
const _: () = assert!(!TOML_SCAN_MODULE_ID.is_empty());                                                            // ==| || [A.1] ID_PIN    ||
const _: () = assert!(core::mem::size_of::<TomlScanFlightCard>() == 12);                                           // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<TomlScanProofSheet>() == 16);                                           // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Internal Scanner Self-Audit) | Z=0 RUNTIME PROBE ]------------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Executes O(1) in-memory probe of `scan_toml_outcome`, `scan_toml_delims` & identity extraction.     | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Certifies TOML scanning stays accurate before `toml::verify` grades any manifest.                   | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure read-only check returning `Result<(), &'static str>` with `[E-LANG-0404]` escalation text.     | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Live Self-Audit Probe ([MIN/REQ]) ]---------------------------------------------------------------- | || [A.2.1] SELF_FN ||
// || | - - [ Group A.2.1.a: `toml_scan_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Executes an O(1) pure in-memory preflight audit over `toml::scan` functions.
 *
 * # Arguments
 * None (probes nominal `[schema]` identity and fault-injected `[dependencies]` in memory).
 *
 * # Returns
 * `Ok(())` when multiline string isolation, delimiter counting, and firewall scanning hold.
 *
 * # Errors
 * Returns `Err("[E-LANG-0404] ...")` if any scanner invariant fails.
 *
 * # Panics & Invariants
 * Never panics or touches disk; safe for repeated readiness probes.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0404 | Tryte5 243/0xF3 Halt]`: Returned on any scanner self-audit failure.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn toml_scan_self_audit() -> Result<(), &'static str> {                                                          // | || [A.2] FN_SA     ||
    let rules = RuleSet::builtin_rev5();                                                                             // | || [A.2] SA_RL     ||
    let ok = "[schema]\nid = \"omnicode.p\"\nname = \"p\"\ntablet_pair = \"p.tablet\"\n";                            // | || [A.2] SA_OKS    ||
    let out_ok = scan_toml_outcome(ok, Some(Path::new("p.toml")), Some(&rules));                                     // | || [A.2] SA_O1     ||
    let bad = "[dependencies]\nserde = \"1\"\n";                                                                     // | || [A.2] SA_BDS    ||
    let out_bad = scan_toml_outcome(bad, Some(Path::new("Cargo.toml")), Some(&rules));                               // | || [A.2] SA_O2     ||
    let (_, br_d, _) = scan_toml_delims("{ a = 1");                                                                  // | || [A.2] SA_DL     ||
    if !out_ok.findings.is_empty() || !out_ok.flags.has_schema_table                                                 // | || [A.2] SA_C1     ||
        || out_bad.findings.len() != 1 || br_d != 1                                                                  // | || [A.2] SA_C2     ||
    {                                                                                                                // | || [A.2] SA_ERR0   ||
        return Err("[E-LANG-0404] toml::scan self-audit failed: TOML scanner drifted");                              // | || [A.2] SA_ERR1   ||
    }                                                                                                                // | || [A.2] SA_ERRE   ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Triad Gate & Tryte5 DAR Ledger | Z=0 TRIAD ]---------------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Exposes `toml_scan_triad_gate` & documents the 4-row `DIAG_LANG_TOML_*` DAR escalation table.       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 assertions in explicit Tryte5 (`243..246`) and T4 quad-state semantics.             | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Thin `const fn` delegating to `eval_toml_scan_status` paired with canonical DAR rows.               | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Triad Gate & 4-Row DAR Escalation Table ([STD]) ]-------------------------------------------------- | || [A.3.1] DAR_TBL ||
// || | - - [ Group A.3.1.a: `toml_scan_triad_gate` & O(1) `DAR_MAP` ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// || | DAR_MAP  : A.1=O.3_pins_12B@R20 | A.2=scan_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5              | || [A.3] DAR_MAP   ||
// || | - [E-LANG-0401 | Tryte5 244/0xF4 Rollback] : Malformed header/brace, shebang, or duplicate banner finding.      | || [A.3] DAR_1     ||
// || | - [E-LANG-0402 | Tryte5 244/0xF4 Rollback] : Forbidden dependency or `python_allowed` firewall finding.         | || [A.3] DAR_2     ||
// || | - [W-LANG-0403 | Tryte5 245/0xF5 Await]    : Advisory TOML class/subclass alignment warning.                    | || [A.3] DAR_3     ||
// || | - [E-LANG-0404 | Tryte5 243/0xF3 Halt]     : Scanner self-audit failure or Commit Law refusal.                  | || [A.3] DAR_4     ||
/**
 * Pure `const` Triad Gate verifying `toml::scan` ABI revision and downward `TOML_TYPES_SEALED`.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 *
 * # Returns
 * [`TomlLeafStatus::Proceed`] when `rev == 5` and `TOML_TYPES_SEALED == 1`, else `Halt`.
 *
 * # Panics & Invariants
 * Pure `const fn` delegating to [`eval_toml_scan_status`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0404 | Tryte5 243/0xF3 Halt]`: Returned on any revision mismatch.
 */                                                                                                                  // | || [A.3] DOC_TR    ||
#[must_use]                                                                                                          // | || [A.3] MU_TR     ||
pub const fn toml_scan_triad_gate(rev: u32) -> TomlLeafStatus {                                                      // | || [A.3] FN_TR     ||
    eval_toml_scan_status(rev, true)                                                                               // ==| || [A.3] TR_RET    ||
}                                                                                                                    // | || [A.3] FN_TRE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [UNIT] Four-Section Inline Unit Test Suite | Z=0 UNIT_TESTS ]------------------------------------------+ || [A.4] UNIT      ||
// || | DOC: WHAT - Runs 4 inline tests covering Always Pass, Never Fail, Invariants & Emergence for `toml::scan`.      | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms multiline string isolation, inline-table brace scanning, identity & `0x02` commit.         | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test leakage outside Block 4.                          | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline Unit Tests ([STD]) ]----------------------------------------------------------- | || [A.4.1] TESTS   ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    /**
     * Section 1 (`Always Pass`) inline test verifying framed TOML and identity extraction.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when framed tables parse with zero findings and `extract_toml_data_identity` succeeds.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` if framed table scanning regresses.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` scanning over Option A right-hand comment rails.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_toml_scan_sec1_always_pass_framed_tables_and_identity() {                                                // | || [A.4] T1_FN     ||
        let pad = " ".repeat(70);                                                                                    // | || [A.4] T1_PAD    ||
        let framed = format!(                                                                                        // | || [A.4] T1_FR0    ||
            concat!(                                                                                                 // | || [A.4] T1_FR1    ||
                "# BLOCK 1:\n# BLOCK 2:\n[package]{}# | || [O.1] PKG ||\n",                                          // | || [A.4] T1_FR2    ||
                "[dependencies]{}# | || [O.2] DEPS ||\n# BLOCK 3:\n",                                                // | || [A.4] T1_FR3    ||
                "# BLOCK 4:\n[package.metadata.audit]\n",                                                            // | || [A.4] T1_FR4    ||
                "# BLOCK 5:\n[package.metadata.closing]\n",                                                          // | || [A.4] T1_FR5    ||
            ),                                                                                                       // | || [A.4] T1_FR6    ||
            pad, pad,                                                                                                // | || [A.4] T1_FR7    ||
        );                                                                                                           // | || [A.4] T1_FRE    ||
        let out = scan_toml_outcome(&framed, Some(Path::new("Cargo.toml")), None);                                   // | || [A.4] T1_OUT    ||
        assert!(out.findings.is_empty() && out.flags.has_pkg_audit && out.flags.has_pkg_closing);                    // | || [A.4] T1_1      ||
        let id = extract_toml_data_identity(b"[schema]\nid = \"a\"\nname = \"b\"\n");                                // | || [A.4] T1_ID     ||
        assert_eq!(id.expect("id").id, "a");                                                                         // | || [A.4] T1_2      ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test catching malformed headers, bad braces, and bad rev.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when malformed headers, unbalanced braces, and bad revision trigger expected states.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on any fault bypass.
     *
     * # Diagnostic & DAR Codes
     * Verifies `MalformedTableHeader`, `UnbalancedInlineBrace`, and `[E-LANG-0404]` halt.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_toml_scan_sec2_never_fail_malformed_and_triad() {                                                        // | || [A.4] T2_FN     ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T2_RL     ||
        let out = scan_toml_outcome(                                                                                 // | || [A.4] T2_OUT0   ||
            "[broken\nx = { a = 1\n", Some(Path::new("b.toml")), Some(&rules),                                       // | || [A.4] T2_OUT1   ||
        );                                                                                                           // | || [A.4] T2_OUT    ||
        assert_eq!(out.findings.len(), 2);                                                                           // | || [A.4] T2_1      ||
        assert_eq!(toml_scan_triad_gate(0), TomlLeafStatus::Halt);                                                   // | || [A.4] T2_2      ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test verifying triple-quoted multiline string immunity.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `detect_unclosed_triple_delim` opens `"""` and suppresses inner `[dependencies]`.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` if multiline strings leak into firewall checks.
     *
     * # Diagnostic & DAR Codes
     * Protects `[E-LANG-0402 | Tryte5 244/0xF4 Rollback]` from docstring false positives.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_toml_scan_sec3_invariants_triple_quote_immunity() {                                                      // | || [A.4] T3_FN     ||
        assert_eq!(detect_unclosed_triple_delim("desc = \"\"\"open"), Some("\"\"\""));                               // | || [A.4] T3_1      ||
        assert_eq!(detect_unclosed_triple_delim("desc = \"\"\"closed\"\"\""), None);                                 // | || [A.4] T3_2      ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T3_RL     ||
        let txt = "[package]\ndesc = '''\n[dependencies]\nserde = \"1\"\n'''\n";                                     // | || [A.4] T3_TXT    ||
        let out = scan_toml_outcome(txt, Some(Path::new("Cargo.toml")), Some(&rules));                               // | || [A.4] T3_OUT    ||
        assert!(out.findings.is_empty());                                                                            // | || [A.4] T3_3      ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying 16B Proof Sheet and `0x02` commit gate.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `toml_scan_proof_sheet` sets `0x000F`, readiness holds, and commit clears.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` if Proof Sheet baton or Commit Law fails.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x02` release without `[E-LANG-0404 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_toml_scan_sec4_emergence_proof_sheet_and_commit() {                                                      // | || [A.4] T4_FN     ||
        let ps = toml_scan_proof_sheet();                                                                            // | || [A.4] T4_PS     ||
        let card = toml_scan_flight_card();                                                                          // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_toml_scan_ready());                                                                               // | || [A.4] T4_RD     ||
        assert_eq!(commit_toml_scan_baton(&card), Ok(TOML_SCAN_BATON_BIT));                                          // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `TomlScanProofSheet` evaluating Sec 1..Sec 4 once (`1x`) & releasing `0x02`.        | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `toml/mod.rs` verify `toml::scan` in O(1) without cascading re-evaluations.                    | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `toml_scan_flight_card` and `is_toml_scan_ready`.                            | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `toml_scan_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `toml::scan` criteria once (`1x`) and synthesizes a 16-byte [`TomlScanProofSheet`].
 *
 * # Arguments
 * None (evaluates downward `TOML_TYPES_SEALED` and [`toml_scan_self_audit`] in a single pass).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`TomlScanProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x02` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 404` (`[E-LANG-0404 | Tryte5 243/0xF3 Halt]`) on failure.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn toml_scan_proof_sheet() -> TomlScanProofSheet {                                                               // | || [A.5] FN_PS     ||
    let s1: i8 = if TOML_TYPES_SEALED == 1 && TOML_SCAN_INTERFACE_REV == 5 { 1 } else { -2 };                        // | || [A.5] PS_S1     ||
    let s2: i8 = if toml_scan_self_audit().is_ok() { 1 } else { -2 };                                                // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 {                                                                                        // | || [A.5] PS_S3A    ||
        eval_toml_scan_status(TOML_SCAN_INTERFACE_REV, true) as i8                                                   // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3E    ||
    let s4: i8 = if s1 == 1 && s2 == 1 && TOML_SCAN_SEALED == 1 { s3 } else { -2 };                                  // | || [A.5] PS_S4     ||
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
        (TOML_SCAN_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                              // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    TomlScanProofSheet {                                                                                             // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RETE   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms TOML table and string scanning stays accurate before verdicts run.            : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks 5 compile-time calipers, self-audit, 4 unit tests & 16B Proof Sheet.       : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B TOML scan leaf (`0x02`) `rust_audit.lib` bench releasing `0x02` : || [A.6] ENGINE    ||
// ||   :   strictly when downward `TOML_TYPES_SEALED == 1` and scanner checks hold (`no_leak=true`).                   : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    Readiness & Card : `toml_scan_flight_card` & `is_toml_scan_ready`.                            | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] Double-Rail/T5   : `project_toml_scan_rail` & `project_toml_scan_tryte5`.                     | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  Earned Baton     : `TOML_SCAN_SEALED = 1` & Proof Card reconciliation (`0x02`).               | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  Commit Gate      : `can_commit_toml_scan` & `commit_toml_scan_baton`.                         | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] 4 States & 3rd   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live Readiness & 12B Flight Card Synthesizer | Z=0 PLAY ]--------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12B `TomlScanFlightCard` via 1x `toml_scan_proof_sheet` & exposes leaf readiness.       | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero double-eval: Flight Card reads `ProofSheet` once (`1x`) and maps its verdict onto both rails.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only constructors returning exact 12B POD and boolean readiness predicate.                    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `toml_scan_flight_card` & `is_toml_scan_ready` ([MIN/REQ]) ]--------------------------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: 1x Flight Card & Readiness Predicate ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes the 12-byte [`TomlScanFlightCard`] by evaluating [`toml_scan_proof_sheet`] once.
 *
 * # Arguments
 * None (evaluates Block 4 `toml_scan_proof_sheet()` once cleanly).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`TomlScanFlightCard`] carrying `baton_mask`, `dar_code`,
 * CPI-/SI rails, `leaf_index = 2`, and zero `reserved`.
 *
 * # Panics & Invariants
 * Single-pass zero-heap synthesis avoiding double evaluation of Block 4 checks; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Valid proof -> `baton_mask = 0x02`, `dar_code = 0`, `macro_cpi = +1`, `micro_si = +1`
 * - Self-audit halt -> `dar_code = 404` (`[E-LANG-0404 | Tryte5 243/0xF3 Halt]`)
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn toml_scan_flight_card() -> TomlScanFlightCard {                                                               // | || [C.1] FN_FC     ||
    let ps = toml_scan_proof_sheet();                                                                                // | || [C.1] FC_PS     ||
    TomlScanFlightCard {                                                                                             // | || [C.1] FC_0      ||
        baton_mask: if ps.earned_baton != 0 { TOML_SCAN_BATON_BIT } else { 0 },                                      // | || [C.1] FC_1      ||
        dar_code: u32::from(ps.escalation_code),                                                                     // | || [C.1] FC_2      ||
        macro_cpi: if ps.validity > 0 { 1 } else { -2 },                                                             // | || [C.1] FC_3      ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_4      ||
        leaf_index: 2,                                                                                               // | || [C.1] FC_5      ||
        reserved: 0,                                                                                                 // | || [C.1] FC_6      ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `toml::scan` earns its `0x02` leaf baton cleanly.
 *
 * # Arguments
 * None (evaluates `toml_scan_proof_sheet()` once).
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
pub fn is_toml_scan_ready() -> bool { toml_scan_proof_sheet().earned_baton != 0 }                                  // ==| || [C.1] FN_RD     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail Label & Tryte5 Sentinel Projectors | Z=0 PROJECT ]-------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `TomlScanFlightCard` onto CPI-/SI Double-Rail labels & Tryte5 sentinel bytes.              | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Wing-7B TOML scanner telemetry aligned with Track 0 Tryte5 (`243..246`) & Double-Rail labels. | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` matchers reverse-walking `Closing <-- Audit` over `(macro_cpi, micro_si)`.          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail & Tryte5 Projection Functions ([STD]) ]------------------------------------------------ | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: `project_toml_scan_rail` & `project_toml_scan_tryte5` ] - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects [`TomlScanFlightCard`] onto its CPI-/SI Double-Rail status label.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`TomlScanFlightCard`].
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
pub const fn project_toml_scan_rail(card: &TomlScanFlightCard) -> &'static str {                                     // | || [C.2] FN_RL     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] RL_MT     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] RL_1      ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] RL_2      ||
        (_, -1) => "THROW:ROLLBACK",                                                                                 // | || [C.2] RL_3      ||
        _ => "TRIPWIRE:HALT",                                                                                        // | || [C.2] RL_4      ||
    }                                                                                                                // | || [C.2] RL_MTE    ||
}                                                                                                                    // | || [C.2] FN_RLE    ||
/**
 * Projects [`TomlScanFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`TomlScanFlightCard`].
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
pub const fn project_toml_scan_tryte5(card: &TomlScanFlightCard) -> u8 {                                             // | || [C.2] FN_T5     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { Tryte5Trunk::Halt.as_u8() }                                      // | || [C.2] T5_H      ||
    else if card.micro_si == -1 { Tryte5Trunk::Rollback.as_u8() }                                                    // | || [C.2] T5_R      ||
    else if card.micro_si == 0 { Tryte5Trunk::Await.as_u8() }                                                        // | || [C.2] T5_A      ||
    else { Tryte5Trunk::Proceed.as_u8() }                                                                          // ==| || [C.2] T5_P      ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Earned Leaf Baton Seal (`0x02`) | Z=0 RECORD ]------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes compile-time sealed baton `TOML_SCAN_SEALED = 1` consumed by `verify.rs` & hub.           | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Enables O(1) earned-baton interlocking across Wing-7B `toml/` without recursive runtime audits.     | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Single `pub const u32` locked by Block 4 `A.5` and verified by `toml::verify` `A.1`.                | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Compile-Time Earned Baton Lock ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] BATON   ||
// || | - - [ Group C.3.1.a: `TOML_SCAN_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Compile-time earned baton seal confirming Wing-7B `toml::scan` (`0x02`) stands sealed.
 *
 * # Value & Invariants
 * Fixed at `1` after Block 4 static calipers verify downward `TOML_TYPES_SEALED == 1` and
 * 12B/16B PODs; read by `toml::verify` and `toml/mod.rs` in O(1).
 *
 * # Diagnostic & DAR Codes
 * Any non-`1` drift halts downstream compile-time assertions and
 * `[E-LANG-0404 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_SL    ||
pub const TOML_SCAN_SEALED: u32 = 1;                                                                               // ==| || [PIN] SEALED=1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate | Z=0 COMMIT ]---------------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Releases `TOML_SCAN_BATON_BIT` (`0x02`) strictly when `card` clears Commit Law invariants.          | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses to release a baton when padding, leaf ordinal, or T4 state drifts (`-1`/`-2`).              | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_toml_scan` pure predicate gating `commit_toml_scan_baton`.                              | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Release ([MIN/REQ]) ]------------------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: `can_commit_toml_scan` & `commit_toml_scan_baton` ] - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release baton `0x02`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`TomlScanFlightCard`].
 *
 * # Returns
 * `true` strictly when `baton_mask == 0x02`, `dar_code == 0`, `macro_cpi > 0`,
 * `micro_si >= 0`, `leaf_index == 2`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Pure `const fn` gating [`commit_toml_scan_baton`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal maps to `[E-LANG-0404 | Tryte5 243/0xF3 Halt]` in [`commit_toml_scan_baton`].
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_toml_scan(card: &TomlScanFlightCard) -> bool {                                               // | || [C.4] FN_CAN    ||
    TOML_SCAN_SEALED == 1 && card.baton_mask == TOML_SCAN_BATON_BIT && card.dar_code == 0                            // | || [C.4] CAN_1     ||
        && card.macro_cpi > 0 && card.micro_si >= 0 && card.leaf_index == 2 && card.reserved == 0                  // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_toml_scan`] before releasing `TOML_SCAN_BATON_BIT` (`0x02`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`TomlScanFlightCard`] seeking leaf baton release.
 *
 * # Returns
 * `Ok(TOML_SCAN_BATON_BIT)` (`0x02`) when all Commit Law invariants pass cleanly.
 *
 * # Errors
 * Returns `Err("E-LANG-0404")` whenever [`can_commit_toml_scan`] returns `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal emits `[E-LANG-0404 | Tryte5 243/0xF3 Halt]` (`DIAG_LANG_TOML_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_toml_scan_baton(card: &TomlScanFlightCard) -> Result<u32, &'static str> {                        // | || [C.4] FN_CMT    ||
    if can_commit_toml_scan(card) { Ok(TOML_SCAN_BATON_BIT) } else { Err("E-LANG-0404") }                          // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes TOML string and table scanning cleanly before verdicts run on any file.         : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Exposes `scan_toml_outcome`, `extract_toml_data_identity` & `0x02` baton seal.   : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B TOML scan (`0x02`) leaf closing with 12B/16B PODs & witness.    : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=operational | t4_state=+1:PROCEED | t4_positions=4       : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ double_rail=true | proof_bound=true | commit_mode=pass_on | witness_states=4 | no_leak=true: || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ audience=tri | schema_tier=standard | third_key=true | subsections=4 | groups=4            : || [C.5] CONTR_3   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Multiline strings, delims & table scan clear `0x02` baton cleanly.         : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Advisory TOML scan posture resting calmly at `0:AWAIT`.                    : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Scanner defect isolated cleanly before verifier policy runs.               : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Lower seal or self-audit trip stops fail-closed (`E-LANG-0404`).           : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key John 21:21 (open:WEB) [C110.197[+0-++]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "Peter seeing him, said to Jesus, "Lord, what about this man?""                                             : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
